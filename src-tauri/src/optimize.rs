/// JVM 参数优化引擎 + 屏幕分辨率检测 + Minecraft 配置注入
/// 根据 Java 版本、内存大小、CPU 核心数和预设场景生成最优 JVM 参数

// ===== 启动预设 =====

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq)]
pub enum LaunchPreset {
    #[serde(rename = "low_spec")]
    LowSpec,
    #[serde(rename = "high_quality")]
    HighQuality,
    #[serde(rename = "pvp")]
    PvP,
    #[serde(rename = "large_modpack")]
    LargeModpack,
}

impl LaunchPreset {
    pub fn label(&self) -> &str {
        match self {
            LaunchPreset::LowSpec => "低配优化",
            LaunchPreset::HighQuality => "高配画质",
            LaunchPreset::PvP => "PvP 低延迟",
            LaunchPreset::LargeModpack => "大型整合包",
        }
    }

    pub fn desc(&self) -> &str {
        match self {
            LaunchPreset::LowSpec => "降低内存开销，提升低配机器流畅度",
            LaunchPreset::HighQuality => "最大化画质和渲染距离",
            LaunchPreset::PvP => "极低 GC 暂停，优化网络响应",
            LaunchPreset::LargeModpack => "适配 250+ 模组的大型整合包",
        }
    }
}

impl Default for LaunchPreset {
    fn default() -> Self { LaunchPreset::HighQuality }
}

// ===== JVM 参数构建 =====

/// 根据 Java 主版本、内存和预设生成最优 JVM 参数列表
pub fn build_jvm_args(
    preset: &LaunchPreset,
    memory_mb: u32,
    java_major: i32,
    cpu_cores: u32,
) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    let gc_threads = cpu_cores.max(2) as u32;

    // ---- 1. 堆内存 — Xms == Xmx 消除运行时堆扩展停顿 ----
    args.push(format!("-Xms{}m", memory_mb));
    args.push(format!("-Xmx{}m", memory_mb));

    // ---- 2. 内存预热 — 消除运行时 page fault 卡顿 ----
    args.push("-XX:+AlwaysPreTouch".into());

    // ---- 3. 通用 GC 基础 ----
    args.push("-XX:+ParallelRefProcEnabled".into());   // 多线程处理引用
    args.push("-XX:+PerfDisableSharedMem".into());      // 关闭 JVM 性能计数器共享内存

    // ---- 4. GC 选择 + 精调（社区基准值）----
    match java_major {
        8 => {
            // Java 8 只能 G1
            args.push("-XX:+UseG1GC".into());
            args.push(format!("-XX:ParallelGCThreads={}", gc_threads));
            args.push(format!("-XX:ConcGCThreads={}", (gc_threads / 2).max(1)));
            g1_tuning_args(&mut args, preset, memory_mb);
        }

        17..=20 => {
            match preset {
                LaunchPreset::PvP | LaunchPreset::HighQuality => {
                    // ZGC: 亚毫秒 GC 暂停，世界加载完全无感
                    args.push("-XX:+UseZGC".into());
                    args.push("-XX:+UseDynamicNumberOfGCThreads".into());
                    args.push("-XX:AllocatePrefetchStyle=1".into());
                }
                LaunchPreset::LargeModpack => {
                    if memory_mb >= 8192 {
                        args.push("-XX:+UseShenandoahGC".into());
                        args.push("-XX:ShenandoahGCHeuristics=compact".into());
                        args.push(format!("-XX:ConcGCThreads={}", (gc_threads / 2).max(1)));
                    } else {
                        args.push("-XX:+UseG1GC".into());
                        args.push(format!("-XX:ParallelGCThreads={}", gc_threads));
                        g1_tuning_args(&mut args, preset, memory_mb);
                    }
                }
                _ => {
                    args.push("-XX:+UseG1GC".into());
                    args.push(format!("-XX:ParallelGCThreads={}", gc_threads));
                    g1_tuning_args(&mut args, preset, memory_mb);
                }
            }
            args.push("-XX:+UnlockExperimentalVMOptions".into());
        }

        // Java 21+ — ZGC 分代
        _ => {
            match preset {
                LaunchPreset::PvP => {
                    args.push("-XX:+UseZGC".into());
                    args.push("-XX:+ZGenerational".into());
                    args.push("-XX:+UseDynamicNumberOfGCThreads".into());
                    args.push("-XX:ZCollectionInterval=5".into());
                    args.push("-XX:AllocatePrefetchStyle=1".into());
                }
                LaunchPreset::HighQuality => {
                    args.push("-XX:+UseZGC".into());
                    args.push("-XX:+ZGenerational".into());
                    args.push("-XX:+UseDynamicNumberOfGCThreads".into());
                    args.push("-XX:AllocatePrefetchStyle=1".into());
                }
                LaunchPreset::LargeModpack => {
                    if memory_mb >= 8192 {
                        args.push("-XX:+UseShenandoahGC".into());
                        args.push("-XX:ShenandoahGCHeuristics=compact".into());
                    } else {
                        args.push("-XX:+UseG1GC".into());
                        g1_tuning_args(&mut args, preset, memory_mb);
                    }
                    args.push(format!("-XX:ParallelGCThreads={}", gc_threads));
                }
                _ => {
                    args.push("-XX:+UseG1GC".into());
                    args.push(format!("-XX:ParallelGCThreads={}", gc_threads));
                    g1_tuning_args(&mut args, preset, memory_mb);
                }
            }
        }
    }

    // ---- 5. 软引用存活 — 减少模组资源被 GC 过早回收 ----
    args.push("-XX:SoftRefLRUPolicyMSPerMB=10000".into());

    // ---- 6. JIT 编译优化 ----
    match preset {
        LaunchPreset::LowSpec => {
            args.push("-XX:TieredStopAtLevel=1".into());
            args.push("-XX:CICompilerCount=2".into());
        }
        LaunchPreset::PvP => {
            args.push("-XX:TieredCompilation".into());
            args.push("-XX:CompileThreshold=1500".into());
            args.push("-XX:+UseFastUnorderedTimeStamps".into());
        }
        LaunchPreset::LargeModpack => {
            args.push("-XX:TieredStopAtLevel=1".into());
            args.push("-XX:CICompilerCount=2".into());
            // 关闭类验证加速启动
            args.push("-XX:+IgnoreUnrecognizedVMOptions".into());
        }
        _ => {}
    }

    // ---- 7. NUMA 感知（AMD 多 CCD / Intel 多芯片）----
    if cpu_cores >= 8 {
        args.push("-XX:+UseNUMA".into());
    }

    // ---- 8. 大页内存 ----
    #[cfg(target_os = "linux")]
    if java_major >= 17 && preset != &LaunchPreset::LowSpec {
        args.push("-XX:+UseTransparentHugePages".into());
    }

    // ---- 9. 字符串去重 ----
    if java_major >= 8 {
        args.push("-XX:+UseStringDeduplication".into());
    }

    // ---- 10. 大型整合包专用 ----
    if preset == &LaunchPreset::LargeModpack {
        args.push("-Dfml.readTimeout=300".into());
        args.push("-Dfml.queryResult=confirm".into());
        args.push("-XX:MetaspaceSize=256m".into());
        args.push("-XX:MaxMetaspaceSize=512m".into());
        args.push("-XX:MaxPermSize=256m".into());
        args.push("-XX:+UseAdaptiveGCBoundary".into());
        args.push("-Dnet.minecraftforge.logging.marker=SCANNING".into());
    }

    // ---- 11. PvP 专用 ----
    if preset == &LaunchPreset::PvP {
        args.push("-Djava.net.preferIPv4Stack=true".into());
        args.push("-Dcom.sun.management.jmxremote=false".into());
    }

    // ---- 12. 通用优化 ----
    args.push("-XX:+DisableExplicitGC".into());
    args.push("-Dfile.encoding=UTF-8".into());
    args.push("-Duser.language=zh".into());
    args.push("-Duser.country=CN".into());
    args.push("-Djava.awt.headless=false".into());
    args.push("-XX:+PerfDisableSharedMem".into());

    // ---- 13. LWJGL / 渲染相关 ----
    args.push("-Dorg.lwjgl.opengl.Window.undecorated=true".into());
    args.push("-Dorg.lwjgl.opengl.display.allowSoftwareOpenGL=false".into());
    args.push("-Dorg.lwjgl.util.NoChecks=true".into());
    // 多线程优化线程数
    args.push(format!("-Djava.util.concurrent.ForkJoinPool.common.parallelism={}", cpu_cores));

    // ---- 14. 关闭不必要的遥测 ----
    args.push("-Dminecraft.api.services=false".into());
    args.push("-Dmojang.minecraftClient.gamecore.forceFullscreen=false".into());

    args
}

// ===== G1GC 社区基准精调参数 =====
// 来源：brucethemoose/Minecraft-Performance-Flags-Benchmarks + Aikar's Flags
fn g1_tuning_args(args: &mut Vec<String>, preset: &LaunchPreset, memory_mb: u32) {
    let pause_target = match preset {
        LaunchPreset::PvP => 25,
        LaunchPreset::LargeModpack => 50,
        _ => 37,
    };
    args.push(format!("-XX:MaxGCPauseMillis={}", pause_target));
    args.push("-XX:InitiatingHeapOccupancyPercent=10".into());
    args.push("-XX:G1NewSizePercent=23".into());
    args.push("-XX:G1MaxNewSizePercent=40".into());
    let region_size = if memory_mb >= 8192 { "16M" } else { "8M" };
    args.push(format!("-XX:G1HeapRegionSize={}", region_size));
    args.push("-XX:G1MixedGCCountTarget=3".into());
    args.push("-XX:G1ReservePercent=20".into());
    args.push("-XX:G1HeapWastePercent=20".into());
    args.push("-XX:G1RSetUpdatingPauseTimePercent=5".into());
    args.push("-XX:MaxTenuringThreshold=1".into());
    args.push("-XX:GCTimeRatio=99".into());
    args.push("-XX:G1ConcMarkStepDurationMillis=5.0".into());
    args.push("-XX:G1SATBBufferEnqueueingThresholdPercent=30".into());
    args.push("-XX:G1MixedGCLiveThresholdPercent=90".into());
}

// ===== Minecraft options.txt 生成 =====

/// 根据预设生成优化的 options.txt 内容
pub fn build_options_txt(preset: &LaunchPreset, screen: &ScreenInfo) -> String {
    // 基础设置
    let mut lines = vec![
        "lang:zh_CN".to_string(),
        "fullscreen:false".to_string(),
        format!("overrideWidth:{}", screen.width),
        format!("overrideHeight:{}", screen.height),
        // 关键：解锁帧率上限（默认 120）
        "maxFps:260".to_string(),
        // 关闭垂直同步（避免锁刷新率）
        "enableVsync:false".to_string(),
    ];

    match preset {
        LaunchPreset::LowSpec => {
            lines.extend_from_slice(&[
                "graphicsMode:fast".into(),
                "renderDistance:6".into(),
                "simulationDistance:5".into(),
                "maxFps:120".into(),
                "particles:1".into(),       // 最小粒子
                "fov:0.0".into(),
                "entityShadows:false".into(),
            ]);
        }
        LaunchPreset::HighQuality => {
            lines.extend_from_slice(&[
                "graphicsMode:fancy".into(),
                "renderDistance:16".into(),
                "simulationDistance:12".into(),
                "maxFps:260".into(),
                "fov:0.0".into(),
            ]);
        }
        LaunchPreset::PvP => {
            lines.extend_from_slice(&[
                "graphicsMode:fast".into(),
                "renderDistance:8".into(),
                "simulationDistance:8".into(),
                // PvP 要超高帧率降低输入延迟
                "maxFps:0".into(),          // 0 = 无上限
                "enableVsync:false".into(),
                "particles:0".into(),       // 关闭粒子避免遮挡视野
                "fov:0.0".into(),
                "entityShadows:false".into(),
                "clouds:false".into(),
                "useVbo:true".into(),
                "ao:0".into(),              // 关闭环境光遮蔽
            ]);
        }
        LaunchPreset::LargeModpack => {
            lines.extend_from_slice(&[
                "graphicsMode:fancy".into(),
                "renderDistance:12".into(),
                "simulationDistance:10".into(),
                "maxFps:260".into(),
                "fov:0.0".into(),
            ]);
        }
    }

    // 通用推荐项
    lines.extend_from_slice(&[
        "autoJump:false".into(),
        "useVbo:true".into(),
        "mipmapLevels:4".into(),
    ]);

    lines.join("\n")
}

// ===== 屏幕分辨率检测 =====

#[derive(serde::Serialize, Clone)]
pub struct ScreenInfo {
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
}

/// 通过 Tauri AppHandle 获取主显示器分辨率
pub fn get_primary_screen(app: &tauri::AppHandle) -> ScreenInfo {
    if let Ok(Some(monitor)) = app.primary_monitor() {
        let size = monitor.size();
        let scale = monitor.scale_factor();
        return ScreenInfo {
            width: size.width,
            height: size.height,
            scale_factor: scale,
        };
    }
    #[cfg(target_os = "windows")]
    {
        let mut ps_cmd = std::process::Command::new("powershell");
        ps_cmd.args(["-Command", "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Screen]::PrimaryScreen.Bounds | ForEach-Object { '{0}x{1}' -f $_.Width, $_.Height }"]);
        ps_cmd.stdout(std::process::Stdio::piped());
        ps_cmd.stderr(std::process::Stdio::piped());
        {
            use std::os::windows::process::CommandExt;
            ps_cmd.creation_flags(0x08000000);
        }
        if let Ok(output) = ps_cmd.output() {
            let text = String::from_utf8_lossy(&output.stdout);
            if let Some(line) = text.lines().next() {
                if let Some((w, h)) = line.trim().split_once('x') {
                    if let (Ok(w), Ok(h)) = (w.parse(), h.parse()) {
                        return ScreenInfo { width: w, height: h, scale_factor: 1.0 };
                    }
                }
            }
        }
    }
    ScreenInfo { width: 1920, height: 1080, scale_factor: 1.0 }
}

pub fn build_window_args(screen: &ScreenInfo) -> Vec<String> {
    vec![
        "--width".into(), format!("{}", screen.width),
        "--height".into(), format!("{}", screen.height),
    ]
}
