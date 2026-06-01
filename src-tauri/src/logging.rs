// ViewNM 企业级日志系统
// 规范: FATAL(崩溃) ERROR(失败) WARN(容错) INFO(业务流程) DEBUG(调试)
// 生产默认 INFO, 开发 RUST_LOG=debug

use tracing_subscriber::{filter::EnvFilter, layer::SubscriberExt, util::SubscriberInitExt, Layer};
use std::io::Write;
use std::sync::Mutex;
#[allow(dead_code)]
use std::sync::atomic::{AtomicU64, Ordering};

static CMD_SEQ: AtomicU64 = AtomicU64::new(0);

// ===== 文件写入器 (viewnm.{date}.log) =====

struct DailyFileWriter {
    dir: String,
    last_date: Mutex<String>,
    file: Mutex<Option<std::fs::File>>,
}

impl DailyFileWriter {
    fn new(dir: &str) -> Self {
        Self { dir: dir.to_string(), last_date: Mutex::new(String::new()), file: Mutex::new(None) }
    }
    fn rotate(&self) -> std::fs::File {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let mut last = self.last_date.lock().unwrap();
        if *last == today {
            if let Some(ref f) = *self.file.lock().unwrap() {
                return f.try_clone().unwrap();
            }
        }
        std::fs::create_dir_all(&self.dir).ok();
        let path = std::path::PathBuf::from(&self.dir).join(format!("viewnm.{}.log", today));
        let file = std::fs::OpenOptions::new().create(true).append(true).open(&path)
            .unwrap_or_else(|_| std::fs::File::create(&path).unwrap());
        *last = today;
        *self.file.lock().unwrap() = Some(file.try_clone().unwrap());
        file
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for DailyFileWriter {
    type Writer = LogGuard;
    fn make_writer(&'a self) -> Self::Writer {
        LogGuard { file: self.rotate(), buf: Vec::new() }
    }
}

struct LogGuard { file: std::fs::File, buf: Vec<u8> }

impl Write for LogGuard {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> { self.buf.extend_from_slice(buf); Ok(buf.len()) }
    fn flush(&mut self) -> std::io::Result<()> { self.file.write_all(&self.buf)?; self.file.flush()?; self.buf.clear(); Ok(()) }
}
impl Drop for LogGuard { fn drop(&mut self) { let _ = self.flush(); } }

// ===== 初始化 =====

pub fn init(logs_dir: &str) {
    let writer = DailyFileWriter::new(logs_dir);

    let file_layer = tracing_subscriber::fmt::layer()
        .json()
        .with_target(true)
        .with_current_span(true)
        .with_writer(writer)
        .with_filter(EnvFilter::new("debug,hyper_util=warn,reqwest=warn,tower=warn"));

    #[cfg(debug_assertions)]
    {
        let stdout_layer = tracing_subscriber::fmt::layer()
            .pretty()
            .with_target(true)
            .with_line_number(true)
            .with_filter(EnvFilter::new("viewgame_lib=debug"));
        tracing_subscriber::registry().with(file_layer).with(stdout_layer).try_init().ok();
    }

    #[cfg(not(debug_assertions))]
    {
        tracing_subscriber::registry().with(file_layer).try_init().ok();
    }
}

// ===== 统一模块日志宏 =====

/// FATAL — 系统即将崩溃，需立即人工介入
#[macro_export] macro_rules! log_fatal  { ($m:expr, $($a:tt)*) => { tracing::error!(target: $m, module=$m, "FATAL: {}", format!($($a)*)); }; }
/// ERROR — 业务请求失败，需运维/研发关注
#[macro_export] macro_rules! log_error  { ($m:expr, $($a:tt)*) => { tracing::error!(target: $m, module=$m, "{}", format!($($a)*)); }; }
/// WARN — 系统异常但已自动容错恢复
#[macro_export] macro_rules! log_warn   { ($m:expr, $($a:tt)*) => { tracing::warn!(target: $m, module=$m, "{}", format!($($a)*)); }; }
/// INFO — 关键业务流程节点
#[macro_export] macro_rules! log_info   { ($m:expr, $($a:tt)*) => { tracing::info!(target: $m, module=$m, "{}", format!($($a)*)); }; }
/// DEBUG — 开发/定位问题，生产环境默认关闭
#[macro_export] macro_rules! log_debug  { ($m:expr, $($a:tt)*) => { tracing::debug!(target: $m, module=$m, "{}", format!($($a)*)); }; }

/// 带上下文和调用链的日志宏
#[macro_export]
macro_rules! log_with_ctx {
    ($level:ident, $mod:expr, $trace_id:expr, $msg:expr, $ctx:expr) => {
        tracing::$level!(target: $mod, module=$mod, trace_id=%$trace_id, message=%$msg, context=%$ctx);
    };
}

/// 生成全局调用链 ID
pub fn new_trace_id() -> String {
    format!("{:08x}", CMD_SEQ.fetch_add(1, Ordering::SeqCst))
}

// ===== 模块中文名映射 =====

pub fn module_cn(name: &str) -> &str {
    match name {
        "启动器" | "Launcher" | "launcher" => "启动器",
        "游戏管理" | "Games" | "games" => "游戏管理",
        "模组管理" | "Mods" | "mods" => "模组管理",
        "下载管理" | "Downloads" | "downloads" => "下载管理",
        "加载器" | "Loaders" | "loaders" => "加载器",
        "日志系统" | "Logs" | "logs" => "日志系统",
        "网络" | "Network" | "network" => "网络",
        "设置" | "Settings" | "settings" => "设置",
        "联机" | "MP" | "multiplayer" => "联机",
        "联机信令" | "MPSignal" | "mp_signaling" => "联机信令",
        "联机档案" | "MPProfile" | "mp_profile" => "联机档案",
        "推荐" | "Recommend" | "recommend" => "推荐",
        "皮肤" | "Skins" | "skins" => "皮肤",
        "整合包" | "Packs" | "packs" => "整合包",
        "JDK管理" | "JDK" | "jdk" => "JDK管理",
        "性能优化" | "Optimize" | "optimize" => "性能优化",
        "路径安全" | "Utils" | "utils" => "路径安全",
        _ => name,
    }
}

// ===== Tauri 命令 - 日志查询 =====

#[derive(serde::Serialize, serde::Deserialize)]
pub struct LogEntryView {
    pub timestamp: String,
    pub level: String,
    pub module: String,
    pub trace_id: String,
    pub message: String,
    pub context: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct LogQuery {
    pub level: Option<String>,
    pub module: Option<String>,
    pub search: Option<String>,
    pub limit: Option<usize>,
    pub dev_mode: Option<bool>,
}

#[tauri::command]
pub fn query_logs(date: String, query: LogQuery) -> Result<Vec<LogEntryView>, String> {
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    let logs_dir = std::path::PathBuf::from(&appdata).join("com.tauri-app.viewgame").join("logs");
    let mut path = logs_dir.join(format!("viewnm.{}.log", date));
    if !path.exists() { path = logs_dir.join(format!("{}.log", date)); }
    if !path.exists() { return Ok(Vec::new()); }

    let content = std::fs::read_to_string(&path).map_err(|e| format!("{}", e))?;
    let lines: Vec<&str> = content.lines().collect();
    let total = lines.len();
    let limit = query.limit.unwrap_or(500);
    let start = total.saturating_sub(limit);

    let results: Vec<LogEntryView> = lines[start..].iter()
        .filter_map(|line| parse_to_view(line))
        .filter(|v| {
            if !query.dev_mode.unwrap_or(false) && v.level == "DEBUG" { return false; }
            if let Some(ref lv) = query.level { if !v.level.eq_ignore_ascii_case(lv) { return false; } }
            if let Some(ref m) = query.module { if !v.module.to_lowercase().contains(&m.to_lowercase()) { return false; } }
            if let Some(ref s) = query.search {
                let hay = format!("{} {} {}", v.message, v.module, v.trace_id);
                if !hay.to_lowercase().contains(&s.to_lowercase()) { return false; }
            }
            true
        })
        .collect();
    Ok(results)
}

#[tauri::command]
pub fn get_log_dates() -> Result<Vec<String>, String> {
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    let logs_dir = std::path::PathBuf::from(&appdata).join("com.tauri-app.viewgame").join("logs");
    if !logs_dir.exists() { return Ok(Vec::new()); }
    let mut dates: Vec<String> = std::fs::read_dir(&logs_dir).map_err(|e| format!("{}", e))?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let clean = name.replace("viewnm.", "").replace(".log", "");
            if clean.len() == 10 { Some(clean) } else { None }
        })
        .collect();
    dates.sort_by(|a,b| b.cmp(a));
    dates.dedup();
    Ok(dates)
}

#[tauri::command]
pub fn get_log_detail(date: String, trace_id: String) -> Result<Vec<LogEntryView>, String> {
    let mut all = query_logs(date, LogQuery { level: None, module: None, search: None, limit: Some(9999), dev_mode: Some(true) })?;
    all.retain(|e| e.trace_id == trace_id);
    Ok(all)
}

fn parse_to_view(line: &str) -> Option<LogEntryView> {
    // tracing JSON
    if line.trim_start().starts_with('{') {
        let v: serde_json::Value = serde_json::from_str(line).ok()?;
        let ts = v.get("timestamp").and_then(|t| t.as_str()).unwrap_or("");
        let lv = v.get("level").and_then(|t| t.as_str()).unwrap_or("INFO");
        let target = v.get("target").and_then(|t| t.as_str()).unwrap_or("");
        let fields = v.get("fields");
        let msg = fields.and_then(|f| f.get("message")).and_then(|s| s.as_str()).unwrap_or("");
        let raw_module = fields.and_then(|f| f.get("module")).and_then(|s| s.as_str()).unwrap_or(target);
        let module = module_cn(raw_module);
        let trace_id = fields.and_then(|f| f.get("trace_id")).and_then(|s| s.as_str()).unwrap_or("").to_string();
        let ctx = fields.map(|f| f.to_string()).unwrap_or_default();
        return Some(LogEntryView { timestamp: ts.into(), level: lv.into(), module: module.into(), trace_id, message: msg.into(), context: ctx });
    }
    // 旧文本格式
    if let Some(rest) = line.strip_prefix('[') {
        let parts: Vec<&str> = rest.splitn(4, "] [").collect();
        if parts.len() >= 4 {
            return Some(LogEntryView { timestamp: parts[0].into(), level: parts[1].into(), module: module_cn(parts[2]).into(), trace_id: String::new(), message: parts[3].trim_end_matches(']').into(), context: rest.into() });
        }
    }
    None
}
