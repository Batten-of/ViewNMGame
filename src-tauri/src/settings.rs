use std::path::PathBuf;
use std::process::Command;
use tauri::Manager;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct AppConfig {
    pub memory_mb: u32,
    pub java_path: String,
    pub install_dir: String,
    pub jvm_args: String,
    pub window_width: u32,
    pub window_height: u32,
    pub theme_accent: String,
    pub theme_custom_color: String,
    #[serde(default)]
    pub jdk_map: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub installed_jdks: Vec<String>,
    #[serde(default)]
    pub last_played_version: String,
    #[serde(default = "default_launch_preset")]
    pub launch_preset: String,
    #[serde(default)]
    pub alpha_agreed: bool,
}

fn default_launch_preset() -> String { "high_quality".to_string() }

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            memory_mb: 2048,
            java_path: String::new(),
            install_dir: String::new(),
            jvm_args: String::new(),
            window_width: 1200,
            window_height: 800,
            theme_accent: "blue".to_string(),
            theme_custom_color: String::new(),
            jdk_map: std::collections::HashMap::new(),
            installed_jdks: Vec::new(),
            last_played_version: String::new(),
            launch_preset: "high_quality".to_string(),
            alpha_agreed: false,
        }
    }
}

#[derive(serde::Serialize)]
pub struct JavaInfo {
    pub installed: bool,
    pub version: String,
    pub path: String,
}

#[derive(serde::Serialize)]
pub struct SystemInfo {
    pub os: String,
    pub arch: String,
    pub memory_total_mb: u64,
    pub cpu_cores: u32,
    pub screen_width: u32,
    pub screen_height: u32,
}

fn check_java_sync() -> JavaInfo {
    let mut cmd = Command::new("java");
    cmd.arg("-version");
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let result = cmd.output();

    match result {
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let version = stderr.lines().next().unwrap_or("未知").to_string();
            JavaInfo {
                installed: true,
                version,
                path: "java".to_string(),
            }
        }
        Err(_) => JavaInfo {
            installed: false,
            version: "未安装".to_string(),
            path: String::new(),
        },
    }
}

#[tauri::command]
pub async fn check_java() -> JavaInfo {
    tokio::task::spawn_blocking(check_java_sync)
        .await
        .unwrap_or(JavaInfo {
            installed: false,
            version: "检查失败".to_string(),
            path: String::new(),
        })
}

#[tauri::command]
pub async fn get_default_install_dir(app: tauri::AppHandle) -> String {
    app.path()
        .app_data_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| ".".to_string())
}

#[tauri::command]
pub async fn detect_system(app: tauri::AppHandle) -> SystemInfo {
    let screen = crate::optimize::get_primary_screen(&app);
    SystemInfo {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        memory_total_mb: 8192,
        cpu_cores: num_cpus::get() as u32,
        screen_width: screen.width,
        screen_height: screen.height,
    }
}

#[tauri::command]
pub async fn get_config(app_dir: String) -> AppConfig {
    let config_path = PathBuf::from(&app_dir).join("config.json");
    if config_path.exists() {
        if let Ok(content) = tokio::fs::read_to_string(&config_path).await {
            if let Ok(config) = serde_json::from_str::<AppConfig>(&content) {
                return config;
            }
        }
    }
    AppConfig::default()
}

#[tauri::command]
pub async fn save_config(app_dir: String, config: AppConfig) -> Result<(), String> {
    let config_path = PathBuf::from(&app_dir).join("config.json");
    let json = serde_json::to_string_pretty(&config)
        .map_err(|e| format!("序列化配置失败: {}", e))?;
    tokio::fs::write(&config_path, &json)
        .await
        .map_err(|e| format!("保存配置失败: {}", e))?;
    Ok(())
}
