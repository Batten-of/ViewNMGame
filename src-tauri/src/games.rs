use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use sha1::Digest;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;
use futures::TryStreamExt;

const VERSION_MANIFEST_URL: &str = "https://launchermeta.mojang.com/mc/game/version_manifest.json";
const MAX_CONCURRENT_DOWNLOADS: usize = 6;

use std::sync::LazyLock;
static CANCELLATIONS: LazyLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn is_cancelled(id: &str) -> bool {
    CANCELLATIONS.lock().ok()
        .and_then(|map| map.get(id).map(|a| a.load(Ordering::SeqCst)))
        .unwrap_or(false)
}

fn mark_cancelled(id: &str) {
    if let Ok(map) = CANCELLATIONS.lock() {
        if let Some(flag) = map.get(id) {
            flag.store(true, Ordering::SeqCst);
        }
    }
}

fn register_download(id: &str) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut map) = CANCELLATIONS.lock() {
        map.insert(id.to_string(), flag.clone());
    }
    flag
}

fn unregister_download(id: &str) {
    if let Ok(mut map) = CANCELLATIONS.lock() {
        map.remove(id);
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct DownloadProgress {
    pub version_id: String,
    pub file_name: String,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
    pub speed: f64,
    pub status: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct InstalledVersion {
    pub id: String,
    pub path: String,
    pub size: u64,
    pub mod_count: usize,
    pub shader_count: usize,
}

#[derive(serde::Deserialize)]
struct LibraryDownload {
    downloads: Option<LibraryDownloads>,
    rules: Option<Vec<Rule>>,
}

#[derive(serde::Deserialize)]
struct LibraryDownloads {
    artifact: Option<Artifact>,
    classifiers: Option<HashMap<String, Artifact>>,
}

#[derive(serde::Deserialize)]
struct Artifact {
    url: String,
    path: String,
    sha1: Option<String>,
    size: Option<i64>,
}

#[derive(serde::Deserialize)]
struct Rule {
    action: String,
    os: Option<OsRule>,
}

#[derive(serde::Deserialize)]
struct OsRule {
    name: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AssetIndex {
    id: String,
    url: String,
    sha1: String,
    size: i64,
    total_size: i64,
}

#[derive(serde::Deserialize)]
struct AssetIndexContent {
    objects: HashMap<String, AssetObject>,
}

#[derive(serde::Deserialize)]
struct AssetObject {
    hash: String,
    size: i64,
}

#[tauri::command]
pub async fn fetch_version_manifest() -> Result<serde_json::Value, String> {
    let client = reqwest::Client::builder()
        .user_agent("ViewNMGame/1.0")
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {}", e))?;

    let urls = [
        "https://bmclapi2.bangbang93.com/mc/game/version_manifest.json".to_string(),
        VERSION_MANIFEST_URL.to_string(),
    ];
    let mut last_err = String::new();
    for url in &urls {
        match client.get(url).send().await {
            Ok(resp) => {
                match resp.json::<serde_json::Value>().await {
                    Ok(v) => return Ok(v),
                    Err(e) => { last_err = format!("解析失败: {}", e); }
                }
            }
            Err(e) => { last_err = format!("请求失败: {}", e); }
        }
    }
    Err(last_err)
}

#[tauri::command]
pub async fn download_version(
    app: AppHandle,
    version_id: String,
    install_dir: String,
) -> Result<String, String> {
    let _cancel_guard = register_download(&version_id);
    let client = reqwest::Client::builder()
        .user_agent("ViewNMGame/1.0")
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {}", e))?;

    let install_path = PathBuf::from(&install_dir);
    let version_path = install_path.join("MC_versions").join(&version_id);
    eprintln!("[ViewNM] === 开始下载版本 {} ===", version_id);
    eprintln!("[ViewNM] 安装目录: {:?}", version_path);
    let download_start = std::time::Instant::now();
    crate::logs::log_with_app(&app, "INFO", "Games", &format!("开始下载版本 {}，安装目录: {}", version_id, version_path.display())).await;
    tokio::fs::create_dir_all(&version_path)
        .await
        .map_err(|e| format!("创建版本目录失败: {}", e))?;

    // 创建版本隔离子目录
    for sub in &["mods", "shaderpacks", "resourcepacks", "saves"] {
        let _ = tokio::fs::create_dir_all(&version_path.join(sub)).await;
    }

    // 1. 获取版本元数据
    eprintln!("[ViewNM] [1/5] 获取版本元数据...");
    send_progress(&app, &version_id, "", 0, 0, "[1/5] 获取版本元数据...").await;
    let manifest = match fetch_version_manifest_inner(&client).await {
        Ok(m) => m,
        Err(e) => {
            crate::logs::log_with_app(&app, "ERROR", "Games", &format!("获取版本清单失败: {}", e)).await;
            return Err(e);
        }
    };
    let version_url = match get_version_url(&manifest, &version_id) {
        Ok(u) => u,
        Err(e) => {
            crate::logs::log_with_app(&app, "ERROR", "Games", &format!("查找版本 URL 失败: {}", e)).await;
            return Err(e);
        }
    };
    eprintln!("[ViewNM] 版本 JSON URL: {}", version_url);
    // 国内兜底：launchermeta.mojang.com → BMCLAPI 镜像
    let version_urls = vec![
        version_url.clone(),
        version_url.replace("https://launchermeta.mojang.com", "https://bmclapi2.bangbang93.com"),
    ];
    let mut meta: Option<serde_json::Value> = None;
    let mut meta_err = String::new();
    for url in &version_urls {
        if url == &version_urls[1] { eprintln!("[ViewNM] 版本 JSON 切换镜像: {}", url); }
        match client.get(url).send().await {
            Ok(r) => match r.json::<serde_json::Value>().await {
                Ok(v) => { meta = Some(v); break; }
                Err(e) => { meta_err = format!("解析版本元数据失败: {}", e); }
            },
            Err(e) => { meta_err = format!("获取版本元数据失败: {}", e); }
        }
    }
    let meta: serde_json::Value = match meta {
        Some(v) => v,
        None => {
            crate::logs::log_with_app(&app, "ERROR", "Games", &meta_err).await;
            return Err(meta_err);
        }
    };

    // 2. 保存版本 JSON 元数据
    eprintln!("[ViewNM] [2/5] 保存版本 JSON...");
    let meta_json = serde_json::to_string_pretty(&meta)
        .map_err(|e| format!("序列化元数据失败: {}", e))?;
    let meta_path = version_path.join(format!("{}.json", version_id));
    tokio::fs::write(&meta_path, &meta_json)
        .await
        .map_err(|e| format!("保存版本元数据失败: {}", e))?;
    eprintln!("[ViewNM] 版本 JSON 已保存: {:?}", meta_path);

    // 3. 下载 client.jar
    eprintln!("[ViewNM] [3/5] 下载 client.jar...");
    send_progress(&app, &version_id, "", 0, 0, "[3/5] 下载 client.jar...").await;
    if let Some(downloads) = meta.get("downloads") {
        if let Some(client_info) = downloads.get("client") {
            if let Some(url) = client_info.get("url").and_then(|v| v.as_str()) {
                let size = client_info.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
                eprintln!("[ViewNM] client.jar 大小: {:.1} MB", size as f64 / 1048576.0);
                let jar_path = version_path.join(format!("{}.jar", version_id));
                let jar_name = format!("{}.jar", version_id);
                if let Err(e) = download_file_with_progress(
                    &app, &client, url, &jar_path, &version_id, &jar_name,
                ).await {
                    eprintln!("[ViewNM] client.jar 下载失败: {}", e);
                    crate::logs::log_with_app(&app, "ERROR", "Games", &format!("client.jar 下载失败: {}", e)).await;
                    return Err(e);
                }
                eprintln!("[ViewNM] client.jar 下载完成");
            }
        }
    }

    // 4. 下载 libraries
    eprintln!("[ViewNM] [4/5] 下载 libraries...");
    send_progress(&app, &version_id, "", 0, 0, "[4/5] 下载 libraries...").await;
    let libs: Vec<LibraryDownload> = serde_json::from_value(
        meta.get("libraries").cloned().unwrap_or(serde_json::Value::Array(vec![]))
    ).unwrap_or_default();
    eprintln!("[ViewNM] 共 {} 个 library 条目", libs.len());

    let libraries_root = version_path.join("libraries");
    let mut handles = Vec::new();
    let mut lib_ok: u64 = 0;
    let mut lib_fail: u64 = 0;

    let current_os = std::env::consts::OS;
    let native_suffix = match current_os {
        "windows" => "natives-windows",
        "macos" => "natives-macos",
        _ => "natives-linux",
    };

    for lib in &libs {
        if is_cancelled(&version_id) {
            return Err("下载已取消".to_string());
        }
        if !should_include_library(lib) { continue; }

        let downloads = match &lib.downloads {
            Some(d) => d,
            None => continue,
        };

        // 下载主 artifact
        if let Some(artifact) = &downloads.artifact {
            let dest = libraries_root.join(&artifact.path);
            if let Some(parent) = dest.parent() {
                let _ = tokio::fs::create_dir_all(parent).await;
            }

            if !dest.exists() {
                let ac = app.clone();
                let cc = client.clone();
                let vid = version_id.clone();
                let url = artifact.url.clone();
                let fname = format!("lib/{}", artifact.path.split('/').last().unwrap_or("lib"));
                let d = dest.clone();

                handles.push(tokio::spawn(async move {
                    match download_file_with_progress(&ac, &cc, &url, &d, &vid, &fname).await {
                        Ok(_) => Ok(()),
                        Err(e) => { eprintln!("[ViewNM] library 下载失败: {} ({})", fname, e); Err(e) }
                    }
                }));
                lib_ok += 1;
            }

            while handles.len() >= MAX_CONCURRENT_DOWNLOADS {
                if let Some(h) = handles.pop() {
                    if let Ok(Err(_)) = h.await { lib_fail += 1; }
                }
            }
        }

        // 下载当前系统的 native classifiers
        if let Some(classifiers) = &downloads.classifiers {
            if let Some(native_art) = classifiers.get(native_suffix) {
                let dest = libraries_root.join(&native_art.path);
                if let Some(parent) = dest.parent() {
                    let _ = tokio::fs::create_dir_all(parent).await;
                }

                if !dest.exists() {
                    let ac = app.clone();
                    let cc = client.clone();
                    let vid = version_id.clone();
                    let url = native_art.url.clone();
                    let fname = format!("native/{}", native_art.path.split('/').last().unwrap_or("natives"));
                    let d = dest.clone();

                    handles.push(tokio::spawn(async move {
                        match download_file_with_progress(&ac, &cc, &url, &d, &vid, &fname).await {
                            Ok(_) => Ok(()),
                            Err(e) => { eprintln!("[ViewNM] native 下载失败: {} ({})", fname, e); Err(e) }
                        }
                    }));
                    lib_ok += 1;

                    while handles.len() >= MAX_CONCURRENT_DOWNLOADS {
                        if let Some(h) = handles.pop() {
                            if let Ok(Err(_)) = h.await { lib_fail += 1; }
                        }
                    }
                }
            }
        }
    }
    // 等待剩余任务完成
    while let Some(h) = handles.pop() {
        if let Ok(Err(_)) = h.await { lib_fail += 1; }
    }
    eprintln!("[ViewNM] libraries 处理完成: 成功 {} / 失败 {}", lib_ok.saturating_sub(lib_fail), lib_fail);
    crate::logs::log_with_app(&app, "INFO", "Games", &format!("libraries 下载完成: 成功 {} / 失败 {}", lib_ok.saturating_sub(lib_fail), lib_fail)).await;

    // 5. 下载 asset index（必选，体积很小）
    eprintln!("[ViewNM] [5/5] 下载资源索引...");
    send_progress(&app, &version_id, "", 0, 0, "[5/5] 下载资源索引...").await;

    if let Some(asset_index_val) = meta.get("assetIndex") {
        if let Ok(asset_index) = serde_json::from_value::<AssetIndex>(asset_index_val.clone()) {
            let assets_root = version_path.join("assets");
            let indexes_dir = assets_root.join("indexes");
            let objects_dir = assets_root.join("objects");
            // 全局资源缓存目录
            let cache_dir = install_path.join(".cache").join("objects");
            let _ = tokio::fs::create_dir_all(&indexes_dir).await;
            let _ = tokio::fs::create_dir_all(&objects_dir).await;
            let _ = tokio::fs::create_dir_all(&cache_dir).await;

            let index_path = indexes_dir.join(format!("{}.json", asset_index.id));
            let idx_exists = tokio::fs::metadata(&index_path).await.map(|m| m.len()).unwrap_or(0) > 100;
            if !idx_exists {
                eprintln!("[ViewNM] 下载 asset index JSON...");
                eprintln!("[ViewNM] assetIndex URL: {}", asset_index.url);
                if let Err(e) = download_file_with_progress(
                    &app, &client, &asset_index.url, &index_path,
                    &version_id, "asset-index.json",
                ).await {
                    eprintln!("[ViewNM] asset index 下载失败: {}", e);
                    crate::logs::log_with_app(&app, "ERROR", "Games", &format!("资源索引下载失败: {}", e)).await;
                    return Err(format!("资源索引下载失败: {}", e));
                }
                eprintln!("[ViewNM] asset index JSON 下载完成");
            }

            // 同步下载所有资源文件（并发 8 个，失败自动切换镜像）
            eprintln!("[ViewNM] 开始下载资源文件...");
            match tokio::fs::read_to_string(&index_path).await {
                Ok(content) => {
                    match serde_json::from_str::<AssetIndexContent>(&content) {
                        Ok(index_content) => {
                            let total = index_content.objects.len();
                            eprintln!("[ViewNM] asset index 包含 {} 个资源文件", total);
                            send_progress(&app, &version_id, "资源文件", total as u64, 0, &format!("资源文件 0/{}", total)).await;

                            let mut handles = Vec::new();
                            let mut ok_count = 0u64;
                            let mut skip_count = 0u64;
                            let mut cache_hits = 0u64;
                            let mut xml_fail = 0u64;
                            let batch_size = 256usize;
                            let total_u64 = total as u64;

                            for (_path, obj) in &index_content.objects {
                                if is_cancelled(&version_id) {
                                    return Err("下载已取消".to_string());
                                }

                                let obj_hash = obj.hash.clone();
                                let obj_size = obj.size;
                                let asset_path = objects_dir.join(&obj_hash[..2]).join(&obj_hash);
                                let cache_path = cache_dir.join(&obj_hash[..2]).join(&obj_hash);

                                // 已有文件但可能是 XML 错误页，重下
                                if asset_path.exists() {
                                    if let Ok(meta) = tokio::fs::metadata(&asset_path).await {
                                        if meta.len() > 50 {
                                            if let Ok(content) = tokio::fs::read(&asset_path).await {
                                                if is_valid_asset(&content).await { skip_count += 1; continue; }
                                            }
                                        }
                                        let _ = tokio::fs::remove_file(&asset_path).await;
                                        xml_fail += 1;
                                    } else {
                                        skip_count += 1; continue;
                                    }
                                }

                                // 检查全局缓存是否已有此资源
                                if cache_path.exists() {
                                    if let Ok(meta) = tokio::fs::metadata(&cache_path).await {
                                        if meta.len() > 50 {
                                            if let Ok(content) = tokio::fs::read(&cache_path).await {
                                                if is_valid_asset(&content).await {
                                                    // 从缓存创建硬链接到版本目录
                                                    if let Some(parent) = asset_path.parent() {
                                                        let _ = tokio::fs::create_dir_all(parent).await;
                                                    }
                                                    if tokio::fs::hard_link(&cache_path, &asset_path).await.is_ok() {
                                                        cache_hits += 1;
                                                        let total_done = skip_count + ok_count + cache_hits + xml_fail;
                                                        if total_done % 50 == 0 || total_done >= total_u64 {
                                                            send_progress(&app, &version_id, "资源文件", total_u64, total_done, &format!("资源文件 (缓存命中) {}/{}", total_done, total)).await;
                                                        }
                                                        continue;
                                                    }
                                                    // 硬链接失败则拷贝
                                                    if tokio::fs::copy(&cache_path, &asset_path).await.is_ok() {
                                                        cache_hits += 1;
                                                        let total_done = skip_count + ok_count + cache_hits + xml_fail;
                                                        if total_done % 50 == 0 || total_done >= total_u64 {
                                                            send_progress(&app, &version_id, "资源文件", total_u64, total_done, &format!("资源文件 (缓存命中) {}/{}", total_done, total)).await;
                                                        }
                                                        continue;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                if let Some(parent) = asset_path.parent() {
                                    let _ = tokio::fs::create_dir_all(parent).await;
                                }

                                let c = client.clone();
                                let p = asset_path.clone();
                                let cp = cache_path.clone();
                                let prefix = &obj_hash[..2];
                                let u2 = format!("https://bmclapi2.bangbang93.com/assets/{}/{}", prefix, obj_hash);
                                let u1 = format!("https://resources.download.minecraft.net/{}/{}", prefix, obj_hash);
                                let exp_size = obj_size;
                                let exp_hash = obj_hash.clone();

                                handles.push(tokio::spawn(async move {
                                    // 双源竞速：BMCLAPI 与 Mojang CDN 同时下载，取先成功者
                                    let tmp_bmcl = p.with_extension(".bmcl");
                                    let tmp_mojang = p.with_extension(".mojang");

                                    let (tx, mut rx) = tokio::sync::mpsc::channel::<PathBuf>(2);

                                    let tx1 = tx.clone();
                                    let c1 = c.clone();
                                    let t1 = tmp_bmcl.clone();
                                    let h1 = exp_hash.clone();
                                    tokio::spawn(async move {
                                        if download_asset_single(&c1, &u2, &t1, exp_size, &h1).await {
                                            let _ = tx1.send(t1).await;
                                        }
                                    });

                                    let tx2 = tx;
                                    let c2 = c.clone();
                                    let t2 = tmp_mojang.clone();
                                    let h2 = exp_hash.clone();
                                    tokio::spawn(async move {
                                        if download_asset_single(&c2, &u1, &t2, exp_size, &h2).await {
                                            let _ = tx2.send(t2).await;
                                        }
                                    });

                                    let winner = rx.recv().await;
                                    let ok = winner.is_some();
                                    if let Some(w) = winner {
                                        let _ = tokio::fs::rename(&w, &p).await;
                                        // 同时写入全局缓存（硬链接或拷贝）
                                        if let Some(cp_parent) = cp.parent() {
                                            let _ = tokio::fs::create_dir_all(cp_parent).await;
                                        }
                                        if tokio::fs::hard_link(&p, &cp).await.is_err() {
                                            let _ = tokio::fs::copy(&p, &cp).await;
                                        }
                                    }
                                    let _ = tokio::fs::remove_file(&tmp_bmcl).await;
                                    let _ = tokio::fs::remove_file(&tmp_mojang).await;
                                    ok
                                }));

                                // 逐个 drain，每完成一个立即更新进度
                                if handles.len() >= batch_size {
                                    if let Some(h) = handles.pop() {
                                        if h.await.unwrap_or(false) { ok_count += 1; }
                                    }
                                    let total_done = skip_count + ok_count + cache_hits + xml_fail;
                                    send_progress(&app, &version_id, "资源文件", total_u64, total_done, &format!("资源文件 {}/{}", total_done, total)).await;
                                }
                            }

                            while let Some(h) = handles.pop() {
                                if h.await.unwrap_or(false) { ok_count += 1; }
                            }

                            eprintln!("[ViewNM] 资源文件下载完成: 成功 {} 个, 跳过 {} 个, 缓存命中 {} 个, XML 错误 {} 个, 共 {} 个",
                                ok_count, skip_count, cache_hits, xml_fail, total);
                            crate::logs::log_with_app(&app, "INFO", "Games", &format!("资源文件下载完成: 成功 {} / 跳过 {} / 缓存命中 {} / 错误 {} / 总计 {}", ok_count, skip_count, cache_hits, xml_fail, total)).await;
                            send_progress(&app, &version_id, "资源文件", total_u64, total_u64, &format!("资源文件完成: {}/{}", total, total)).await;
                        }
                        Err(e) => eprintln!("[ViewNM] asset index JSON 解析失败: {}", e),
                    }
                }
                Err(e) => eprintln!("[ViewNM] 读取 asset index 文件失败: {} (path={:?})", e, index_path),
            }
        }
    }

    let elapsed = download_start.elapsed().as_secs_f64();
    eprintln!("[ViewNM] === 版本 {} 下载流程完成，耗时 {:.1}s ===", version_id, elapsed);
    crate::logs::log_with_app(&app, "INFO", "Games", &format!("版本 {} 下载完成，耗时 {:.1}s", version_id, elapsed)).await;
    send_progress(&app, &version_id, "", 0, 0, "完成").await;
    app.emit("download-progress", DownloadProgress {
        version_id: version_id.clone(),
        file_name: String::new(),
        total_bytes: 0,
        downloaded_bytes: 0,
        speed: 0.0,
        status: "completed".to_string(),
    }).map_err(|e| format!("发送完成事件失败: {}", e))?;

    Ok(format!("版本 {} 下载完成", version_id))
}

/// 修复游戏完整性：重新下载缺失的资源文件
#[tauri::command]
pub async fn repair_version(
    app: AppHandle,
    version_id: String,
    install_dir: String,
) -> Result<String, String> {
    let _cancel_guard = register_download(&version_id);
    let client = reqwest::Client::builder()
        .user_agent("ViewNMGame/1.0")
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    let version_path = PathBuf::from(&install_dir).join("MC_versions").join(&version_id);
    if !version_path.exists() {
        return Err("版本目录不存在，请先下载".to_string());
    }

    let mut repaired = 0u64;
    let mut xml_removed = 0u64;

    eprintln!("[ViewNM] === 开始修复版本 {} ===", version_id);
    crate::logs::log_with_app(&app, "INFO", "Games", &format!("开始修复版本 {}", version_id)).await;

    let json_path = version_path.join(format!("{}.json", version_id));
    if !json_path.exists() {
        return Err("版本 JSON 缺失，无法修复".to_string());
    }

    let content = tokio::fs::read_to_string(&json_path).await
        .map_err(|e| format!("读取版本 JSON 失败: {}", e))?;
    let meta: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| format!("解析版本 JSON 失败: {}", e))?;

    // 验证文件是否为有效内容（非 XML 错误页）
    async fn is_valid_content(path: &PathBuf) -> bool {
        if let Ok(content) = tokio::fs::read(path).await {
            if content.len() < 20 { return false; }
            let head = if content.len() > 100 { &content[..100] } else { &content };
            let text = String::from_utf8_lossy(head);
            !text.contains("<?xml") && !text.contains("<Error>") && !text.contains("BlobNotFound")
        } else { false }
    }

    // 修复 client.jar（检查存在性 + 有效性）
    if let Some(downloads) = meta.get("downloads") {
        if let Some(client_info) = downloads.get("client") {
            let jar_path = version_path.join(format!("{}.jar", version_id));
            if !jar_path.exists() || !is_valid_content(&jar_path).await {
                if let Some(url) = client_info.get("url").and_then(|v| v.as_str()) {
                    eprintln!("[ViewNM] 重新下载 client.jar...");
                    download_file_with_progress(&app, &client, url, &jar_path, &version_id, "client.jar").await?;
                }
            }
        }
    }

    // 修复 asset index + objects（检查存在性 + XML 污染）
    if let Some(asset_index_val) = meta.get("assetIndex") {
        if let Ok(asset_index) = serde_json::from_value::<AssetIndex>(asset_index_val.clone()) {
            let assets_root = version_path.join("assets");
            let indexes_dir = assets_root.join("indexes");
            let objects_dir = assets_root.join("objects");
            let install_path = PathBuf::from(&install_dir);
            let cache_dir = install_path.join(".cache").join("objects");
            let _ = tokio::fs::create_dir_all(&indexes_dir).await;
            let _ = tokio::fs::create_dir_all(&objects_dir).await;
            let _ = tokio::fs::create_dir_all(&cache_dir).await;

            let index_path = indexes_dir.join(format!("{}.json", asset_index.id));
            if !index_path.exists() || tokio::fs::metadata(&index_path).await.map(|m| m.len()).unwrap_or(0) < 100 {
                eprintln!("[ViewNM] 重新下载 asset index...");
                download_file_with_progress(&app, &client, &asset_index.url, &index_path, &version_id, "asset-index.json").await?;
            }

            if let Ok(text) = tokio::fs::read_to_string(&index_path).await {
                if let Ok(idx) = serde_json::from_str::<AssetIndexContent>(&text) {
                    let total = idx.objects.len();
                    let total_u64 = total as u64;
                    repaired = 0;
                    xml_removed = 0;
                    send_progress(&app, &version_id, "修复资源", total_u64, 0, &format!("修复资源 0/{}", total)).await;

                    for (_, obj) in &idx.objects {
                        if is_cancelled(&version_id) { break; }
                        let asset_path = objects_dir.join(&obj.hash[..2]).join(&obj.hash);
                        let cache_path = cache_dir.join(&obj.hash[..2]).join(&obj.hash);

                        // 检查已有文件是否 XML 污染
                        if asset_path.exists() {
                            if !is_valid_content(&asset_path).await {
                                let _ = tokio::fs::remove_file(&asset_path).await;
                                xml_removed += 1;
                            } else { continue; }
                        }

                        // 从缓存恢复
                        if cache_path.exists() {
                            if is_valid_content(&cache_path).await {
                                if let Some(parent) = asset_path.parent() { let _ = tokio::fs::create_dir_all(parent).await; }
                                if tokio::fs::hard_link(&cache_path, &asset_path).await.is_ok() || tokio::fs::copy(&cache_path, &asset_path).await.is_ok() {
                                    repaired += 1;
                                    if repaired % 50 == 0 || repaired + xml_removed >= total_u64 {
                                        send_progress(&app, &version_id, "修复资源", total_u64, repaired + xml_removed, &format!("修复资源 (缓存) {}/{}", repaired + xml_removed, total)).await;
                                    }
                                    continue;
                                }
                            }
                        }

                        if let Some(parent) = asset_path.parent() { let _ = tokio::fs::create_dir_all(parent).await; }
                        let prefix = &obj.hash[..2];
                        let u2 = format!("https://bmclapi2.bangbang93.com/assets/{}/{}", prefix, obj.hash);
                        let u1 = format!("https://resources.download.minecraft.net/{}/{}", prefix, obj.hash);
                        // 双源竞速修复
                        let tmp_bmcl = asset_path.with_extension(".bmcl");
                        let tmp_mojang = asset_path.with_extension(".mojang");
                        let (tx, mut rx) = tokio::sync::mpsc::channel::<PathBuf>(2);
                        let tx1 = tx.clone();
                        let c1 = client.clone();
                        let t1 = tmp_bmcl.clone();
                        let hash1 = obj.hash.clone();
                        let size1 = obj.size;
                        tokio::spawn(async move {
                            if download_asset_single(&c1, &u2, &t1, size1, &hash1).await {
                                let _ = tx1.send(t1).await;
                            }
                        });
                        let tx2 = tx;
                        let c2 = client.clone();
                        let t2 = tmp_mojang.clone();
                        let hash2 = obj.hash.clone();
                        let size2 = obj.size;
                        tokio::spawn(async move {
                            if download_asset_single(&c2, &u1, &t2, size2, &hash2).await {
                                let _ = tx2.send(t2).await;
                            }
                        });
                        let winner = rx.recv().await;
                        if let Some(w) = winner {
                            let _ = tokio::fs::rename(&w, &asset_path).await;
                            // 写入缓存
                            if let Some(cp_parent) = cache_path.parent() { let _ = tokio::fs::create_dir_all(cp_parent).await; }
                            if tokio::fs::hard_link(&asset_path, &cache_path).await.is_err() {
                                let _ = tokio::fs::copy(&asset_path, &cache_path).await;
                            }
                            repaired += 1;
                        }
                        let _ = tokio::fs::remove_file(&tmp_bmcl).await;
                        let _ = tokio::fs::remove_file(&tmp_mojang).await;
                        if (repaired + xml_removed) % 50 == 0 || repaired + xml_removed >= total_u64 {
                            send_progress(&app, &version_id, "修复资源", total_u64, repaired + xml_removed, &format!("修复资源 {}/{}", repaired + xml_removed, total)).await;
                        }
                    }
                    eprintln!("[ViewNM] 修复完成: 重下 {} 个, 移除 XML 污染 {} 个", repaired, xml_removed);
                }
            }
        }
    }

    crate::logs::log_with_app(&app, "INFO", "Games", &format!("版本 {} 修复完成: 重下 {} 个, 移除污染 {} 个", version_id, repaired, xml_removed)).await;
    Ok(format!("版本 {} 修复完成", version_id))
}

#[tauri::command]
pub async fn cancel_download(version_id: String) -> Result<(), String> {
    mark_cancelled(&version_id);
    Ok(())
}

#[tauri::command]
pub async fn delete_version(version_id: String, install_dir: String) -> Result<String, String> {
    let version_path = PathBuf::from(&install_dir).join("MC_versions").join(&version_id);
    if version_path.exists() {
        tokio::fs::remove_dir_all(&version_path)
            .await
            .map_err(|e| format!("删除版本失败: {}", e))?;
        Ok(format!("版本 {} 已删除", version_id))
    } else {
        Err(format!("版本 {} 不存在", version_id))
    }
}

#[tauri::command]
pub async fn get_installed_versions(install_dir: String) -> Result<Vec<InstalledVersion>, String> {
    let mc_versions_dir = PathBuf::from(&install_dir).join("MC_versions");
    if !mc_versions_dir.exists() {
        return Ok(Vec::new());
    }

    let mut versions = Vec::new();
    let mut read_dir = tokio::fs::read_dir(&mc_versions_dir)
        .await
        .map_err(|e| format!("读取版本目录失败: {}", e))?;

    while let Some(entry) = read_dir.next_entry().await.map_err(|e| format!("读取目录项失败: {}", e))? {
        if entry.file_type().await.map(|t| t.is_dir()).unwrap_or(false) {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            let size = dir_size(&path).await;
            let mods_path = path.join("mods");
            let shaderpacks_path = path.join("shaderpacks");
            let mod_count = if mods_path.exists() { count_files(&mods_path).await } else { 0 };
            let shader_count = if shaderpacks_path.exists() { count_files(&shaderpacks_path).await } else { 0 };

            versions.push(InstalledVersion {
                id: name,
                path: path.to_string_lossy().to_string(),
                size,
                mod_count,
                shader_count,
            });
        }
    }

    Ok(versions)
}

// ===== 辅助函数 =====

/// 从单个 URL 流式下载资源文件并校验 SHA1，成功返回 true
async fn download_asset_single(
    client: &reqwest::Client,
    url: &str,
    path: &PathBuf,
    exp_size: i64,
    exp_hash: &str,
) -> bool {
    let r = match client.get(url).send().await {
        Ok(r) => r,
        Err(_) => return false,
    };
    if !r.status().is_success() {
        return false;
    }
    let mut file = match tokio::fs::File::create(path).await {
        Ok(f) => f,
        Err(_) => return false,
    };
    let mut stream = r.bytes_stream();
    let mut hasher = sha1::Sha1::new();
    let mut downloaded: i64 = 0;
    let mut first = true;

    loop {
        let chunk = match stream.try_next().await {
            Ok(Some(c)) => c,
            Ok(None) => break,
            Err(_) => {
                let _ = tokio::fs::remove_file(path).await;
                return false;
            }
        };
        if first {
            first = false;
            let head = if chunk.len() > 100 { &chunk[..100] } else { &chunk[..] };
            let text = String::from_utf8_lossy(head);
            if text.contains("<?xml") || text.contains("<Error>") || text.contains("BlobNotFound") {
                let _ = tokio::fs::remove_file(path).await;
                return false;
            }
        }
        hasher.update(&chunk);
        if file.write_all(&chunk).await.is_err() {
            let _ = tokio::fs::remove_file(path).await;
            return false;
        }
        downloaded += chunk.len() as i64;
    }

    if downloaded == 0 {
        let _ = tokio::fs::remove_file(path).await;
        return false;
    }
    if exp_size > 0 && downloaded != exp_size {
        let _ = tokio::fs::remove_file(path).await;
        return false;
    }
    if format!("{:x}", hasher.finalize()) != exp_hash {
        let _ = tokio::fs::remove_file(path).await;
        return false;
    }
    true
}

async fn is_valid_asset(bytes: &[u8]) -> bool {
    let head = if bytes.len() > 100 { &bytes[..100] } else { bytes };
    let text = String::from_utf8_lossy(head);
    !text.contains("<?xml") && !text.contains("<Error>") && !text.contains("BlobNotFound")
}

async fn send_progress(app: &AppHandle, version_id: &str, file_name: &str, total: u64, downloaded: u64, status: &str) {
    app.emit("download-progress", DownloadProgress {
        version_id: version_id.to_string(),
        file_name: file_name.to_string(),
        total_bytes: total,
        downloaded_bytes: downloaded,
        speed: 0.0,
        status: status.to_string(),
    }).ok();
}

fn should_include_library(lib: &LibraryDownload) -> bool {
    if let Some(rules) = &lib.rules {
        let mut allowed = false;
        for rule in rules {
            let os_match = match &rule.os {
                Some(os) => {
                    let current_os = std::env::consts::OS;
                    let target = os.name.as_deref().unwrap_or("");
                    (target == "windows" && current_os == "windows")
                        || (target == "osx" && current_os == "macos")
                        || (target == "linux" && current_os == "linux")
                        || target.is_empty()
                }
                None => true,
            };
            if os_match {
                allowed = rule.action == "allow";
            }
        }
        if !allowed {
            return false;
        }
    }
    true
}

async fn fetch_version_manifest_inner(client: &reqwest::Client) -> Result<serde_json::Value, String> {
    let urls = [
        "https://bmclapi2.bangbang93.com/mc/game/version_manifest.json".to_string(),
        VERSION_MANIFEST_URL.to_string(),
    ];
    let mut last_err = String::new();
    for url in &urls {
        match client.get(url).send().await {
            Ok(resp) => {
                match resp.json::<serde_json::Value>().await {
                    Ok(v) => return Ok(v),
                    Err(e) => { last_err = format!("解析版本清单失败: {}", e); }
                }
            }
            Err(e) => { last_err = format!("获取版本清单失败: {}", e); }
        }
    }
    Err(last_err)
}

fn get_version_url(manifest: &serde_json::Value, version_id: &str) -> Result<String, String> {
    if let Some(versions) = manifest.get("versions").and_then(|v| v.as_array()) {
        for v in versions {
            if let (Some(id), Some(url)) = (
                v.get("id").and_then(|x| x.as_str()),
                v.get("url").and_then(|x| x.as_str()),
            ) {
                if id == version_id {
                    return Ok(url.to_string());
                }
            }
        }
    }
    Err(format!("未找到版本: {}", version_id))
}

async fn download_file_with_progress(
    app: &AppHandle,
    client: &reqwest::Client,
    url: &str,
    dest: &PathBuf,
    version_id: &str,
    file_name: &str,
) -> Result<(), String> {
    let mirror_url = url
        .replace("https://launchermeta.mojang.com", "https://bmclapi2.bangbang93.com")
        .replace("https://piston-meta.mojang.com", "https://bmclapi2.bangbang93.com")
        .replace("https://resources.download.minecraft.net", "https://bmclapi2.bangbang93.com/assets")
        .replace("https://libraries.minecraft.net", "https://bmclapi2.bangbang93.com/libraries");

    let urls = vec![url.to_string(), mirror_url];
    let mut last_error = String::new();

    for (attempt_idx, current_url) in urls.iter().enumerate() {
        if is_cancelled(&version_id) {
            return Err("下载已取消".to_string());
        }

        if attempt_idx > 0 {
            send_progress(app, version_id, &format!("{} (切换镜像)", file_name), 0, 0, "mirror_switch").await;
        }

        let response = match client.get(current_url).send().await {
            Ok(r) => r,
            Err(e) => { last_error = format!("请求失败: {}", e); continue; }
        };

        if !response.status().is_success() {
            last_error = format!("HTTP {}", response.status());
            continue;
        }

        let total_size = response.content_length().unwrap_or(0);
        let mut downloaded: u64 = 0;
        let start_time = std::time::Instant::now();

        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent).await.ok();
        }

        let temp_path = dest.with_extension("tmp");
        let mut file = tokio::fs::File::create(&temp_path)
            .await
            .map_err(|e| format!("创建文件失败: {}", e))?;

        let mut stream = response.bytes_stream();
        use futures::StreamExt;
        let mut last_emit = std::time::Instant::now();

        while let Some(chunk) = stream.next().await {
            if is_cancelled(&version_id) {
                return Err("下载已取消".to_string());
            }

            let chunk = chunk.map_err(|e| format!("读取数据流失败: {}", e))?;
            file.write_all(&chunk).await.map_err(|e| format!("写入文件失败: {}", e))?;

            downloaded += chunk.len() as u64;
            let elapsed = start_time.elapsed().as_secs_f64();
            let speed = if elapsed > 0.0 { downloaded as f64 / elapsed } else { 0.0 };

            if last_emit.elapsed().as_millis() > 100 {
                app.emit("download-progress", DownloadProgress {
                    version_id: version_id.to_string(),
                    file_name: file_name.to_string(),
                    total_bytes: total_size,
                    downloaded_bytes: downloaded,
                    speed,
                    status: "downloading".to_string(),
                }).ok();
                last_emit = std::time::Instant::now();
            }
        }

        file.flush().await.ok();
        drop(file);
        tokio::fs::rename(&temp_path, dest).await.ok();
        return Ok(());
    }

    Err(format!("下载失败: {}", last_error))
}

async fn dir_size(path: &PathBuf) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![path.clone()];
    while let Some(current) = stack.pop() {
        if let Ok(mut rd) = tokio::fs::read_dir(&current).await {
            while let Ok(Some(entry)) = rd.next_entry().await {
                if let Ok(meta) = entry.metadata().await {
                    if meta.is_dir() {
                        stack.push(entry.path());
                    } else {
                        total += meta.len();
                    }
                }
            }
        }
    }
    total
}

async fn count_files(path: &PathBuf) -> usize {
    let mut count = 0;
    if let Ok(mut rd) = tokio::fs::read_dir(path).await {
        while let Ok(Some(entry)) = rd.next_entry().await {
            if entry.file_type().await.map(|t| t.is_file()).unwrap_or(false) {
                count += 1;
            }
        }
    }
    count
}
