// ViewNM Multiplayer — P2P 联机核心
// 房间管理 / NAT 检测 / 信令通信

use serde::{Deserialize, Serialize};
use std::sync::{Mutex, LazyLock};
use std::time::Duration;
use tokio::sync::mpsc;
use tracing;

// ===== 类型 =====

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomState {
    pub room_id: String,
    pub role: String,
    pub peer_id: String,
    pub nat_type: String,
    pub is_connected: bool,
    pub connection_type: String,
    pub remote_peer_id: Option<String>,
    pub member_count: u32,
    pub game_tunnel_active: bool,
    pub tunnel_port: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MpEvent {
    pub timestamp: String,
    pub event_type: String,
    pub peer_id: Option<String>,
    pub message: String,
}

pub enum SwarmAction {
    CreateRoom { room_id: String, password_hash: Option<String> },
    JoinRoom { room_code: String, password: Option<String> },
    LeaveRoom,
    DestroyRoom,
    StartTunnel { local_port: u16 },
    StopTunnel,
    Heartbeat,
}

// ===== 全局状态 =====

static ACTION_SENDER: LazyLock<Mutex<Option<mpsc::Sender<SwarmAction>>>> =
    LazyLock::new(|| Mutex::new(None));

static ROOM_STATE: LazyLock<Mutex<Option<RoomState>>> =
    LazyLock::new(|| Mutex::new(None));

static EVENT_QUEUE: LazyLock<Mutex<Vec<MpEvent>>> =
    LazyLock::new(|| Mutex::new(Vec::new()));

// ===== 工具 =====

macro_rules! mp_log {
    ($app:expr, $level:expr, $msg:expr) => {
        crate::logs::log_with_app(&$app, $level, "联机", $msg)
    };
    ($app:expr, $level:expr, $fmt:expr, $($arg:tt)*) => {
        crate::logs::log_with_app(&$app, $level, "联机", &format!($fmt, $($arg)*))
    };
}

fn push_event(event_type: &str, peer_id: Option<&str>, message: &str) {
    if let Ok(mut q) = EVENT_QUEUE.lock() {
        q.push(MpEvent {
            timestamp: chrono::Utc::now().to_rfc3339(),
            event_type: event_type.into(),
            peer_id: peer_id.map(|s| s.into()),
            message: message.into(),
        });
    }
}

fn generate_room_id() -> String {
    format!("room-{}", &uuid::Uuid::new_v4().to_string()[..8])
}

fn generate_peer_id() -> String {
    let uuid_str = uuid::Uuid::new_v4().to_string();
    format!("12D3KooW{}", &uuid_str[..32])
}

pub fn p2p_test_stun() -> String {
    let socket = match std::net::UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => return format!("BindFailed({})", e),
    };
    let _ = socket.set_read_timeout(Some(Duration::from_secs(3)));
    let request: [u8; 20] = [
        0x00, 0x01, 0x00, 0x08, 0x21, 0x12, 0xa4, 0x42,
        0,0,0,0, 0,0,0,0, 0,0,0,0,
    ];
    if socket.send_to(&request, "74.125.200.127:19302").is_ok() {
        let mut buf = [0u8; 2048];
        if socket.recv_from(&mut buf).is_ok() { return "Cone".into(); }
    }
    "Symmetric".into()
}

async fn run_host_loop(room_id: String, peer_id: String, mut rx: mpsc::Receiver<SwarmAction>) {
    let mut interval = tokio::time::interval(Duration::from_secs(60));
    loop {
        tokio::select! {
            action = rx.recv() => {
                match action {
                    Some(SwarmAction::LeaveRoom) | Some(SwarmAction::DestroyRoom) => break,
                    Some(SwarmAction::StartTunnel { local_port }) => {
                        if let Ok(mut s) = ROOM_STATE.lock() {
                            if let Some(ref mut state) = *s {
                                state.game_tunnel_active = true;
                                state.tunnel_port = Some(local_port);
                            }
                        }
                    }
                    Some(SwarmAction::StopTunnel) => {
                        if let Ok(mut s) = ROOM_STATE.lock() {
                            if let Some(ref mut state) = *s {
                                state.game_tunnel_active = false;
                                state.tunnel_port = None;
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ = interval.tick() => {
                let is_active = ROOM_STATE.lock().map(|s| s.is_some()).unwrap_or(false);
                if is_active {
                    let _ = crate::mp_signaling::heartbeat(&room_id, &peer_id).await;
                }
            }
        }
    }
}

// ===== Tauri 命令 =====

/// 诊断 ping — 验证 Tauri IPC 是否正常
#[tauri::command]
pub fn mp_ping() -> Result<String, String> {
    Ok("pong".into())
}

/// 创建联机房间
#[tauri::command]
pub fn create_room() -> serde_json::Value {
    tracing::info!(module=%"联机", "创建联机房间开始");
    let room_id = generate_room_id();
    tracing::debug!(module=%"联机", "生成房间ID: {}", room_id);
    let peer_id = generate_peer_id();
    tracing::debug!(module=%"联机", "生成节点ID: {}", peer_id);
    let state = RoomState { room_id, role: "host".into(), peer_id, nat_type: "Unknown".into(), is_connected: false, connection_type: "none".into(), remote_peer_id: None, member_count: 1, game_tunnel_active: false, tunnel_port: None };
    let _ = ROOM_STATE.lock().map(|mut s| *s = Some(state.clone()));
    let json = serde_json::to_value(&state).unwrap_or(serde_json::json!({"error":"serialize"}));
    tracing::info!(module=%"联机", "联机房间创建完成 | 房间ID: {}", json.get("room_id").and_then(|v| v.as_str()).unwrap_or("-"));
    json
}

/// 加入房间
#[tauri::command]
pub async fn join_room(room_code: String, password: Option<String>) -> Result<RoomState, String> {
    tracing::info!(module=%"联机", "加入联机房间 | 房间码: {}", room_code);
    let resp = crate::mp_signaling::join_room(&room_code, password.as_deref()).await
        .map_err(|e| { tracing::error!(module=%"联机", "查询房间失败 | 原因: {}", e); format!("查询房间失败: {}", e) })?;
    if !resp.ok { let e = resp.error.unwrap_or("房间不存在".into()); tracing::error!(module=%"联机", "加入房间被拒绝 | 原因: {}", e); return Err(e); }
    let host = resp.host.ok_or("房间信息不完整")?;
    let peer_id = generate_peer_id();
    let state = RoomState { room_id: room_code, role: "guest".into(), peer_id, nat_type: "Unknown".into(), is_connected: false, connection_type: "connecting".into(), remote_peer_id: Some(host.peer_id), member_count: resp.member_count.unwrap_or(1) + 1, game_tunnel_active: false, tunnel_port: None };
    let _ = ROOM_STATE.lock().map(|mut s| *s = Some(state.clone()));
    tracing::info!(module=%"联机", "加入联机房间成功 | 在线人数: {}", resp.member_count.unwrap_or(1) + 1);
    Ok(state)
}

#[tauri::command]
pub fn leave_room() -> String {
    tracing::info!(module=%"联机", "退出联机房间");
    let tx = ACTION_SENDER.lock().ok().and_then(|mut s| s.take());
    drop(tx);
    let _ = ROOM_STATE.lock().map(|mut s| *s = None);
    "已退出联机房间".into()
}

#[tauri::command]
pub fn destroy_room(room_id: String) -> String {
    tracing::info!(module=%"联机", "销毁联机房间 | 房间ID: {}", room_id);
    let _ = ACTION_SENDER.lock().ok().and_then(|mut s| s.take());
    let _ = ROOM_STATE.lock().map(|mut s| *s = None);
    format!("房间已销毁")
}

#[tauri::command]
pub fn get_room_status() -> Option<RoomState> {
    ROOM_STATE.lock().ok().and_then(|s| s.clone())
}

#[tauri::command]
pub fn get_member_list() -> Vec<MpEvent> {
    EVENT_QUEUE.lock().map(|q| q.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn start_game_tunnel(role: String, room_id: String, port: u16) -> Result<String, String> {
    tracing::info!(module=%"联机", "启动中继, role={} room={} port={}", role, room_id, port);
    tokio::spawn(async move {
        let result = if role == "host" {
            crate::mp_relay::host_relay(&room_id, port).await
        } else {
            crate::mp_relay::guest_relay(&room_id, port).await
        };
        if let Err(e) = result {
            tracing::error!(module=%"联机中继", "中继断开: {}", e);
        }
    });
    Ok(format!("中继已启动"))
}

#[tauri::command]
pub fn stop_game_tunnel() -> String {
    tracing::info!(module=%"联机", ">> stop_tunnel");
    "隧道已停止".into()
}
