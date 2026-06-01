// V-Link 联机模块 — 昵称 + 会话持久化
use rand::Rng;
use std::path::PathBuf;

fn generate_nick() -> String {
    let chars: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789".chars().collect();
    let mut rng = rand::thread_rng();
    (0..6).map(|_| chars[rng.gen_range(0..chars.len())]).collect()
}

#[tauri::command]
pub fn get_or_create_nickname(app_dir: String) -> String {
    let config_path = PathBuf::from(&app_dir).join("config.json");
    if let Ok(json_str) = std::fs::read_to_string(&config_path) {
        if let Ok(mut cfg) = serde_json::from_str::<serde_json::Value>(&json_str) {
            if let Some(nick) = cfg.get("vlink_nickname").and_then(|v| v.as_str()) {
                return nick.to_string();
            }
            let nick = generate_nick();
            cfg["vlink_nickname"] = serde_json::Value::String(nick.clone());
            let _ = std::fs::write(&config_path, serde_json::to_string_pretty(&cfg).unwrap_or_default());
            return nick;
        }
    }
    generate_nick()
}

#[tauri::command]
pub fn save_vlink_session(app_dir: String, session: serde_json::Value) -> Result<(), String> {
    let path = PathBuf::from(&app_dir).join("vlink_session.json");
    std::fs::write(&path, serde_json::to_string_pretty(&session).unwrap_or_default())
        .map_err(|e| format!("保存失败: {}", e))
}

#[tauri::command]
pub fn load_vlink_session(app_dir: String) -> Result<serde_json::Value, String> {
    let path = PathBuf::from(&app_dir).join("vlink_session.json");
    let json = std::fs::read_to_string(&path).map_err(|_| "session不存在".to_string())?;
    serde_json::from_str(&json).map_err(|e| format!("解析失败: {}", e))
}

#[tauri::command]
pub fn clear_vlink_session(app_dir: String) -> Result<(), String> {
    let _ = std::fs::remove_file(PathBuf::from(&app_dir).join("vlink_session.json"));
    Ok(())
}
