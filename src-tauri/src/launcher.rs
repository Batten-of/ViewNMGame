use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;
// 日志已通过 log_with_app → tracing subscriber 统一管理
use tauri::Emitter;

static GAME_PID: Mutex<Option<u32>> = Mutex::new(None);

fn game_pid_lock() -> std::sync::MutexGuard<'static, Option<u32>> {
    GAME_PID.lock().unwrap_or_else(|e| {
        // 锁中毒：前一个持有者 panic 了，恢复锁继续使用
        e.into_inner()
    })
}

#[derive(serde::Serialize)]
pub struct LaunchResult {
    pub success: bool,
    pub message: String,
    pub pid: Option<u32>,
}

#[tauri::command]
pub async fn launch_minecraft(
    app: tauri::AppHandle,
    version_id: String,
    install_dir: String,
    java_path: String,
    memory_mb: u32,
    jvm_args: String,
    launch_preset: String,
) -> LaunchResult {
    let version_path = PathBuf::from(&install_dir).join("MC_versions").join(&version_id);
    let json_path = version_path.join(format!("{}.json", version_id));

    let json_content = match std::fs::read_to_string(&json_path) {
        Ok(c) => c,
        Err(e) => return LaunchResult { success: false, message: format!("读取版本 JSON 失败: {}", e), pid: None },
    };
    let meta: serde_json::Value = match serde_json::from_str(&json_content) {
        Ok(v) => v,
        Err(e) => return LaunchResult { success: false, message: format!("解析版本 JSON 失败: {}", e), pid: None },
    };

    // 解析 inheritsFrom 继承链，合并父版本的所有字段
    let meta = resolve_inherited_meta(meta, &install_dir);

    let main_class = meta.get("mainClass")
        .and_then(|v| v.as_str())
        .unwrap_or("net.minecraft.client.main.Main");

    // 构建 classpath（包含自身 + 父版本 libraries + JAR）
    let classpath = build_full_classpath(&version_id, &meta, &install_dir);

    let java_exe = if !java_path.is_empty() { java_path } else { "java".to_string() };
    let assets_dir = resolve_assets_dir(&version_id, &meta, &install_dir);
    let asset_index = meta.get("assetIndex")
        .and_then(|v| v.get("id")).and_then(|v| v.as_str())
        .unwrap_or("legacy");

    // 检查游戏版本对应的 JDK 版本
    let required_jdk = check_required_jdk(&version_id, &meta);
    let java_version = detect_java_version(&java_exe);
    let java_major = java_version.unwrap_or(required_jdk.unwrap_or(8));
    if let Some(req) = required_jdk {
        if let Some(actual) = java_version {
            if actual < req - 1 || actual > req + 1 {
                let msg = format!("{} 推荐使用 JDK {}，当前 JDK 版本为 {}。请先在设置中配置正确的 JDK 路径。",
                    version_id, req, actual);
                return LaunchResult { success: false, message: msg, pid: None };
            }
        }
    }

    // ---- 性能优化：使用优化引擎生成 JVM 参数 ----
    let preset = match launch_preset.as_str() {
        "low_spec" => crate::optimize::LaunchPreset::LowSpec,
        "pvp" => crate::optimize::LaunchPreset::PvP,
        "large_modpack" => crate::optimize::LaunchPreset::LargeModpack,
        _ => crate::optimize::LaunchPreset::HighQuality,
    };
    let cpu_cores = num_cpus::get() as u32;
    let jvm_args_vec = crate::optimize::build_jvm_args(&preset, memory_mb, java_major, cpu_cores);

    // ---- 屏幕分辨率 ----
    let screen = crate::optimize::get_primary_screen(&app);
    let window_args = crate::optimize::build_window_args(&screen);

    // options.txt — 首次启动注入优化后的游戏配置
    let options_path = version_path.join("options.txt");
    if !options_path.exists() {
        let opts = crate::optimize::build_options_txt(&preset, &screen);
        let _ = std::fs::write(&options_path, opts);
    }

    let mut cmd = Command::new(&java_exe);

    // JVM 优化参数
    for arg in &jvm_args_vec {
        cmd.arg(arg);
    }

    // 用户自定义 JVM 参数（追加，可覆盖默认值）
    for arg in jvm_args.split_whitespace() {
        if !arg.is_empty() { cmd.arg(arg); }
    }

    // classpath + 主类
    cmd.arg("-cp").arg(&classpath).arg(main_class);

    // 窗口参数（匹配屏幕分辨率）
    for arg in &window_args {
        cmd.arg(arg);
    }

    // 游戏参数
    cmd.arg("--username").arg("Player")
       .arg("--version").arg(&version_id)
       .arg("--gameDir").arg(version_path.to_string_lossy().as_ref())
       .arg("--assetsDir").arg(assets_dir.to_string_lossy().as_ref())
       .arg("--assetIndex").arg(asset_index)
       .arg("--uuid").arg("00000000-0000-0000-0000-000000000000")
       .arg("--accessToken").arg("0")
       .arg("--userType").arg("mojang")
       .arg("--versionType").arg("release")
       .arg("--locale").arg("zh_CN");

    // 游戏日志输出到版本目录
    let log_path = version_path.join("game.log");
    if let Ok(log_file) = std::fs::File::create(&log_path) {
        let out = log_file.try_clone().ok();
        let err = log_file.try_clone().ok();
        if out.is_none() || err.is_none() {
            crate::logs::log_with_app(&app, "WARN", "启动器", "无法克隆游戏日志文件句柄，游戏输出将不写入文件").await;
        }
        cmd.stdout(out.map(Stdio::from).unwrap_or(Stdio::null()))
           .stderr(err.map(Stdio::from).unwrap_or(Stdio::null()));
    }

    match cmd.spawn() {
        Ok(mut child) => {
            let pid = child.id();
            *game_pid_lock() = Some(pid);

            // ---- 进程优先级优化（Windows）----
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::io::AsRawHandle;
                // ABOVE_NORMAL: 比普通进程高但不会抢占音频驱动
                // HIGH 会在加载世界时抢音频线程导致爆音
                unsafe {
                    let handle: *mut std::ffi::c_void = child.as_raw_handle() as _;
                    const ABOVE_NORMAL_PRIORITY_CLASS: u32 = 0x00008000;
                    extern "system" {
                        fn SetPriorityClass(handle: *mut std::ffi::c_void, priority: u32) -> i32;
                    }
                    SetPriorityClass(handle, ABOVE_NORMAL_PRIORITY_CLASS);
                }
            }

            let app_clone = app.clone();
            let vid = version_id.clone();
            let vid_for_log = vid.clone();
            let jvm_summary = jvm_args_vec.iter()
                .filter(|a| a.starts_with("-Xm") || a.starts_with("-XX:+Use"))
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            // 后台监控进程退出
            tokio::spawn(async move {
                let exit_code = match child.wait() {
                    Ok(status) => status.code().unwrap_or(-1),
                    Err(e) => {
                        crate::logs::log_with_app(&app_clone, "ERROR", "启动器", &format!("游戏进程等待失败 | 原因: {}", e)).await;
                        -1
                    }
                };
                *game_pid_lock() = None;
                let payload = serde_json::json!({ "exit_code": exit_code, "version_id": vid });
                if let Err(e) = app_clone.emit("game-exited", payload) {
                    crate::logs::log_with_app(&app_clone, "ERROR", "启动器", &format!("发送游戏退出事件失败 | 原因: {}", e)).await;
                }
                crate::logs::log_with_app(&app_clone, "INFO", "启动器", &format!("Minecraft 进程已退出 | PID: {} | 退出码: {}", pid, exit_code)).await;
            });
            crate::logs::log_with_app(&app, "INFO", "启动器", &format!("Minecraft 已启动 | 版本: {} | PID: {} | Java: {} | 内存: {}MB | 预设: {} | 屏幕: {}x{} | GC: {}", vid_for_log, pid, java_exe, memory_mb, preset.label(), screen.width, screen.height, jvm_summary)).await;
            LaunchResult {
                success: true,
                message: format!("游戏已启动 (PID: {}, 预设: {}, {}x{})",
                    pid, preset.label(), screen.width, screen.height),
                pid: Some(pid),
            }
        }
        Err(e) => {
            crate::logs::log_with_app(&app, "ERROR", "启动器", &format!("启动失败 | 原因: {}", e)).await;
            LaunchResult { success: false, message: format!("启动失败: {}", e), pid: None }
        }
    }
}

#[tauri::command]
pub async fn stop_minecraft(app: tauri::AppHandle) -> LaunchResult {
    let pid = *game_pid_lock();
    if let Some(p) = pid {
        let killed = if cfg!(target_os = "windows") {
            let mut tk = Command::new("taskkill");
            tk.args(&["/f", "/pid", &p.to_string()]);
            tk.stdout(std::process::Stdio::piped());
            tk.stderr(std::process::Stdio::piped());
            #[cfg(target_os = "windows")]
            { use std::os::windows::process::CommandExt; tk.creation_flags(0x08000000); }
            tk.output().map(|o| o.status.success()).unwrap_or(false)
        } else {
            Command::new("kill").arg(p.to_string()).output()
                .map(|o| o.status.success()).unwrap_or(false)
        };
        if !killed {
            crate::logs::log_with_app(&app, "WARN", "启动器", &format!("无法强制关闭游戏进程 | PID: {}", p)).await;
        }
        if killed {
            return LaunchResult { success: true, message: format!("游戏进程 {} 已关闭", p), pid: None };
        }
    }
    LaunchResult { success: false, message: "未找到运行中的游戏进程".to_string(), pid: None }
}

/// 根据游戏版本确定推荐的 JDK 主版本
fn check_required_jdk(version_id: &str, meta: &serde_json::Value) -> Option<i32> {
    if let Some(jv) = meta.get("javaVersion").and_then(|v| v.get("majorVersion")) {
        if let Some(major) = jv.as_i64() {
            return Some(major as i32);
        }
    }
    // fallback: 从版本号中提取 MC 版本推断 JDK
    let game_ver = extract_game_version(version_id);
    let parts: Vec<&str> = game_ver.split('.').collect();
    let major_ver: i32 = if parts.len() > 1 { parts[1].parse().unwrap_or(0) } else { parts[0].parse().unwrap_or(0) };
    if major_ver >= 21 { Some(21) }
    else if major_ver >= 18 { Some(17) }
    else if major_ver >= 16 { Some(16) }
    else if major_ver >= 12 { Some(8) }
    else { Some(8) }
}

fn detect_java_version(java_path: &str) -> Option<i32> {
    let mut cmd = Command::new(java_path);
    cmd.arg("-version");
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let output = cmd.output().ok()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    for line in stderr.lines() {
        if line.contains("version") {
            if let Some(ver_str) = line.split('"').nth(1) {
                let parts: Vec<&str> = ver_str.split('.').collect();
                let major = parts.first().and_then(|s| s.parse::<i32>().ok())?;
                if major == 1 && parts.len() > 1 {
                    return parts[1].parse::<i32>().ok();
                }
                return Some(major);
            }
        }
    }
    None
}

fn build_classpath(dir: &PathBuf, cp: &mut String) -> std::io::Result<()> {
    if !dir.exists() { return Ok(()); }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() { build_classpath(&path, cp)?; }
        else if path.extension().map(|e| e == "jar").unwrap_or(false) {
            if !cp.is_empty() { cp.push(';'); }
            cp.push_str(path.to_string_lossy().as_ref());
        }
    }
    Ok(())
}

// ===== inheritsFrom 继承解析 =====

/// 从 loader 版本 ID 中提取原始 Minecraft 版本号
/// "fabric-loader-0.16.10-1.21.4" → "1.21.4"
/// "1.21.4-forge-52.0.0" → "1.21.4"
/// "quilt-loader-0.26.2-1.21.4" → "1.21.4"
/// "1.21.4" → "1.21.4"
fn extract_game_version(version_id: &str) -> String {
    if let Some(after) = version_id.strip_prefix("fabric-loader-") {
        if let Some(pos) = after.rfind('-') {
            return after[pos+1..].to_string();
        }
        return after.to_string();
    }
    if let Some(after) = version_id.strip_prefix("quilt-loader-") {
        if let Some(pos) = after.rfind('-') {
            return after[pos+1..].to_string();
        }
        return after.to_string();
    }
    if let Some(pos) = version_id.find("-forge-") {
        return version_id[..pos].to_string();
    }
    version_id.to_string()
}

/// 将父版本 JSON 合并到子版本中（子版本字段优先）
fn merge_json_inherit(mut child: serde_json::Value, parent: &serde_json::Value) -> serde_json::Value {
    // 继承顶层字段（子有则跳过）
    for key in &["assetIndex", "javaVersion", "type", "minecraftArguments", "downloads", "assets"] {
        if child.get(key).is_none() {
            if let Some(val) = parent.get(key) {
                child[key] = val.clone();
            }
        }
    }

    // 合并 libraries：父 first，子追加（按 name 去重）
    let parent_libs = parent.get("libraries").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let child_libs = child.get("libraries").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let mut merged_libs = parent_libs;
    for lib in &child_libs {
        let lib_name = lib.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if lib_name.is_empty() || !merged_libs.iter().any(|l| l.get("name").and_then(|v| v.as_str()) == Some(lib_name)) {
            merged_libs.push(lib.clone());
        }
    }
    child["libraries"] = serde_json::Value::Array(merged_libs);

    // 合并 arguments
    if let Some(child_args) = child.get("arguments") {
        if let Some(parent_args) = parent.get("arguments") {
            let mut merged_args = parent_args.clone();
            if let Some(child_game) = child_args.get("game").and_then(|v| v.as_array()) {
                if let Some(arr) = merged_args.get_mut("game").and_then(|v| v.as_array_mut()) {
                    for g in child_game { arr.push(g.clone()); }
                }
            }
            if let Some(child_jvm) = child_args.get("jvm").and_then(|v| v.as_array()) {
                if let Some(arr) = merged_args.get_mut("jvm").and_then(|v| v.as_array_mut()) {
                    for j in child_jvm { arr.push(j.clone()); }
                }
            }
            child["arguments"] = merged_args;
        }
    }

    child
}

/// 递归解析 inheritsFrom 继承链，返回合并后的版本 JSON
fn resolve_inherited_meta(child: serde_json::Value, install_dir: &str) -> serde_json::Value {
    resolve_inherited_meta_depth(child, install_dir, 0)
}

fn resolve_inherited_meta_depth(child: serde_json::Value, install_dir: &str, depth: u32) -> serde_json::Value {
    if depth > 10 { return child; } // 防止循环继承栈溢出
    let parent_id = match child.get("inheritsFrom").and_then(|v| v.as_str()) {
        Some(id) => id.to_string(),
        None => return child,
    };

    let parent_json_path = PathBuf::from(install_dir)
        .join("MC_versions")
        .join(&parent_id)
        .join(format!("{}.json", parent_id));

    let parent_content = match std::fs::read_to_string(&parent_json_path) {
        Ok(c) => c,
        Err(_) => return child,
    };
    let parent_meta: serde_json::Value = match serde_json::from_str(&parent_content) {
        Ok(v) => v,
        Err(_) => return child,
    };

    let parent_meta = resolve_inherited_meta_depth(parent_meta, install_dir, depth + 1);
    merge_json_inherit(child, &parent_meta)
}

/// 查找实际的 game JAR 路径
fn find_jar_path(version_id: &str, meta: &serde_json::Value, install_dir: &str) -> Option<PathBuf> {
    let version_dir = PathBuf::from(install_dir).join("MC_versions").join(version_id);

    // 1. 本版本目录下的 {version_id}.jar
    let own_jar = version_dir.join(format!("{}.jar", version_id));
    if own_jar.exists() {
        return Some(own_jar);
    }

    // 2. 自包含目录：{assetBaseVersion}.jar（如 fabric-loader 目录下的 1.21.11.jar）
    if let Some(base_ver) = meta.get("assetBaseVersion").and_then(|v| v.as_str()) {
        let base_jar = version_dir.join(format!("{}.jar", base_ver));
        if base_jar.exists() {
            return Some(base_jar);
        }
    }

    // 3. 兼容 inheritsFrom：父版本目录
    if let Some(parent_id) = meta.get("inheritsFrom").and_then(|v| v.as_str()) {
        let parent_jar = PathBuf::from(install_dir)
            .join("MC_versions")
            .join(parent_id)
            .join(format!("{}.jar", parent_id));
        if parent_jar.exists() {
            return Some(parent_jar);
        }
    }

    // 4. 兜底：扫描目录下任意 .jar
    if let Ok(entries) = std::fs::read_dir(&version_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "jar").unwrap_or(false)
                && !path.file_name().map(|n| n == "forge-installer.jar").unwrap_or(false) {
                return Some(path);
            }
        }
    }

    None
}

/// 构建完整 classpath：自身 libraries + 父版本 libraries + JAR
fn build_full_classpath(version_id: &str, meta: &serde_json::Value, install_dir: &str) -> String {
    let mut classpath = String::new();

    let own_lib_dir = PathBuf::from(install_dir)
        .join("MC_versions")
        .join(version_id)
        .join("libraries");
    let _ = build_classpath(&own_lib_dir, &mut classpath);

    if let Some(parent_id) = meta.get("inheritsFrom").and_then(|v| v.as_str()) {
        let parent_lib_dir = PathBuf::from(install_dir)
            .join("MC_versions")
            .join(parent_id)
            .join("libraries");
        let _ = build_classpath(&parent_lib_dir, &mut classpath);
    }

    if let Some(jar_path) = find_jar_path(version_id, meta, install_dir) {
        if !classpath.is_empty() { classpath.push(';'); }
        classpath.push_str(jar_path.to_string_lossy().as_ref());
    }

    classpath
}

/// 解析 assets 目录（本版本优先 → assetBaseVersion 回退 → inheritsFrom 回退）
fn resolve_assets_dir(version_id: &str, meta: &serde_json::Value, install_dir: &str) -> PathBuf {
    let own_assets = PathBuf::from(install_dir)
        .join("MC_versions")
        .join(version_id)
        .join("assets");

    if own_assets.join("indexes").exists() {
        return own_assets;
    }

    // 自包含目录的 assets 回退：检查自定义 assetBaseVersion
    if let Some(base_ver) = meta.get("assetBaseVersion").and_then(|v| v.as_str()) {
        let base_assets = PathBuf::from(install_dir)
            .join("MC_versions")
            .join(base_ver)
            .join("assets");
        if base_assets.join("indexes").exists() {
            return base_assets;
        }
    }

    // 兼容旧的 inheritsFrom 模式
    if let Some(parent_id) = meta.get("inheritsFrom").and_then(|v| v.as_str()) {
        let parent_assets = PathBuf::from(install_dir)
            .join("MC_versions")
            .join(parent_id)
            .join("assets");
        if parent_assets.join("indexes").exists() {
            return parent_assets;
        }
    }

    own_assets
}
