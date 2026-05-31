use std::time::Instant;

#[derive(serde::Serialize)]
pub struct NetworkStatus {
    pub ok: bool,
    pub latency_ms: u64,
    pub message: String,
}

#[tauri::command]
pub async fn check_network(app: tauri::AppHandle) -> NetworkStatus {
    let start = Instant::now();
    let client = match reqwest::Client::builder()
        .user_agent("viewgame/1.0")
        .timeout(std::time::Duration::from_secs(8))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            crate::logs::log_with_app(&app, "ERROR", "Network", &format!("创建网络客户端失败: {}", e)).await;
            return NetworkStatus { ok: false, latency_ms: 0, message: "网络不可用".to_string() };
        }
    };

    match client.head("https://api.modrinth.com/v2/search").query(&[("query", "test"), ("limit", "1")]).send().await {
        Ok(resp) => {
            let latency = start.elapsed().as_millis() as u64;
            if resp.status().is_success() || resp.status().as_u16() == 400 {
                if latency < 2000 {
                    NetworkStatus { ok: true, latency_ms: latency, message: format!("网络正常 ({}ms)", latency) }
                } else if latency < 5000 {
                    NetworkStatus { ok: true, latency_ms: latency, message: format!("网络较慢 ({}ms)", latency) }
                } else {
                    NetworkStatus { ok: false, latency_ms: latency, message: format!("网络延迟过高 ({}ms)", latency) }
                }
            } else {
                NetworkStatus { ok: false, latency_ms: latency, message: format!("API 返回异常: HTTP {}", resp.status()) }
            }
        }
        Err(e) => {
            let latency = start.elapsed().as_millis() as u64;
            let msg = if e.is_timeout() {
                "网络连接超时".to_string()
            } else if e.is_connect() {
                "无法连接到网络".to_string()
            } else {
                format!("网络异常: {}", e)
            };
            crate::logs::log_with_app(&app, "ERROR", "Network", &format!("网络检测失败: {}", msg)).await;
            NetworkStatus { ok: false, latency_ms: latency, message: msg }
        }
    }
}
