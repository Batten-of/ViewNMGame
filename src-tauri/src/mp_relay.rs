// ViewNM P2P 中继 — WebSocket 隧道
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_tungstenite::connect_async;
use futures::{StreamExt, SinkExt};

const RELAY_BASE: &str = "wss://viewnm-signal.we007oneday.workers.dev/relay";

/// 主机端：连接 MC 本地端口，通过 WebSocket 中继到访客
pub async fn host_relay(room_id: &str, mc_port: u16) -> Result<(), String> {
    let url = format!("{}/{}?peer=host", RELAY_BASE, room_id);
    tracing::info!(module=%"联机中继", "主机连接中继: {}", url);
    let (ws, _) = connect_async(&url).await.map_err(|e| format!("WS失败: {}", e))?;
    let ws = Arc::new(tokio::sync::Mutex::new(ws));

    let mc_addr = format!("127.0.0.1:{}", mc_port);
    let mut mc = tokio::net::TcpStream::connect(&mc_addr).await
        .map_err(|e| format!("MC连接失败: {}", e))?;
    let (mut mc_r, mut mc_w) = mc.into_split();

    let ws_w = ws.clone();
    let mut buf = vec![0u8; 65536];
    let mc_to_ws = tokio::spawn(async move {
        loop {
            match mc_r.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    if ws_w.lock().await.send(tokio_tungstenite::tungstenite::Message::Binary(buf[..n].to_vec())).await.is_err() { break; }
                }
                Err(_) => break,
            }
        }
    });

    let ws_to_mc = tokio::spawn(async move {
        let mut ws_lock = ws.lock().await;
        while let Some(Ok(msg)) = ws_lock.next().await {
            if let tokio_tungstenite::tungstenite::Message::Binary(data) = msg {
                drop(ws_lock);
                if mc_w.write_all(&data).await.is_err() { break; }
                ws_lock = ws.lock().await;
            }
        }
    });

    let _ = tokio::join!(mc_to_ws, ws_to_mc);
    Ok(())
}

/// 访客端：连接 WebSocket 中继，映射到本地端口
pub async fn guest_relay(room_id: &str, local_port: u16) -> Result<(), String> {
    let url = format!("{}/{}?peer=guest", RELAY_BASE, room_id);
    tracing::info!(module=%"联机中继", "访客连接中继: {}", url);
    let (ws, _) = connect_async(&url).await.map_err(|e| format!("WS失败: {}", e))?;
    let ws = Arc::new(tokio::sync::Mutex::new(ws));

    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", local_port)).await
        .map_err(|e| format!("绑定失败: {}", e))?;
    tracing::info!(module=%"联机中继", "访客监听端口 {}", local_port);

    let (mut mc, _) = listener.accept().await.map_err(|e| format!("无连接: {}", e))?;
    tracing::info!(module=%"联机中继", "访客MC已连接");
    let (mut mc_r, mut mc_w) = mc.into_split();

    let ws_w = ws.clone();
    let mut buf = vec![0u8; 65536];
    let mc_to_ws = tokio::spawn(async move {
        loop {
            match mc_r.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    if ws_w.lock().await.send(tokio_tungstenite::tungstenite::Message::Binary(buf[..n].to_vec())).await.is_err() { break; }
                }
                Err(_) => break,
            }
        }
    });

    let ws_to_mc = tokio::spawn(async move {
        let mut ws_lock = ws.lock().await;
        while let Some(Ok(msg)) = ws_lock.next().await {
            if let tokio_tungstenite::tungstenite::Message::Binary(data) = msg {
                drop(ws_lock);
                if mc_w.write_all(&data).await.is_err() { break; }
                ws_lock = ws.lock().await;
            }
        }
    });

    let _ = tokio::join!(mc_to_ws, ws_to_mc);
    Ok(())
}
