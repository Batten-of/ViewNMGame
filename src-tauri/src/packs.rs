use std::path::PathBuf;
use tauri::{AppHandle, Emitter};

const USER_AGENT: &str = "ViewNMGame/1.0";

// CurseForge Core API key — 从环境变量或默认值读取
fn cf_api_key() -> String {
    std::env::var("CF_API_KEY").unwrap_or_else(|_| "$2a$10$ablIdwsJ73CUb0QIHSy8o.BZQcIyvCqePYt0c4Ez.7B.pgw2I54A6".into())
}

#[derive(serde::Serialize, Clone)]
pub struct PackProgress {
    pub message: String,
    pub progress: u32,
}

// ===== CurseForge manifest 结构 =====

#[derive(serde::Deserialize)]
#[allow(dead_code)]
struct CFManifest {
    minecraft: CFMinecraft,
    #[serde(default)]
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    files: Vec<CFFileEntry>,
    #[serde(default = "default_overrides")]
    overrides: String,
}

fn default_overrides() -> String { "overrides".to_string() }

#[derive(serde::Deserialize)]
#[allow(dead_code)]
struct CFMinecraft {
    version: String,
    #[serde(default)]
    mod_loaders: Vec<CFLoader>,
}

#[derive(serde::Deserialize)]
#[allow(dead_code)]
struct CFLoader {
    id: String,
    primary: bool,
}

#[derive(serde::Deserialize)]
#[allow(dead_code)]
struct CFFileEntry {
    #[serde(rename = "projectID")]
    project_id: i64,
    #[serde(rename = "fileID")]
    file_id: i64,
    #[serde(default)]
    required: bool,
}

// ===== Modrinth mrpack 结构 =====

#[derive(serde::Deserialize)]
struct MRPackIndex {
    #[allow(dead_code)]
    #[serde(rename = "formatVersion")]
    format_version: i32,
    #[serde(default)]
    name: String,
    dependencies: std::collections::HashMap<String, String>,
    #[serde(default)]
    files: Vec<MRPackFile>,
}

#[derive(serde::Deserialize)]
struct MRPackFile {
    path: String,
    #[serde(default)]
    downloads: Vec<String>,
    #[serde(rename = "fileSize")]
    #[allow(dead_code)]
    file_size: Option<i64>,
}

// ===== 入口：安装 ZIP 组合包 =====

#[tauri::command]
pub async fn install_pack_from_zip(
    app: AppHandle,
    zip_path: String,
    version_dir: String,
) -> Result<String, String> {
    let zip_path = PathBuf::from(&zip_path);
    if !zip_path.exists() {
        return Err("ZIP 文件不存在".to_string());
    }

    let file = std::fs::File::open(&zip_path)
        .map_err(|e| format!("打开 ZIP 文件失败: {}", e))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("读取 ZIP 文件失败: {}", e))?;

    // 检测组合包格式
    let has_cf_manifest = archive.by_name("manifest.json").is_ok();
    let has_mr_index = archive.by_name("modrinth.index.json").is_ok();

    if has_cf_manifest {
        install_curseforge_pack(&app, &mut archive, &version_dir).await
    } else if has_mr_index {
        install_modrinth_pack(&app, &mut archive, &version_dir).await
    } else {
        install_legacy_pack(&app, &mut archive, &version_dir).await
    }
}

// ===== CurseForge 格式安装 =====

async fn install_curseforge_pack(
    app: &AppHandle,
    archive: &mut zip::ZipArchive<std::fs::File>,
    install_dir: &str,
) -> Result<String, String> {
    let manifest: CFManifest = {
        let mut f = archive.by_name("manifest.json")
            .map_err(|_| "无法读取 manifest.json".to_string())?;
        serde_json::from_reader(&mut f)
            .map_err(|e| format!("manifest.json 解析失败: {}", e))?
    };

    let mc_version = &manifest.minecraft.version;
    let version_dir = PathBuf::from(install_dir).join("MC_versions").join(mc_version);

    if !version_dir.exists() {
        return Err(format!(
            "此组合包需要 Minecraft {}，请先在「版本下载」页面下载该版本",
            mc_version
        ));
    }

    let pack_name = if manifest.name.is_empty() { format!("CF 组合包 ({})", mc_version) } else { manifest.name.clone() };
    crate::logs::log_with_app(app, "INFO", "Packs", &format!("安装 CurseForge 组合包: {} (MC {})", pack_name, mc_version)).await;

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    let total = manifest.files.len();
    let _ = app.emit("pack-progress", PackProgress {
        message: format!("正在下载 {} 个模组...", total), progress: 10,
    });

    let mut downloaded = 0usize;
    let mut errors = Vec::new();

    for (i, entry) in manifest.files.iter().enumerate() {
        // 获取文件下载 URL
        let url = format!(
            "https://api.curseforge.com/v1/mods/{}/files/{}",
            entry.project_id, entry.file_id
        );
        match client.get(&url).header("x-api-key", &cf_api_key()).send().await {
            Ok(resp) => {
                match resp.json::<serde_json::Value>().await {
                    Ok(json) => {
                        let dl_url = json["data"]["downloadUrl"].as_str()
                            .or_else(|| json["data"]["download_url"].as_str());
                        let file_name = json["data"]["fileName"].as_str()
                            .or_else(|| json["data"]["file_name"].as_str())
                            .unwrap_or("unknown.jar");

                        if let Some(dl) = dl_url {
                            let dest = version_dir.join("mods").join(file_name);
                            if let Some(parent) = dest.parent() {
                                if let Err(e) = tokio::fs::create_dir_all(parent).await {
                                    crate::logs::log_with_app(app, "ERROR", "Packs", &format!("创建 mods 目录失败: {}", e)).await;
                                }
                            }
                            match client.get(dl).send().await {
                                Ok(r) => {
                                    if let Ok(bytes) = r.bytes().await {
                                        if let Err(e) = tokio::fs::write(&dest, &bytes).await {
                                            errors.push(format!("写入失败: {} ({})", file_name, e));
                                        } else {
                                            downloaded += 1;
                                        }
                                    }
                                }
                                Err(e) => errors.push(format!("{}: {}", file_name, e)),
                            }
                        } else {
                            errors.push(format!("{} 无下载链接", file_name));
                        }
                    }
                    Err(e) => errors.push(format!("解析文件信息失败: {}", e)),
                }
            }
            Err(e) => errors.push(format!("请求文件 #{} 失败: {}", entry.project_id, e)),
        }

        let pct = 10 + ((i + 1) as f64 / total as f64 * 60.0) as u32;
        let _ = app.emit("pack-progress", PackProgress {
            message: format!("下载模组 {}/{}", i + 1, total), progress: pct,
        });
    }

    // 复制 overrides
    let _ = app.emit("pack-progress", PackProgress {
        message: "复制覆盖文件...".to_string(), progress: 75,
    });

    let overrides_prefix = format!("{}/", manifest.overrides);
    let mut copied = 0u32;
    for i in 0..archive.len() {
        let entry_name;
        let rel_path;
        let dest;
        let file_data;
        {
            let mut zip_file = match archive.by_index(i) {
                Ok(f) => f,
                Err(_) => continue,
            };
            let name = zip_file.name().to_string();
            if !name.starts_with(&overrides_prefix) || name == overrides_prefix { continue; }
            let rel = name[overrides_prefix.len()..].to_string();
            if rel.is_empty() { continue; }
            if zip_file.is_dir() { continue; }
            entry_name = name;
            rel_path = rel;
            dest = version_dir.join(&rel_path);
            let mut buf = Vec::new();
            if std::io::copy(&mut zip_file, &mut buf).is_err() { continue; }
            file_data = buf;
        }
        // zip_file 已 drop，后续操作可以安全 await
        if let Some(parent) = dest.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                crate::logs::log_with_app(app, "ERROR", "Packs", &format!("创建覆盖目录失败 '{}': {}", parent.display(), e)).await;
            }
        }
        if let Err(e) = std::fs::write(&dest, &file_data) {
            crate::logs::log_with_app(app, "ERROR", "Packs", &format!("写入覆盖文件失败 '{}': {}", dest.display(), e)).await;
        } else {
            copied += 1;
        }
    }

    let _ = app.emit("pack-progress", PackProgress {
        message: "安装完成".to_string(), progress: 100,
    });

    let mut msg = format!("组合包「{}」安装完成: {} 个模组已下载", pack_name, downloaded);
    if !errors.is_empty() {
        msg.push_str(&format!("\n{} 个文件失败: {}", errors.len(), errors.join("; ")));
    }
    if copied > 0 {
        msg.push_str(&format!("\n{} 个覆盖文件已复制", copied));
    }

    crate::logs::log_with_app(app, "INFO", "Packs", &msg).await;
    Ok(msg)
}

// ===== Modrinth mrpack 格式安装 =====

async fn install_modrinth_pack(
    app: &AppHandle,
    archive: &mut zip::ZipArchive<std::fs::File>,
    install_dir: &str,
) -> Result<String, String> {
    let index: MRPackIndex = {
        let mut f = archive.by_name("modrinth.index.json")
            .map_err(|_| "无法读取 modrinth.index.json".to_string())?;
        serde_json::from_reader(&mut f)
            .map_err(|e| format!("modrinth.index.json 解析失败: {}", e))?
    };

    let mc_version = index.dependencies.get("minecraft")
        .ok_or("modrinth.index.json 未指定 Minecraft 版本".to_string())?;
    let version_dir = PathBuf::from(install_dir).join("MC_versions").join(mc_version);

    if !version_dir.exists() {
        return Err(format!(
            "此组合包需要 Minecraft {}，请先在「版本下载」页面下载该版本",
            mc_version
        ));
    }

    let pack_name = if index.name.is_empty() { format!("MR 组合包 ({})", mc_version) } else { index.name.clone() };
    crate::logs::log_with_app(app, "INFO", "Packs", &format!("安装 Modrinth 组合包: {} (MC {})", pack_name, mc_version)).await;

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    let total = index.files.len();
    let mut downloaded = 0usize;
    let mut errors = Vec::new();

    for (i, entry) in index.files.iter().enumerate() {
        if let Some(dl_url) = entry.downloads.first() {
            let dest = version_dir.join(&entry.path);
            if let Some(parent) = dest.parent() {
                if let Err(e) = tokio::fs::create_dir_all(parent).await {
                    crate::logs::log_with_app(app, "ERROR", "Packs", &format!("创建目录失败 '{}': {}", parent.display(), e)).await;
                }
            }
            match client.get(dl_url.as_str()).send().await {
                Ok(resp) => {
                    match resp.bytes().await {
                        Ok(bytes) => {
                            if let Err(e) = tokio::fs::write(&dest, &bytes).await {
                                errors.push(format!("写入失败: {} ({})", entry.path, e));
                            } else {
                                downloaded += 1;
                            }
                        }
                        Err(e) => errors.push(format!("{}: {}", entry.path, e)),
                    }
                }
                Err(e) => errors.push(format!("{}: {}", entry.path, e)),
            }
        } else {
            errors.push(format!("{}: 无下载链接", entry.path));
        }

        if total > 0 {
            let pct = 10 + ((i + 1) as f64 / total as f64 * 60.0) as u32;
            let _ = app.emit("pack-progress", PackProgress {
                message: format!("下载文件 {}/{}", i + 1, total), progress: pct,
            });
        }
    }

    // 复制 overrides（通用 + 客户端专用）
    let override_dirs = ["overrides/", "client-overrides/"];
    let mut override_copied = 0u32;

    for overrides_prefix in &override_dirs {
        for i in 0..archive.len() {
            let dest;
            let file_data;
            {
                let mut zip_file = match archive.by_index(i) {
                    Ok(f) => f,
                    Err(_) => continue,
                };
                let name = zip_file.name().to_string();
                if !name.starts_with(overrides_prefix) || name == *overrides_prefix { continue; }
                let rel = name[overrides_prefix.len()..].to_string();
                if rel.is_empty() { continue; }
                if zip_file.is_dir() { continue; }
                dest = version_dir.join(&rel);
                let mut buf = Vec::new();
                if std::io::copy(&mut zip_file, &mut buf).is_err() { continue; }
                file_data = buf;
            }
            // zip_file 已 drop，可以安全 await
            if let Some(parent) = dest.parent() {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    crate::logs::log_with_app(app, "ERROR", "Packs", &format!("创建覆盖目录失败 '{}': {}", parent.display(), e)).await;
                }
            }
            if let Err(e) = std::fs::write(&dest, &file_data) {
                crate::logs::log_with_app(app, "ERROR", "Packs", &format!("写入覆盖文件失败 '{}': {}", dest.display(), e)).await;
            } else {
                override_copied += 1;
            }
        }
    }

    let _ = app.emit("pack-progress", PackProgress {
        message: "安装完成".to_string(), progress: 100,
    });

    let mut msg = format!("组合包「{}」安装完成: {} 个文件已下载", pack_name, downloaded);
    if !errors.is_empty() {
        msg.push_str(&format!("\n{} 个文件失败: {}", errors.len(), errors.join("; ")));
    }
    if override_copied > 0 {
        msg.push_str(&format!("\n{} 个覆盖文件已复制", override_copied));
    }

    crate::logs::log_with_app(app, "INFO", "Packs", &msg).await;
    Ok(msg)
}

// ===== 传统 ZIP（无 manifest，按文件名启发式分配） =====

async fn install_legacy_pack(
    app: &AppHandle,
    archive: &mut zip::ZipArchive<std::fs::File>,
    install_dir: &str,
) -> Result<String, String> {
    let version_dir = PathBuf::from(install_dir);
    let mods_dir = version_dir.join("mods");
    let config_dir = version_dir.join("config");
    let shaderpacks_dir = version_dir.join("shaderpacks");
    let scripts_dir = version_dir.join("scripts");

    for dir in &[&mods_dir, &config_dir, &shaderpacks_dir, &scripts_dir] {
        if let Err(e) = tokio::fs::create_dir_all(dir).await {
            crate::logs::log_with_app(app, "ERROR", "Packs", &format!("创建目录失败 '{}': {}", dir.display(), e)).await;
        }
    }

    let total = archive.len();
    let _ = app.emit("pack-progress", PackProgress {
        message: format!("开始解压，共 {} 个文件（传统模式）", total), progress: 0,
    });

    for i in 0..total {
        let out_path;
        let file_data;
        let dest;
        {
            let mut file = archive.by_index(i).map_err(|e| format!("读取 ZIP 条目失败: {}", e))?;
            out_path = file.name().to_string();

            dest = if out_path.contains("mods/") || out_path.ends_with(".jar") || out_path.ends_with(".disable") {
                let name = out_path.split('/').last().unwrap_or(&out_path);
                mods_dir.join(name)
            } else if out_path.contains("shaderpacks/") || (out_path.ends_with(".zip") && out_path.to_lowercase().contains("shader")) {
                let name = out_path.split('/').last().unwrap_or(&out_path);
                shaderpacks_dir.join(name)
            } else if out_path.contains("config/") {
                let name = out_path.split('/').last().unwrap_or(&out_path);
                config_dir.join(name)
            } else if out_path.contains("scripts/") {
                let name = out_path.split('/').last().unwrap_or(&out_path);
                scripts_dir.join(name)
            } else if out_path.contains("resourcepacks/") {
                let name = out_path.split('/').last().unwrap_or(&out_path);
                version_dir.join("resourcepacks").join(name)
            } else {
                continue;
            };

            let mut buf = Vec::new();
            if std::io::copy(&mut file, &mut buf).is_err() {
                continue;
            }
            file_data = buf;
        } // file dropped here

        if let Some(parent) = dest.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                crate::logs::log_with_app(app, "ERROR", "Packs", &format!("创建目录失败 '{}': {}", parent.display(), e)).await;
            }
        }

        if let Err(e) = std::fs::write(&dest, &file_data) {
            crate::logs::log_with_app(app, "ERROR", "Packs", &format!("写入文件失败 '{}': {}", dest.display(), e)).await;
        }

        let pct = ((i + 1) as f64 / total as f64 * 100.0) as u32;
        let _ = app.emit("pack-progress", PackProgress {
            message: format!("解压中: {} ({}/{})", out_path, i + 1, total), progress: pct,
        });
    }

    crate::logs::log_with_app(app, "INFO", "Packs", "传统模式组合包安装完成").await;

    let _ = app.emit("pack-progress", PackProgress {
        message: "组合包安装完成（传统模式，请确认文件位置正确）".to_string(), progress: 100,
    });

    Ok("组合包安装完成（传统模式，未检测到 manifest，已按文件名分类；请确认文件位置是否正确）".to_string())
}

// ===== CurseForge ID 安装 =====

#[tauri::command]
pub async fn install_pack_from_curseforge(
    app: AppHandle,
    project_id: i64,
    version_dir: String,
) -> Result<String, String> {
    let client = reqwest::Client::new();

    let _ = app.emit("pack-progress", PackProgress {
        message: "正在获取 CurseForge 项目信息...".to_string(), progress: 10,
    });

    let url = format!("https://api.curseforge.com/v1/mods/{}/files", project_id);
    let resp = client
        .get(&url)
        .header("x-api-key", &cf_api_key())
        .query(&[("pageSize", "10")])
        .send()
        .await
        .map_err(|e| format!("获取 CurseForge 项目失败: {}", e))?;

    let body: serde_json::Value = resp.json().await
        .map_err(|e| format!("解析项目信息失败: {}", e))?;

    let data = body["data"].as_array()
        .ok_or("未找到文件列表".to_string())?;

    // 优先选 release，否则取最新的
    let file = data.iter()
        .find(|f| f["releaseType"].as_i64() == Some(1))
        .or_else(|| data.first())
        .ok_or("未找到可下载的文件".to_string())?;

    let download_url = file["downloadUrl"].as_str()
        .or_else(|| file["download_url"].as_str())
        .ok_or("未找到下载链接".to_string())?;

    let file_name = file["fileName"].as_str()
        .or_else(|| file["file_name"].as_str())
        .unwrap_or("pack.zip");

    let _ = app.emit("pack-progress", PackProgress {
        message: format!("正在下载: {}", file_name), progress: 30,
    });

    let zip_bytes = client.get(download_url)
        .send().await.map_err(|e| format!("下载失败: {}", e))?
        .bytes().await.map_err(|e| format!("读取数据失败: {}", e))?;

    let temp_dir = std::env::temp_dir();
    let temp_zip = temp_dir.join(file_name);
    tokio::fs::write(&temp_zip, &zip_bytes).await
        .map_err(|e| format!("保存临时文件失败: {}", e))?;

    let result = install_pack_from_zip(app.clone(), temp_zip.to_string_lossy().to_string(), version_dir).await;

    if let Err(e) = tokio::fs::remove_file(&temp_zip).await {
        crate::logs::log_with_app(&app, "WARN", "Packs", &format!("清理临时 ZIP 文件失败: {}", e)).await;
    }
    result
}
