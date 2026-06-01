// ViewNM 日志系统 — 企业级双通道日志
// sync_log: 同步写盘，异步/同步代码均可调用，崩溃也不丢数据
// log_with_app: Tauri 异步日志，走 Rust tracing
// println!: 实时输出到 Tauri 控制台 (pnpm tauri dev 可见)

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::Manager;

// ===== 全局请求计数器 =====
static REQ_ID: AtomicU64 = AtomicU64::new(0);

pub fn next_req_id() -> u64 {
    REQ_ID.fetch_add(1, Ordering::SeqCst)
}

// ===== 同步日志 (企业级) =====
/// 立即写入日志文件，sync_all 强制刷盘
/// 用法: log!("INFO", "MP", "创建房间开始, req_id:{}", id);
#[macro_export]
macro_rules! log {
    // 简版
    ($level:expr, $mod:expr, $msg:expr) => {
        $crate::logs::sync_log_impl($level, $mod, $msg, None)
    };
    // 带参数
    ($level:expr, $mod:expr, $fmt:expr, $($arg:tt)*) => {
        $crate::logs::sync_log_impl($level, $mod, &format!($fmt, $($arg)*), None)
    };
}

#[macro_export]
macro_rules! log_enter {
    ($mod:expr, $fn_name:expr) => {
        let _req_id = $crate::logs::next_req_id();
        $crate::logs::sync_log_impl("INFO", $mod,
            &format!(">> {} 开始 [req:{}]", $fn_name, _req_id), None);
    };
}

#[macro_export]
macro_rules! log_exit {
    ($mod:expr, $fn_name:expr, $result:expr) => {
        $crate::logs::sync_log_impl("INFO", $mod,
            &format!("<< {} 完成: {}", $fn_name, $result), None);
    };
    ($mod:expr, $fn_name:expr) => {
        $crate::logs::sync_log_impl("INFO", $mod,
            &format!("<< {} 完成", $fn_name), None);
    };
}

#[macro_export]
macro_rules! log_step {
    ($mod:expr, $step:expr, $msg:expr) => {
        $crate::logs::sync_log_impl("INFO", $mod,
            &format!("  [{}/?] {}", $step, $msg), None);
    };
}

#[macro_export]
macro_rules! log_err {
    ($mod:expr, $fn_name:expr, $error:expr) => {
        $crate::logs::sync_log_impl("ERROR", $mod,
            &format!("!! {} 错误: {:?}", $fn_name, $error), None);
    };
}

pub fn sync_log_impl(level: &str, module: &str, message: &str, _req_id: Option<u64>) {
    let now = chrono::Local::now();
    let date = now.format("%Y-%m-%d").to_string();
    let timestamp = now.format("%H:%M:%S%.3f").to_string();

    // 1. 实时输出到控制台 (pnpm tauri dev 可见)
    println!("[LOG] [{}] [{}] {}", level, module, message);

    // 2. 写盘 (崩溃不丢)
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    let mut path = PathBuf::from(&appdata);
    path.push("com.tauri-app.viewgame");
    path.push("logs");
    let _ = std::fs::create_dir_all(&path);
    path.push(format!("{}.log", date));

    let line = format!("[{}] [{}] [{}] {}\n", timestamp, level, module, message);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true).append(true).open(&path)
    {
        let _ = f.write_all(line.as_bytes());
        let _ = f.flush();
        let _ = f.sync_all();
    }
}

// ===== Tauri 异步日志 =====

pub async fn log_with_app(_app: &tauri::AppHandle, level: &str, mod_name: &str, message: &str) {
    match level {
        "ERROR" => tracing::error!(module=%mod_name, "{}", message),
        "WARN"  => tracing::warn!(module=%mod_name, "{}", message),
        "INFO"  => tracing::info!(module=%mod_name, "{}", message),
        "DEBUG" => tracing::debug!(module=%mod_name, "{}", message),
        _       => tracing::info!(module=%mod_name, "{}", message),
    }
}

pub async fn write_log(app_dir: &str, level: &str, module: &str, message: &str) {
    let now = chrono::Local::now();
    let date = now.format("%Y-%m-%d").to_string();
    let timestamp = now.format("%H:%M:%S%.3f").to_string();

    let mut path = PathBuf::from(app_dir);
    path.push("logs");
    let _ = std::fs::create_dir_all(&path);
    path.push(format!("{}.log", date));

    let line = format!("[{}] [{}] [{}] {}\n", timestamp, level, module, message);

    match tokio::fs::OpenOptions::new()
        .create(true).append(true).open(&path).await
    {
        Ok(mut f) => {
            let _ = tokio::io::AsyncWriteExt::write_all(&mut f, line.as_bytes()).await;
        }
        Err(e) => {
            eprintln!("log write error: {}", e);
        }
    }
}

// ===== Tauri 命令日志 =====

#[tauri::command]
pub async fn log_event(app: tauri::AppHandle, level: String, module: String, message: String) {
    log_with_app(&app, &level, &module, &message).await;
}

// ===== 日志查询 =====

#[derive(Debug, Serialize, Deserialize)]
pub struct LogFileInfo {
    pub date: String,
    pub path: String,
    pub size: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub module: String,
    pub message: String,
}

#[tauri::command]
pub async fn get_game_log(install_dir: String, version_id: String) -> Result<String, String> {
    let path = PathBuf::from(&install_dir)
        .join("MC_versions")
        .join(&version_id)
        .join("game.log");
    tokio::fs::read_to_string(&path)
        .await
        .map_err(|e| format!("读取游戏日志失败: {}", e))
}

pub async fn get_log_dates(app: tauri::AppHandle) -> Result<Vec<LogFileInfo>, String> {
    let app_dir = app.path().app_data_dir()
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| format!("{}", e))?;
    let logs_dir = PathBuf::from(&app_dir).join("logs");

    if !logs_dir.exists() { return Ok(Vec::new()); }

    let mut files = Vec::new();
    let mut entries = tokio::fs::read_dir(&logs_dir).await
        .map_err(|e| format!("读取日志目录失败: {}", e))?;

    while let Some(entry) = entries.next_entry().await
        .map_err(|e| format!("读取日志条目失败: {}", e))? {
        let path = entry.path();
        if path.extension().map(|e| e == "log").unwrap_or(false) {
            let stem = path.file_stem().unwrap_or_default().to_string_lossy();
            let size = entry.metadata().await.map(|m| m.len()).unwrap_or(0);
            files.push(LogFileInfo {
                date: stem.to_string(),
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
    app: tauri::AppHandle,
    date: String,
) -> Result<Vec<LogEntry>, String> {
    let app_dir = app.path().app_data_dir()
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| format!("{}", e))?;
    let path = PathBuf::from(&app_dir).join("logs").join(format!("{}.log", date));

    if !path.exists() { return Ok(Vec::new()); }

    let content = tokio::fs::read_to_string(&path).await
        .map_err(|e| format!("读取日志失败: {}", e))?;

    let entries = content.lines()
        .filter_map(|line| {
            // JSON 格式 (tracing)
            if line.trim_start().starts_with('{') {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                    return Some(LogEntry {
                        timestamp: v.get("timestamp").and_then(|t| t.as_str()).unwrap_or("").to_string(),
                        level: v.get("level").and_then(|l| l.as_str()).unwrap_or("INFO").to_string(),
                        module: v.get("fields").and_then(|f| f.get("module"))
                            .and_then(|m| m.as_str()).unwrap_or("").to_string(),
                        message: v.get("fields").and_then(|f| f.get("message"))
                            .and_then(|m| m.as_str()).unwrap_or(line).to_string(),
                    });
                }
            }
            // 旧文本格式 [HH:MM:SS.ms] [LEVEL] [MODULE] message
            if let Some(start) = line.find('[') {
                let rest = &line[start..];
                let parts: Vec<&str> = rest.splitn(4, "] [").collect();
                if parts.len() >= 4 {
                    return Some(LogEntry {
                        timestamp: parts[0].trim_start_matches('[').to_string(),
                        level: parts[1].to_string(),
                        module: parts[2].to_string(),
                        message: parts[3].trim_end_matches(']').to_string(),
                    });
                }
            }
            None
        })
        .collect();

    Ok(entries)
}

#[tauri::command]
pub async fn clear_logs(app: tauri::AppHandle, date: Option<String>) -> Result<String, String> {
    let app_dir = app.path().app_data_dir()
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| format!("{}", e))?;
    let logs_dir = PathBuf::from(&app_dir).join("logs");

    if let Some(d) = date {
        let path = logs_dir.join(format!("{}.log", d));
        if path.exists() {
            tokio::fs::remove_file(&path).await
                .map_err(|e| format!("删除日志失败: {}", e))?;
        }
        Ok(format!("已清除 {} 的日志", d))
    } else {
        if logs_dir.exists() {
            let mut entries = tokio::fs::read_dir(&logs_dir).await
                .map_err(|e| format!("读取日志目录失败: {}", e))?;
            while let Some(entry) = entries.next_entry().await.ok().flatten() {
                if entry.path().extension().map(|e| e == "log").unwrap_or(false) {
                    let _ = tokio::fs::remove_file(entry.path()).await;
                }
            }
        }
        Ok("已清除所有日志".into())
    }
}
