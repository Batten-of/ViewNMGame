/// JVM 参数优化引擎 + 屏幕分辨率检测
/// 根据 Java 版本、内存大小、CPU 核心数和预设场景生成最优 JVM 参数

// Settings types used by other modules that import optimize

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

    // ---- 1. 堆内存 ----
    let xmx = format!("-Xmx{}m", memory_mb);
    let xms = if preset == &LaunchPreset::LowSpec {
        format!("-Xms{}m", memory_mb / 4) // 低配从 1/4 起步，延迟分配
    } else {
        format!("-Xms{}m", memory_mb / 2) // 一般预分配一半
    };
    args.push(xmx);
    args.push(xms);

    // ---- 2. GC 选择（根据 Java 版本）----
    let gc_threads = cpu_cores.max(2) as u32;
    match java_major {
        // Java 8
        8 => {
            args.push("-XX:+UseG1GC".into());
            args.push(format!("-XX:ParallelGCThreads={}", gc_threads));
            args.push(format!("-XX:ConcGCThreads={}", (gc_threads / 2).max(1)));
            if preset == &LaunchPreset::LowSpec {
                args.push("-XX:MaxGCPauseMillis=150".into());
                args.push("-XX:G1NewSizePercent=20".into());
                args.push("-XX:G1ReservePercent=10".into());
            } else if preset == &LaunchPreset::PvP {
                args.push("-XX:MaxGCPauseMillis=50".into());
                args.push("-XX:G1HeapRegionSize=4m".into());
            }
        }
        // Java 17+
        17..=20 => {
            match preset {
                LaunchPreset::PvP | LaunchPreset::HighQuality => {
                    args.push("-XX:+UseZGC".into());
                    args.push(format!("-XX:ConcGCThreads={}", (gc_threads / 2).max(1)));
                    if preset == &LaunchPreset::PvP {
                        args.push("-XX:ZCollectionInterval=5".into());
                    }
                }
                _ => {
                    args.push("-XX:+UseG1GC".into());
                    args.push(format!("-XX:ParallelGCThreads={}", gc_threads));
                }
            }
            args.push("-XX:+UnlockExperimentalVMOptions".into());
        }
        // Java 21+
        _ => {
            match preset {
                LaunchPreset::PvP => {
                    args.push("-XX:+UseZGC".into());
                    args.push("-XX:+ZGenerational".into());
                    args.push("-XX:ZCollectionInterval=5".into());
                    args.push(format!("-XX:ConcGCThreads={}", (gc_threads / 2).max(1)));
                }
                LaunchPreset::HighQuality => {
                    args.push("-XX:+UseZGC".into());
                    args.push("-XX:+ZGenerational".into());
                    args.push(format!("-XX:ConcGCThreads={}", (gc_threads / 2).max(1)));
                }
                LaunchPreset::LargeModpack => {
                    args.push("-XX:+UseG1GC".into());
                    args.push(format!("-XX:ParallelGCThreads={}", gc_threads));
                    args.push("-XX:MaxGCPauseMillis=200".into());
                    args.push("-XX:G1HeapRegionSize=16m".into());
                }
                _ => {
                    args.push("-XX:+UseG1GC".into());
                    args.push(format!("-XX:ParallelGCThreads={}", gc_threads));
                }
            }
        }
    }

    // ---- 3. JIT 编译优化 ----
    match preset {
        LaunchPreset::LowSpec => {
            // 快速启动，只用 C1 编译器
            args.push("-XX:TieredStopAtLevel=1".into());
            args.push("-XX:CICompilerCount=2".into());
        }
        LaunchPreset::PvP => {
            // 提前编译热路径，减少运行时编译延迟
            args.push("-XX:TieredCompilation".into());
            args.push("-XX:CompileThreshold=1500".into());
        }
        LaunchPreset::LargeModpack => {
            // 快速启动，减少类验证
            args.push("-XX:TieredStopAtLevel=1".into());
            args.push("-XX:CICompilerCount=2".into());
        }
        _ => {}
    }

    // ---- 4. 大页内存（仅 Linux + Java 17+）----
    #[cfg(target_os = "linux")]
    if java_major >= 17 && preset != &LaunchPreset::LowSpec {
        args.push("-XX:+UseTransparentHugePages".into());
    }

    // ---- 5. 去重字符串 ----
    if java_major >= 8 {
        args.push("-XX:+UseStringDeduplication".into());
    }

    // ---- 6. 大型整合包专用 ----
    if preset == &LaunchPreset::LargeModpack {
        args.push("-XX:+IgnoreUnrecognizedVMOptions".into());
        args.push("-Dfml.readTimeout=300".into());
        args.push("-Dfml.queryResult=confirm".into());
        args.push("-XX:MetaspaceSize=256m".into());
        args.push("-XX:MaxMetaspaceSize=512m".into());
        args.push("-XX:MaxPermSize=256m".into());
        args.push("-XX:+UseAdaptiveGCBoundary".into());
    }

    // ---- 7. PvP 网络优化 ----
    if preset == &LaunchPreset::PvP {
        args.push("-Djava.net.preferIPv4Stack=true".into());
        args.push("-Dcom.sun.management.jmxremote=false".into());
    }

    // ---- 8. 通用优化 ----
    args.push("-XX:+DisableExplicitGC".into());
    args.push("-Dfile.encoding=UTF-8".into());
    args.push("-Duser.language=zh".into());
    args.push("-Duser.country=CN".into());
    args.push("-Djava.awt.headless=false".into());
    args.push("-Dorg.lwjgl.opengl.display.allowSoftwareOpenGL=false".into());

    // ---- 9. 关闭遥测/诊断（非多人/在线场景不需要）----
    args.push("-XX:+PerfDisableSharedMem".into());
    args.push("-Djava.util.concurrent.ForkJoinPool.common.parallelism=4".into());

    args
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
    // 回退：尝试标准检测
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
        if let Ok(output) = ps_cmd.output()
        {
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
    // 最终回退
    ScreenInfo { width: 1920, height: 1080, scale_factor: 1.0 }
}

/// 生成 Minecraft 窗口参数：匹配屏幕分辨率的全屏无边框窗口
pub fn build_window_args(screen: &ScreenInfo) -> Vec<String> {
    vec![
        format!("--width"), format!("{}", screen.width),
        format!("--height"), format!("{}", screen.height),
        // 不添加 --fullscreen（独占全屏），从而获得无边框窗口效果
        // 窗口会填满屏幕但保留任务栏可见（类似窗口最大化）
    ]
}
