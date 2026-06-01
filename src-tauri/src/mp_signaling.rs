// ViewNM Signal Client — Cloudflare Worker REST API 调用
use serde::{Deserialize, Serialize};

pub const SIGNAL_URL: &str = "https://viewnm-signal.we007oneday.workers.dev";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RoomHost {
    pub peer_id: String,
    pub multiaddr: String,
    pub nat_type: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateResponse {
    pub ok: bool,
    #[serde(default)]
    pub room_code: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JoinResponse {
    pub ok: bool,
    #[serde(default)]
    pub host: Option<RoomHost>,
    #[serde(default)]
    pub member_count: Option<u32>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BasicResponse {
    pub ok: bool,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub member_count: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub uptime: u64,
}

const UA: &str = "ViewNMGame/1.0";
const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(UA)
        .connect_timeout(TIMEOUT)
        .timeout(TIMEOUT)
        .build()
        .map_err(|e| format!("HTTP 客户端创建失败: {}", e))
}

pub async fn create_room(
    room_id: &str,
    password_hash: Option<&str>,
    peer_id: &str,
    multiaddr: &str,
    nat_type: &str,
) -> Result<CreateResponse, String> {
    let c = client()?;
    let body = serde_json::json!({
        "room_id": room_id,
        "password_hash": password_hash,
        "peer_id": peer_id,
        "multiaddr": multiaddr,
        "nat_type": nat_type,
    });

    let resp = c
        .post(format!("{}/create", SIGNAL_URL))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("创建房间失败: {}", e))?;

    resp.json::<CreateResponse>()
        .await
        .map_err(|e| format!("解析创建响应失败: {}", e))
}

pub async fn join_room(
    room_id_or_code: &str,
    password: Option<&str>,
) -> Result<JoinResponse, String> {
    let c = client()?;
    let body = serde_json::json!({
        "room_id_or_code": room_id_or_code,
        "password": password,
    });

    let resp = c
        .post(format!("{}/join", SIGNAL_URL))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("加入房间失败: {}", e))?;

    resp.json::<JoinResponse>()
        .await
        .map_err(|e| format!("解析加入响应失败: {}", e))
}

pub async fn heartbeat(room_id: &str, peer_id: &str) -> Result<(), String> {
    let c = client()?;
    let body = serde_json::json!({ "room_id": room_id, "peer_id": peer_id });

    let _ = c
        .post(format!("{}/heartbeat", SIGNAL_URL))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("心跳失败: {}", e))?;

    Ok(())
}

pub async fn destroy_room(room_id: &str) -> Result<(), String> {
    let c = client()?;
    let body = serde_json::json!({ "room_id": room_id });

    let _ = c
        .post(format!("{}/destroy", SIGNAL_URL))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("删除房间失败: {}", e))?;

    Ok(())
}

pub async fn update_members(room_id: &str, peer_id: &str) -> Result<u32, String> {
    let c = client()?;
    let body = serde_json::json!({ "room_id": room_id, "peer_id": peer_id });

    let resp = c
        .post(format!("{}/members", SIGNAL_URL))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("更新成员失败: {}", e))?;

    let r = resp
        .json::<BasicResponse>()
        .await
        .map_err(|e| format!("解析成员响应失败: {}", e))?;

    Ok(r.member_count.unwrap_or(1))
}

pub async fn health_check() -> Result<bool, String> {
    let c = client()?;
    let resp = c
        .get(format!("{}/health", SIGNAL_URL))
        .send()
        .await
        .map_err(|_| false);

    match resp {
        Ok(r) => {
            let h: Result<HealthResponse, _> = r.json().await;
            Ok(h.is_ok() && h.unwrap().ok)
        }
        Err(_) => Ok(false),
    }
}
