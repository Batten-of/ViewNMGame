use std::io::copy;
use std::path::PathBuf;
use std::process::Command;
use tauri::Manager;
// 日志已通过 log_with_app → tracing subscriber 统一管理

const UA: &str = "viewgame/1.0";

#[derive(serde::Serialize, Clone)]
pub struct JdkInfo {
    pub version: String,
    pub download_url: String,
    pub file_name: String,
    pub size: i64,
}

#[derive(serde::Serialize, Clone)]
pub struct DetectedJdk {
    pub path: String,
    pub version: String,
    pub major: i32,
    pub source: String,
}

// ===== Microsoft JDK 版本信息 =====
fn ms_jdk_versions() -> Vec<(&'static str, String)> {
    let arch = if std::env::consts::ARCH == "x86_64" { "x64" } else { "aarch64" };
    vec![
        ("17", format!("https://aka.ms/download-jdk/microsoft-jdk-17-windows-{}.zip", arch)),
        ("21", format!("https://aka.ms/download-jdk/microsoft-jdk-21-windows-{}.zip", arch)),
    ]
}

// ===== 获取可下载的 JDK 列表 =====
#[tauri::command]
pub async fn fetch_jdk_versions() -> Result<Vec<JdkInfo>, String> {
    let mut results = Vec::new();

    // 微软 JDK（优先）
    for (ver, url) in ms_jdk_versions() {
        results.push(JdkInfo {
            version: format!("JDK {} (Microsoft)", ver),
            download_url: url.to_string(),
            file_name: format!("ms-jdk-{}-windows.zip", ver),
            size: 0,
        });
    }

    // JDK 8 用 Adoptium GitHub
    let repo = "adoptium/temurin8-binaries";
    let url = format!("https://api.github.com/repos/{}/releases/latest", repo);
    let client = reqwest::Client::builder().user_agent(UA).build().map_err(|e| e.to_string())?;
    if let Ok(resp) = client.get(&url).header("User-Agent", UA).send().await {
        if let Ok(text) = resp.text().await {
            if let Ok(release) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(assets) = release.get("assets").and_then(|a| a.as_array()) {
                    let suffix = "x64_windows";
                    let mut selected = None;
                    for a in assets {
                        let n = a.get("name").and_then(|x| x.as_str()).unwrap_or("");
                        if n.contains(suffix) && n.ends_with(".zip") { selected = Some(a); break; }
                    }
                    if selected.is_none() { selected = assets.first(); }
                    if let Some(a) = selected {
                        results.push(JdkInfo {
                            version: "JDK 8 (Adoptium)".to_string(),
                            download_url: a.get("browser_download_url").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            file_name: a.get("name").and_then(|x| x.as_str()).unwrap_or("jdk8.zip").to_string(),
                            size: a.get("size").and_then(|x| x.as_i64()).unwrap_or(0),
                        });
                    }
                }
            }
        }
    }

    Ok(results)
}

// ===== 下载并解压 JDK（平台托管，不依赖 PATH） =====
#[tauri::command]
pub async fn install_downloaded_jdk(
    app: tauri::AppHandle,
    download_url: String,
    file_name: String,
    install_dir: String,
) -> Result<String, String> {
    install_downloaded_jdk_inner(&app, &download_url, &file_name, &install_dir).await
}

/// 递归查找 java.exe
fn find_java(dir: &PathBuf) -> Option<PathBuf> {
    let exe_name = if cfg!(target_os = "windows") { "java.exe" } else { "java" };
    let direct = dir.join("bin").join(exe_name);
    if direct.exists() { return Some(direct); }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                let bin = p.join("bin").join(exe_name);
                if bin.exists() { return Some(bin); }
                let nested = find_java(&p);
                if nested.is_some() { return nested; }
            }
        }
    }
    None
}

/// 保存 JDK 路径到配置
fn save_jdk_path(app: &tauri::AppHandle, path: &str) {
    let config_dir = app.path().app_data_dir().unwrap_or_default();
    let config_path = config_dir.join("config.json");
    if let Ok(content) = std::fs::read_to_string(&config_path) {
        if let Ok(mut cfg) = serde_json::from_str::<serde_json::Value>(&content) {
            let arr = cfg.get_mut("installed_jdks").and_then(|v| v.as_array_mut());
            if let Some(a) = arr {
                if !a.iter().any(|x| x.as_str() == Some(path)) {
                    a.push(serde_json::Value::String(path.to_string()));
                }
            } else {
                cfg["installed_jdks"] = serde_json::json!([path]);
            }
            if let Ok(json_str) = serde_json::to_string_pretty(&cfg) {
                let _ = std::fs::write(&config_path, json_str);
            }
        }
    }
}

/// 递归扫描目录，查找 java.exe（深度限制 2 层）
fn scan_dir_for_java(dir: &PathBuf, depth: u32) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if depth > 2 || !dir.exists() { return found; }
    let exe = if cfg!(target_os = "windows") { "java.exe" } else { "java" };
    let direct = dir.join("bin").join(exe);
    if direct.exists() { found.push(direct); }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                let bin = p.join("bin").join(exe);
                if bin.exists() { found.push(bin); }
                else { found.extend(scan_dir_for_java(&p, depth + 1)); }
            }
        }
    }
    found
}

/// 通过 where 命令查找所有 PATH 中的 java.exe
fn find_java_in_path() -> Vec<PathBuf> {
    if !cfg!(target_os = "windows") { return Vec::new(); }
    let mut wcmd = Command::new("where");
    wcmd.arg("java");
    wcmd.stdout(std::process::Stdio::piped());
    wcmd.stderr(std::process::Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        wcmd.creation_flags(0x08000000);
    }
    if let Ok(out) = wcmd.output() {
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| PathBuf::from(l.trim().to_string()))
            .filter(|p| p.exists())
            .collect()
    } else {
        Vec::new()
    }
}

// ===== 系统 JDK 检测 =====
async fn detect_system_jdks_inner(app: &tauri::AppHandle) -> Vec<DetectedJdk> {
    let mut results = Vec::new();

    let mut add_jdk = |path: &str, source: &str| {
        if results.iter().any(|r: &DetectedJdk| r.path == path) { return; }
        if let Ok(ver) = detect_java_version(path) {
            let major = parse_major(&ver);
            results.push(DetectedJdk { path: path.to_string(), version: ver, major, source: source.to_string() });
        }
    };

    // 1. 平台自管的便携 JDK
    let portable_dir = app.path().app_data_dir().map(|p| p.join("jdk").join("portable")).unwrap_or_default();
    for java in scan_dir_for_java(&portable_dir, 0) {
        add_jdk(&java.to_string_lossy(), "platform");
    }

    // 2. JAVA_HOME 环境变量
    if let Ok(jh) = std::env::var("JAVA_HOME") {
        let test = format!(r"{}\bin\java.exe", jh.trim_end_matches('\\'));
        add_jdk(&test, "system");
    }

    // 3. 所有 PATH 中的 java（用 where 返回全部匹配）
    for p in find_java_in_path() {
        add_jdk(&p.to_string_lossy(), "system");
    }

    // 4. 扫描 Windows 常见 JDK 安装目录
    let common_dirs: Vec<PathBuf> = vec![
        PathBuf::from(r"C:\Program Files\Java"),
        PathBuf::from(r"C:\Program Files\Eclipse Adoptium"),
        PathBuf::from(r"C:\Program Files\Eclipse Foundation"),
        PathBuf::from(r"C:\Program Files\Microsoft"),
        PathBuf::from(r"C:\Program Files\OpenJDK"),
        PathBuf::from(r"C:\Program Files\BellSoft"),
        PathBuf::from(r"C:\Program Files\Zulu"),
        PathBuf::from(r"C:\Program Files\AdoptOpenJDK"),
        PathBuf::from(r"C:\Program Files\Oracle\Java"),
        PathBuf::from(r"C:\Program Files (x86)\Java"),
        PathBuf::from(r"C:\Program Files\Semeru"),
        PathBuf::from(r"C:\Program Files\GraalVM"),
        PathBuf::from(r"C:\Program Files\ojdkbuild"),
        PathBuf::from(r"C:\Program Files\RedHat"),
    ];
    for dir in &common_dirs {
        for java in scan_dir_for_java(dir, 0) {
            add_jdk(&java.to_string_lossy(), "system");
        }
    }

    // 5. 扫描 JDK 常见手动安装/解压位置（用户目录）
    if let Ok(home) = std::env::var("USERPROFILE") {
        let user_dirs: Vec<PathBuf> = vec![
            PathBuf::from(&home).join(".jdks"),
            PathBuf::from(&home).join("jdks"),
            PathBuf::from(&home).join("java"),
            PathBuf::from(&home).join(".sdkman"),
            PathBuf::from(&home).join("scoop").join("apps"),
        ];
        for dir in &user_dirs {
            for java in scan_dir_for_java(dir, 0) {
                add_jdk(&java.to_string_lossy(), "system");
            }
        }
    }

    // 6. 配置中记录的已安装 JDK
    let config_path = app.path().app_data_dir().map(|p| p.join("config.json")).unwrap_or_default();
    if config_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&config_path) {
            if let Ok(cfg) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(installed) = cfg.get("installed_jdks").and_then(|v| v.as_array()) {
                    for val in installed {
                        let p = val.as_str().unwrap_or("");
                        if !p.is_empty() {
                            add_jdk(p, "platform");
                        }
                    }
                }
            }
        }
    }

    results.sort_by(|a, b| b.major.cmp(&a.major));
    let jdk_list: Vec<String> = results.iter().map(|j| format!("JDK{}({})", j.major, j.source)).collect();
    crate::logs::log_with_app(app, "INFO", "JDK管理", &format!("检测到 {} 个 JDK | 列表: {}", results.len(), jdk_list.join(", "))).await;
    results
}

// ===== 公开命令 =====
#[tauri::command]
pub async fn detect_system_jdks(app: tauri::AppHandle) -> Result<Vec<DetectedJdk>, String> {
    Ok(detect_system_jdks_inner(&app).await)
}

/// 根据游戏版本确保 JDK 可用，检测不到则自动下载安装
#[tauri::command]
pub async fn ensure_jdk_for_version(
    app: tauri::AppHandle,
    game_version: String,
    install_dir: String,
) -> Result<String, String> {
    let parts: Vec<&str> = game_version.split('.').collect();
    let major: i32 = if parts.len() > 1 { parts[1].parse().unwrap_or(0) } else { parts[0].parse().unwrap_or(0) };
    let need = if major >= 21 { 21 } else if major >= 18 { 17 } else if major >= 16 { 16 } else { 8 };

    let jdks = detect_system_jdks_inner(&app).await;
    for j in &jdks {
        if j.major >= need {
            crate::logs::log_with_app(&app, "INFO", "JDK管理", &format!("游戏 {} 选择 JDK{} | 版本: {} | 来源: {}", game_version, j.major, j.version, j.source)).await;
            return Ok(j.path.clone());
        }
    }

    // 自动下载并解压
    crate::logs::log_with_app(&app, "INFO", "JDK管理", &format!("游戏 {} 需要 JDK{} | 未检测到已安装版本，自动下载安装", game_version, need)).await;
    let (url, fname) = match need {
        21 => ("https://aka.ms/download-jdk/microsoft-jdk-21-windows-x64.zip".to_string(), "jdk21.zip".to_string()),
        17 => ("https://aka.ms/download-jdk/microsoft-jdk-17-windows-x64.zip".to_string(), "jdk17.zip".to_string()),
        16 => ("https://aka.ms/download-jdk/microsoft-jdk-17-windows-x64.zip".to_string(), "jdk17.zip".to_string()),
        _ => {
            let c = reqwest::Client::builder().user_agent(UA).build().map_err(|e| e.to_string())?;
            let r = c.get("https://api.github.com/repos/adoptium/temurin8-binaries/releases/latest")
                .header("User-Agent", UA).send().await.map_err(|e| e.to_string())?;
            let t = r.text().await.unwrap_or_else(|e| {
                let app_clone = app.clone();
                tokio::spawn(async move {
                    crate::logs::log_with_app(&app_clone, "ERROR", "JDK管理", &format!("读取 Adoptium API 响应失败 | 原因: {}", e)).await;
                });
                String::new()
            });
            let v: serde_json::Value = serde_json::from_str(&t).unwrap_or_else(|e| {
                let app_clone = app.clone();
                tokio::spawn(async move {
                    crate::logs::log_with_app(&app_clone, "ERROR", "JDK管理", &format!("解析 Adoptium API 响应失败 | 原因: {}", e)).await;
                });
                serde_json::Value::Null
            });
            let a = v.get("assets").and_then(|x| x.as_array()).cloned().unwrap_or_default();
            let u = a.iter().find(|a| a.get("name").and_then(|n| n.as_str()).unwrap_or("").contains("x64_windows") && a.get("name").and_then(|n| n.as_str()).unwrap_or("").ends_with(".zip"))
                .and_then(|a| a.get("browser_download_url").and_then(|u| u.as_str())).unwrap_or("").to_string();
            if u.is_empty() {
                crate::logs::log_with_app(&app, "ERROR", "JDK管理", "未找到 Adoptium JDK 8 Windows x64 下载链接").await;
            }
            (u, "jdk8.zip".to_string())
        }
    };
    install_downloaded_jdk_inner(&app, &url, &fname, &install_dir).await
}

/// 内部：下载+解压 JDK
async fn install_downloaded_jdk_inner(app: &tauri::AppHandle, download_url: &str, file_name: &str, install_dir: &str) -> Result<String, String> {
    let jdk_dir = PathBuf::from(install_dir).join("jdk").join("portable");
    tokio::fs::create_dir_all(&jdk_dir).await.map_err(|e| format!("创建目录失败: {}", e))?;

    let dest = jdk_dir.join(file_name);
    let client = reqwest::Client::builder().user_agent(UA).build().map_err(|e| e.to_string())?;
    let resp = client.get(download_url).header("User-Agent", UA).send().await.map_err(|e| format!("下载失败: {}", e))?;
    let bytes = resp.bytes().await.map_err(|e| format!("读取失败: {}", e))?;
    tokio::fs::write(&dest, &bytes).await.map_err(|e| format!("保存失败: {}", e))?;

    // 解压
    let extract_root = jdk_dir.join(file_name.replace(".zip", ""));
    if extract_root.exists() { tokio::fs::remove_dir_all(&extract_root).await.ok(); }

    let zip_file = std::fs::File::open(&dest).map_err(|e| format!("打开 ZIP 失败: {}", e))?;
    let mut archive = zip::ZipArchive::new(zip_file).map_err(|e| format!("读取 ZIP 失败: {}", e))?;
    for i in 0..archive.len() {
        if let Ok(mut entry) = archive.by_index(i) {
            let relative = entry.name().split('/').skip(1).collect::<Vec<_>>().join("/");
            if relative.is_empty() { continue; }
            let out_path = extract_root.join(&relative);
            if entry.is_dir() { std::fs::create_dir_all(&out_path).ok(); }
            else if let Some(parent) = out_path.parent() { std::fs::create_dir_all(parent).ok(); if let Ok(mut out) = std::fs::File::create(&out_path) { let _ = copy(&mut entry, &mut out); } }
        }
    }

    let java_exe = find_java(&extract_root);
    let final_path = match java_exe { Some(p) => { let s = p.to_string_lossy().to_string(); save_jdk_path(app, &s); s } None => extract_root.to_string_lossy().to_string() };
    let _ = std::fs::remove_file(&dest);
    crate::logs::log_with_app(app, "INFO", "JDK管理", &format!("JDK 就绪 | 路径: {}", final_path)).await;
    Ok(final_path)
}

// ===== 工具函数 =====
fn detect_java_version(java_path: &str) -> Result<String, String> {
    let mut cmd = Command::new(java_path);
    cmd.arg("-version");
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let output = cmd.output()
        .map_err(|e| format!("执行失败: {}", e))?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    for line in stderr.lines() {
        if line.contains("version") {
            return Ok(line.trim().to_string());
        }
    }
    Err("未找到版本信息".to_string())
}

fn parse_major(ver_str: &str) -> i32 {
    if let Some(between) = ver_str.split('"').nth(1) {
        let parts: Vec<&str> = between.split('.').collect();
        let first = parts.first().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
        if first == 1 && parts.len() > 1 {
            return parts.get(1).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
        }
        return first;
    }
    0
}

// ===== 扫描已下载的安装文件 =====
#[tauri::command]
pub async fn scan_downloaded_jdk_installers(install_dir: String) -> Vec<String> {
    let portable = PathBuf::from(&install_dir).join("jdk").join("portable");
    if !portable.exists() { return Vec::new(); }
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&portable) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                for ver in &["8", "17", "21"] {
                    if name.contains(ver) && !found.contains(&format!("JDK {} (Microsoft)", ver))
                        && !found.contains(&format!("JDK {} (Adoptium)", ver)) {
                        let label = if name.contains("8") { format!("JDK 8 (Adoptium)") } else { format!("JDK {} (Microsoft)", ver) };
                        found.push(label);
                    }
                }
            }
        }
    }
    found
}
