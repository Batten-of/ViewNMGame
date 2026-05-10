use std::path::PathBuf;
use chrono::Local;
use tauri::Manager;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct LogEntry {
    pub time: String,
    pub level: String,
    pub module: String,
    pub message: String,
}

#[derive(serde::Serialize)]
pub struct LogFileInfo {
    pub date: String,
    pub path: String,
    pub size: u64,
}

// 日志写入（纯路径版）
pub async fn write_log(app_dir: &str, level: &str, module: &str, message: &str) {
    let logs_dir = PathBuf::from(app_dir).join("logs");
    if !logs_dir.exists() {
        tokio::fs::create_dir_all(&logs_dir).await.ok();
    }

    let date = Local::now().format("%Y-%m-%d").to_string();
    let time = Local::now().format("%H:%M:%S%.3f").to_string();
    let log_path = logs_dir.join(format!("{}.log", date));

    let entry = serde_json::json!({
        "time": time,
        "level": level,
        "module": module,
        "message": message,
    });

    let line = format!("{}\n", entry.to_string());
    if let Ok(mut file) = tokio::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .await
    {
        use tokio::io::AsyncWriteExt;
        let _ = file.write_all(line.as_bytes()).await;
    }

    // 也输出到控制台
    eprintln!("[{}] [{}] [{}] {}", time, level, module, message);
}

// 日志写入（AppHandle 版，自动获取目录）
pub async fn log_with_app(app: &tauri::AppHandle, level: &str, module: &str, message: &str) {
    let app_dir = app.path()
        .app_data_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    write_log(&app_dir, level, module, message).await;
}

// 可被前端调用的日志命令
#[tauri::command]
pub async fn log_event(app: tauri::AppHandle, level: String, module: String, message: String) {
    log_with_app(&app, &level, &module, &message).await;
}

// 读取游戏日志
#[tauri::command]
pub async fn get_game_log(install_dir: String, version_id: String) -> Result<String, String> {
    let log_path = PathBuf::from(&install_dir).join("MC_versions").join(&version_id).join("game.log");
    if log_path.exists() {
        tokio::fs::read_to_string(&log_path).await.map_err(|e| format!("读取游戏日志失败: {}", e))
    } else {
        Ok("暂无游戏日志".to_string())
    }
}

#[tauri::command]
pub async fn get_log_dates(app_dir: String) -> Result<Vec<LogFileInfo>, String> {
    let logs_dir = PathBuf::from(&app_dir).join("logs");
    if !logs_dir.exists() {
        return Ok(Vec::new());
    }

    let mut files = Vec::new();
    let mut read_dir = tokio::fs::read_dir(&logs_dir)
        .await
        .map_err(|e| format!("读取日志目录失败: {}", e))?;

    while let Some(entry) = read_dir.next_entry().await.map_err(|e| format!("读取目录项失败: {}", e))? {
        let path = entry.path();
        if path.extension().map(|e| e == "log").unwrap_or(false) {
            let date = path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let size = entry.metadata().await.map(|m| m.len()).unwrap_or(0);
            files.push(LogFileInfo {
                date,
                path: path.to_string_lossy().to_string(),
                size,
            });
        }
    }

    files.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(files)
}

#[tauri::command]
pub async fn get_log_entries(
    app_dir: String,
    date: String,
) -> Result<Vec<LogEntry>, String> {
    let log_path = PathBuf::from(&app_dir).join("logs").join(format!("{}.log", date));

    if !log_path.exists() {
        return Ok(Vec::new());
    }

    let content = tokio::fs::read_to_string(&log_path)
        .await
        .map_err(|e| format!("读取日志文件失败: {}", e))?;

    let mut entries = Vec::new();
    for line in content.lines() {
        if let Ok(entry) = serde_json::from_str::<LogEntry>(line) {
            entries.push(entry);
        }
    }
    entries.reverse();

    Ok(entries)
}

#[tauri::command]
pub async fn clear_logs(app_dir: String, date: Option<String>) -> Result<String, String> {
    let logs_dir = PathBuf::from(&app_dir).join("logs");

    if let Some(d) = date {
        // 删除指定日期的日志
        let log_path = logs_dir.join(format!("{}.log", d));
        if log_path.exists() {
            tokio::fs::remove_file(&log_path)
                .await
                .map_err(|e| format!("删除日志文件失败: {}", e))?;
        }
        Ok(format!("已清除 {} 的日志", d))
    } else {
        // 清空所有日志
        if logs_dir.exists() {
            tokio::fs::remove_dir_all(&logs_dir)
                .await
                .map_err(|e| format!("清除日志目录失败: {}", e))?;
            tokio::fs::create_dir_all(&logs_dir).await.ok();
        }
        Ok("已清除所有日志".to_string())
    }
}
