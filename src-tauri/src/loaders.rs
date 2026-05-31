use std::path::PathBuf;
use tauri::Emitter;

const USER_AGENT: &str = "ViewNMGame/1.0";

// ===== Fabric =====

#[derive(serde::Serialize, Clone)]
pub struct LoaderVersion {
    pub version: String,
    pub stable: bool,
}

#[tauri::command]
pub async fn fetch_fabric_loaders(game_version: String) -> Result<Vec<LoaderVersion>, String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    // 获取该游戏版本支持的 Fabric Loader 列表
    let url = format!("https://meta.fabricmc.net/v2/versions/loader/{}", game_version);
    let resp = client.get(&url).send().await.map_err(|e| format!("请求 Fabric API 失败: {}", e))?;
    let data: Vec<serde_json::Value> = resp.json().await.map_err(|e| format!("解析 Fabric 响应失败: {}", e))?;

    let mut loaders: Vec<LoaderVersion> = data.iter()
        .filter_map(|v| {
            let version = v.get("loader")?.get("version")?.as_str()?;
            let stable = v.get("loader")?.get("stable").and_then(|s| s.as_bool()).unwrap_or(false);
            Some(LoaderVersion { version: version.to_string(), stable })
        })
        .collect();

    // 去重并按版本排序（新版本在前）
    loaders.sort_by(|a, b| {
        let va: Vec<u32> = a.version.split('.').filter_map(|s| s.parse().ok()).collect();
        let vb: Vec<u32> = b.version.split('.').filter_map(|s| s.parse().ok()).collect();
        vb.cmp(&va)
    });
    loaders.dedup_by(|a, b| a.version == b.version);

    Ok(loaders)
}

#[tauri::command]
pub async fn install_fabric_loader(
    app: tauri::AppHandle,
    game_version: String,
    loader_version: String,
    install_dir: String,
) -> Result<String, String> {
    crate::logs::log_with_app(&app, "INFO", "Loaders", &format!("开始安装 Fabric Loader {} for MC {}", loader_version, game_version)).await;

    let vanilla_dir = PathBuf::from(&install_dir).join("MC_versions").join(&game_version);
    let vanilla_json_path = vanilla_dir.join(format!("{}.json", game_version));
    let vanilla_jar = vanilla_dir.join(format!("{}.jar", game_version));

    if !vanilla_json_path.exists() || !vanilla_jar.exists() {
        return Err("请先下载该游戏版本".to_string());
    }

    let vanilla_json: serde_json::Value = {
        let content = tokio::fs::read_to_string(&vanilla_json_path)
            .await
            .map_err(|e| format!("读取版本 JSON 失败: {}", e))?;
        serde_json::from_str(&content).map_err(|e| format!("解析版本 JSON 失败: {}", e))?
    };

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {}", e))?;

    // 获取 Fabric Loader profile JSON
    let profile_url = format!(
        "https://meta.fabricmc.net/v2/versions/loader/{}/{}/profile/json",
        game_version, loader_version
    );
    let profile_json: serde_json::Value = client
        .get(&profile_url)
        .send()
        .await
        .map_err(|e| format!("获取 Fabric profile 失败: {}", e))?
        .json()
        .await
        .map_err(|e| format!("解析 Fabric profile 失败: {}", e))?;

    let fabric_version_id = format!("fabric-loader-{}-{}", loader_version, game_version);
    let fabric_dir = PathBuf::from(&install_dir).join("MC_versions").join(&fabric_version_id);
    tokio::fs::create_dir_all(&fabric_dir)
        .await
        .map_err(|e| format!("创建目录失败: {}", e))?;

    // 1. 复制原版 JAR
    let target_jar = fabric_dir.join(format!("{}.jar", game_version));
    tokio::fs::copy(&vanilla_jar, &target_jar)
        .await
        .map_err(|e| format!("复制原版 JAR 失败: {}", e))?;

    // 2. 复制原版 libraries
    let vanilla_lib_dir = vanilla_dir.join("libraries");
    let fabric_lib_dir = fabric_dir.join("libraries");
    if vanilla_lib_dir.exists() {
        copy_dir_recursive(&vanilla_lib_dir, &fabric_lib_dir).await
            .map_err(|e| format!("复制 libraries 失败: {}", e))?;
    }

    // 3. 合并 libraries 列表并下载 Fabric 专属 libs
    let fabric_libs = profile_json.get("libraries").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let vanilla_libs = vanilla_json.get("libraries").and_then(|v| v.as_array()).cloned().unwrap_or_default();

    // 下载 Fabric 新增 libraries
    for lib in &fabric_libs {
        let name = lib.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name.is_empty() { continue; }
        let lib_path = maven_path(fabric_lib_dir.clone(), name);
        if lib_path.exists() { continue; }
        if let Some(parent) = lib_path.parent() {
            let _ = tokio::fs::create_dir_all(parent).await;
        }

        let maven_url = lib.get("url").and_then(|v| v.as_str())
            .filter(|u| !u.is_empty())
            .map(|u| format!("{}{}", u.trim_end_matches('/'), maven_relative(name)))
            .unwrap_or_else(|| format_maven_url(name));

        let dest = lib_path.clone();
        let c = client.clone();
        let dl_total = lib.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
        let vid = fabric_version_id.clone();
        let fname = name.to_string();

        match download_single_lib(&app, &c, &maven_url, &dest, &vid, &fname, dl_total).await {
            Ok(_) => {}
            Err(e) => {
                crate::logs::log_with_app(&app, "ERROR", "Loaders", &format!("Fabric library 下载失败: {} ({})", fname, e)).await;
            }
        }
    }

    // 4. 合并 libraries 列表（去重，按 name）
    let mut merged_libs = vanilla_libs.clone();
    for lib in &fabric_libs {
        let lib_name = lib.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if lib_name.is_empty() { continue; }
        if !merged_libs.iter().any(|l| l.get("name").and_then(|v| v.as_str()) == Some(lib_name)) {
            merged_libs.push(lib.clone());
        }
    }

    // 5. 合并 arguments（vanilla 为基础，Fabric 追加 jvm 参数）
    let vanilla_game_args = vanilla_json.get("arguments").and_then(|a| a.get("game")).cloned()
        .unwrap_or(serde_json::json!([]));
    let mut vanilla_jvm_args = vanilla_json.get("arguments").and_then(|a| a.get("jvm")).cloned()
        .unwrap_or(serde_json::json!([]));
    // 追加 Fabric 的 jvm 参数
    if let Some(fabric_jvm_args) = profile_json.get("arguments").and_then(|a| a.get("jvm")).and_then(|v| v.as_array()) {
        if let Some(arr) = vanilla_jvm_args.as_array_mut() {
            for arg in fabric_jvm_args {
                if !arr.iter().any(|a| a == arg) {
                    arr.push(arg.clone());
                }
            }
        }
    }

    // 6. 构建自包含 JSON（无 inheritsFrom）
    let merged_json = serde_json::json!({
        "id": fabric_version_id,
        "type": "release",
        "mainClass": profile_json.get("mainClass").and_then(|v| v.as_str()).unwrap_or("net.fabricmc.loader.impl.launch.knot.KnotClient"),
        "assetIndex": vanilla_json.get("assetIndex").cloned().unwrap_or(serde_json::json!({"id": game_version})),
        "javaVersion": vanilla_json.get("javaVersion").clone(),
        "libraries": merged_libs,
        "arguments": {
            "game": vanilla_game_args,
            "jvm": vanilla_jvm_args,
        },
        // 自定义字段：告知 launcher 去哪里找 assets
        "assetBaseVersion": game_version,
    });

    let fabric_json_path = fabric_dir.join(format!("{}.json", fabric_version_id));
    let fjson = serde_json::to_string_pretty(&merged_json).unwrap_or_default();
    tokio::fs::write(&fabric_json_path, fjson)
        .await
        .map_err(|e| format!("保存 Fabric JSON 失败: {}", e))?;

    // 7. 创建空的数据目录（准备好放 mods/shaderpacks 等）
    for sub in &["mods", "shaderpacks", "resourcepacks", "config", "scripts", "saves"] {
        let _ = tokio::fs::create_dir_all(fabric_dir.join(sub)).await;
    }

    crate::logs::log_with_app(&app, "INFO", "Loaders",
        &format!("Fabric Loader {} 安装完成: {}", loader_version, fabric_version_id)).await;

    Ok(format!("Fabric Loader {} 安装完成 → {}", loader_version, fabric_version_id))
}

// ===== Forge =====

#[tauri::command]
pub async fn fetch_forge_versions(game_version: String) -> Result<Vec<String>, String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    // 解析 Forge maven metadata
    let url = "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml";
    let resp = client.get(url).send().await.map_err(|e| format!("请求 Forge 元数据失败: {}", e))?;
    let xml = resp.text().await.map_err(|e| format!("读取 Forge 元数据失败: {}", e))?;

    let mut versions: Vec<String> = Vec::new();
    let search = format!("{}-", game_version);
    for line in xml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("<version>") && trimmed.contains(&search) {
            let v = trimmed
                .trim_start_matches("<version>")
                .trim_end_matches("</version>")
                .to_string();
            versions.push(v);
        }
    }
    versions.sort_by(|a, b| b.cmp(a)); // 新版本在前

    Ok(versions)
}

#[tauri::command]
pub async fn install_forge(
    app: tauri::AppHandle,
    game_version: String,
    forge_version: String,
    install_dir: String,
) -> Result<String, String> {
    crate::logs::log_with_app(&app, "INFO", "Loaders", &format!("开始安装 Forge {} for MC {}", forge_version, game_version)).await;

    let vanilla_dir = PathBuf::from(&install_dir).join("MC_versions").join(&game_version);
    let vanilla_json_path = vanilla_dir.join(format!("{}.json", game_version));
    let vanilla_jar = vanilla_dir.join(format!("{}.jar", game_version));

    if !vanilla_json_path.exists() || !vanilla_jar.exists() {
        return Err("请先下载该游戏版本".to_string());
    }

    let vanilla_json: serde_json::Value = {
        let content = tokio::fs::read_to_string(&vanilla_json_path)
            .await
            .map_err(|e| format!("读取版本 JSON 失败: {}", e))?;
        serde_json::from_str(&content).map_err(|e| format!("解析版本 JSON 失败: {}", e))?
    };

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {}", e))?;

    let forge_version_id = format!("{}-forge-{}", game_version, forge_version);
    let installer_url = format!(
        "https://maven.minecraftforge.net/net/minecraftforge/forge/{}/forge-{}-installer.jar",
        forge_version, forge_version
    );

    let forge_dir = PathBuf::from(&install_dir).join("MC_versions").join(&forge_version_id);
    tokio::fs::create_dir_all(&forge_dir)
        .await
        .map_err(|e| format!("创建目录失败: {}", e))?;

    // 下载 installer
    let installer_path = forge_dir.join("forge-installer.jar");
    let response = client.get(&installer_url).send().await
        .map_err(|e| format!("下载 Forge installer 失败: {}", e))?;
    let bytes = response.bytes().await
        .map_err(|e| format!("读取 installer 数据失败: {}", e))?;
    tokio::fs::write(&installer_path, &bytes)
        .await
        .map_err(|e| format!("保存 installer 失败: {}", e))?;

    // 解析 installer 中的 version.json
    let installer_data = bytes.to_vec();
    match tokio::task::spawn_blocking(move || {
        let cursor = std::io::Cursor::new(&installer_data);
        let mut archive = match zip::ZipArchive::new(cursor) { Ok(a) => a, Err(_) => return None };
        let mut version_json = None;
        for i in 0..archive.len() {
            if let Ok(mut file) = archive.by_index(i) {
                let name = file.name().to_string();
                if name == "version.json" || name.ends_with("version.json") {
                    let mut content = String::new();
                    if std::io::Read::read_to_string(&mut file, &mut content).is_ok() {
                        version_json = Some(content);
                        break;
                    }
                }
            }
        }
        version_json
    }).await.map_err(|e| format!("解析 installer 失败: {}", e))? {
        Some(version_json_content) => {
            let mut forge_meta: serde_json::Value = serde_json::from_str(&version_json_content)
                .map_err(|e| format!("解析 Forge version.json 失败: {}", e))?;
            forge_meta["id"] = serde_json::Value::String(forge_version_id.clone());

            // 处理 inheritsFrom：将父版本的字段合并进来
            if forge_meta.get("inheritsFrom").is_some() {
                // 补充 assetIndex / javaVersion（如果没有）
                if forge_meta.get("assetIndex").is_none() {
                    forge_meta["assetIndex"] = vanilla_json.get("assetIndex").cloned().unwrap_or(serde_json::json!({"id": game_version}));
                }
                if forge_meta.get("javaVersion").is_none() {
                    forge_meta["javaVersion"] = vanilla_json.get("javaVersion").cloned().unwrap_or(serde_json::Value::Null);
                }
                // 添加自定义字段
                forge_meta["assetBaseVersion"] = serde_json::Value::String(game_version.clone());
            }

            // 1. 复制原版 JAR
            let target_jar = forge_dir.join(format!("{}.jar", game_version));
            if let Err(e) = tokio::fs::copy(&vanilla_jar, &target_jar).await {
                crate::logs::log_with_app(&app, "ERROR", "Loaders", &format!("Forge 原版 JAR 复制失败: {}", e)).await;
            }

            // 2. 复制原版 libraries
            let vanilla_lib_dir = vanilla_dir.join("libraries");
            let forge_lib_dir = forge_dir.join("libraries");
            if vanilla_lib_dir.exists() {
                if let Err(e) = copy_dir_recursive(&vanilla_lib_dir, &forge_lib_dir).await {
                    crate::logs::log_with_app(&app, "ERROR", "Loaders", &format!("Forge libraries 复制失败: {}", e)).await;
                }
            }

            // 3. 下载 Forge libraries
            if let Some(libraries) = forge_meta.get("libraries").and_then(|v| v.as_array()) {
                for lib in libraries {
                    let name = lib.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    if name.is_empty() { continue; }
                    let lib_path = maven_path(forge_lib_dir.clone(), name);
                    if lib_path.exists() { continue; }
                    if let Some(parent) = lib_path.parent() { let _ = tokio::fs::create_dir_all(parent).await; }

                    let maven_url = lib.get("url").and_then(|v| v.as_str())
                        .filter(|u| !u.is_empty())
                        .map(|u| format!("{}{}", u.trim_end_matches('/'), maven_relative(name)))
                        .unwrap_or_else(|| format_maven_url(name));

                    let dest = lib_path.clone();
                    let c = client.clone();
                    let vid = forge_version_id.clone();
                    let fname = name.to_string();
                    let dl_total = lib.get("size").and_then(|v| v.as_u64()).unwrap_or(0);

                    if let Err(e) = download_single_lib(&app, &c, &maven_url, &dest, &vid, &fname, dl_total).await {
                        crate::logs::log_with_app(&app, "ERROR", "Loaders", &format!("Forge library 下载失败: {} ({})", fname, e)).await;
                    }
                }
            }

            // 4. 保存 JSON
            let forge_json_path = forge_dir.join(format!("{}.json", forge_version_id));
            let fjson = serde_json::to_string_pretty(&forge_meta).unwrap_or_default();
            tokio::fs::write(&forge_json_path, fjson)
                .await
                .map_err(|e| format!("保存 Forge JSON 失败: {}", e))?;

            // 5. 创建数据目录
            for sub in &["mods", "shaderpacks", "resourcepacks", "config", "scripts", "saves"] {
                let _ = tokio::fs::create_dir_all(forge_dir.join(sub)).await;
            }

            crate::logs::log_with_app(&app, "INFO", "Loaders",
                &format!("Forge {} 安装完成: {}", forge_version, forge_version_id)).await;
            Ok(format!("Forge {} 安装完成 → {}", forge_version, forge_version_id))
        }
        None => {
            Err(format!(
                "Forge installer 已下载到:\n{}\n\n请使用 Java 运行此 installer:\njava -jar forge-installer.jar --installClient",
                installer_path.display()
            ))
        }
    }
}

// ===== Quilt =====

#[tauri::command]
pub async fn fetch_quilt_loaders(game_version: String) -> Result<Vec<LoaderVersion>, String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    let url = format!("https://meta.quiltmc.org/v3/versions/loader/{}", game_version);
    let resp = client.get(&url).send().await.map_err(|e| format!("请求 Quilt API 失败: {}", e))?;
    let data: Vec<serde_json::Value> = resp.json().await.map_err(|e| format!("解析 Quilt 响应失败: {}", e))?;

    let mut loaders: Vec<LoaderVersion> = data.iter()
        .filter_map(|v| {
            let version = v.get("loader")?.get("version")?.as_str()?;
            Some(LoaderVersion { version: version.to_string(), stable: true })
        })
        .collect();
    loaders.sort_by(|a, b| {
        let va: Vec<u32> = a.version.split('.').filter_map(|s| s.parse().ok()).collect();
        let vb: Vec<u32> = b.version.split('.').filter_map(|s| s.parse().ok()).collect();
        vb.cmp(&va)
    });
    loaders.dedup_by(|a, b| a.version == b.version);
    Ok(loaders)
}

#[tauri::command]
pub async fn install_quilt_loader(
    app: tauri::AppHandle,
    game_version: String,
    loader_version: String,
    install_dir: String,
) -> Result<String, String> {
    crate::logs::log_with_app(&app, "INFO", "Loaders", &format!("开始安装 Quilt Loader {} for MC {}", loader_version, game_version)).await;

    let vanilla_dir = PathBuf::from(&install_dir).join("MC_versions").join(&game_version);
    let vanilla_json_path = vanilla_dir.join(format!("{}.json", game_version));
    let vanilla_jar = vanilla_dir.join(format!("{}.jar", game_version));

    if !vanilla_json_path.exists() || !vanilla_jar.exists() {
        return Err("请先下载该游戏版本".to_string());
    }

    let vanilla_json: serde_json::Value = {
        let content = tokio::fs::read_to_string(&vanilla_json_path)
            .await
            .map_err(|e| format!("读取版本 JSON 失败: {}", e))?;
        serde_json::from_str(&content).map_err(|e| format!("解析版本 JSON 失败: {}", e))?
    };

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败: {}", e))?;

    let profile_url = format!(
        "https://meta.quiltmc.org/v3/versions/loader/{}/{}/profile/json",
        game_version, loader_version
    );
    let profile_json: serde_json::Value = client
        .get(&profile_url).send().await
        .map_err(|e| format!("获取 Quilt profile 失败: {}", e))?
        .json().await
        .map_err(|e| format!("解析 Quilt profile 失败: {}", e))?;

    let quilt_version_id = format!("quilt-loader-{}-{}", loader_version, game_version);
    let quilt_dir = PathBuf::from(&install_dir).join("MC_versions").join(&quilt_version_id);
    tokio::fs::create_dir_all(&quilt_dir)
        .await
        .map_err(|e| format!("创建目录失败: {}", e))?;

    // 1. 复制原版 JAR
    let target_jar = quilt_dir.join(format!("{}.jar", game_version));
    tokio::fs::copy(&vanilla_jar, &target_jar)
        .await
        .map_err(|e| format!("复制原版 JAR 失败: {}", e))?;

    // 2. 复制原版 libraries
    let vanilla_lib_dir = vanilla_dir.join("libraries");
    let quilt_lib_dir = quilt_dir.join("libraries");
    if vanilla_lib_dir.exists() {
        copy_dir_recursive(&vanilla_lib_dir, &quilt_lib_dir).await
            .map_err(|e| format!("复制 libraries 失败: {}", e))?;
    }

    // 3. 下载 Quilt 专属 libraries
    let quilt_libs = profile_json.get("libraries").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for lib in &quilt_libs {
        let name = lib.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name.is_empty() { continue; }
        let lib_path = maven_path(quilt_lib_dir.clone(), name);
        if lib_path.exists() { continue; }
        if let Some(parent) = lib_path.parent() {
            let _ = tokio::fs::create_dir_all(parent).await;
        }
        let maven_url = lib.get("url").and_then(|v| v.as_str())
            .filter(|u| !u.is_empty())
            .map(|u| format!("{}{}", u.trim_end_matches('/'), maven_relative(name)))
            .unwrap_or_else(|| format_maven_url(name));

        let dest = lib_path.clone();
        let c = client.clone();
        let vid = quilt_version_id.clone();
        let fname = name.to_string();
        if let Err(e) = download_single_lib(&app, &c, &maven_url, &dest, &vid, &fname, 0).await {
            crate::logs::log_with_app(&app, "ERROR", "Loaders", &format!("Quilt library 下载失败: {} ({})", fname, e)).await;
        }
    }

    // 4. 合并 libraries 列表
    let vanilla_libs = vanilla_json.get("libraries").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let mut merged_libs = vanilla_libs;
    for lib in &quilt_libs {
        let lib_name = lib.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if lib_name.is_empty() { continue; }
        if !merged_libs.iter().any(|l| l.get("name").and_then(|v| v.as_str()) == Some(lib_name)) {
            merged_libs.push(lib.clone());
        }
    }

    // 5. 合并 arguments
    let mut merged_args = vanilla_json.get("arguments").cloned().unwrap_or(serde_json::json!({"game": [], "jvm": []}));
    if let Some(quilt_args) = profile_json.get("arguments") {
        if let Some(quilt_jvm) = quilt_args.get("jvm").and_then(|v| v.as_array()) {
            if let Some(arr) = merged_args.get_mut("jvm").and_then(|v| v.as_array_mut()) {
                for arg in quilt_jvm {
                    if !arr.iter().any(|a| a == arg) { arr.push(arg.clone()); }
                }
            }
        }
        if let Some(quilt_game) = quilt_args.get("game").and_then(|v| v.as_array()) {
            if let Some(arr) = merged_args.get_mut("game").and_then(|v| v.as_array_mut()) {
                for arg in quilt_game {
                    if !arr.iter().any(|a| a == arg) { arr.push(arg.clone()); }
                }
            }
        }
    }

    // 6. 构建自包含 JSON
    let merged_json = serde_json::json!({
        "id": quilt_version_id,
        "type": "release",
        "mainClass": profile_json.get("mainClass").and_then(|v| v.as_str()).unwrap_or("org.quiltmc.loader.impl.launch.knot.KnotClient"),
        "assetIndex": vanilla_json.get("assetIndex").cloned().unwrap_or(serde_json::json!({"id": game_version})),
        "javaVersion": vanilla_json.get("javaVersion").clone(),
        "libraries": merged_libs,
        "arguments": merged_args,
        "assetBaseVersion": game_version,
    });

    let quilt_json_path = quilt_dir.join(format!("{}.json", quilt_version_id));
    let qjson = serde_json::to_string_pretty(&merged_json).unwrap_or_default();
    tokio::fs::write(&quilt_json_path, qjson)
        .await
        .map_err(|e| format!("保存 Quilt JSON 失败: {}", e))?;

    // 7. 创建数据目录
    for sub in &["mods", "shaderpacks", "resourcepacks", "config", "scripts", "saves"] {
        let _ = tokio::fs::create_dir_all(quilt_dir.join(sub)).await;
    }

    crate::logs::log_with_app(&app, "INFO", "Loaders",
        &format!("Quilt Loader {} 安装完成: {}", loader_version, quilt_version_id)).await;
    Ok(format!("Quilt Loader {} 安装完成 → {}", loader_version, quilt_version_id))
}

// ===== 辅助函数 =====

fn maven_path(base: PathBuf, name: &str) -> PathBuf {
    // com.example:artifact:1.0 → com/example/artifact/1.0/artifact-1.0.jar
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 { return base.join("unknown.jar"); }
    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    base.join(group)
        .join(artifact)
        .join(version)
        .join(format!("{}-{}.jar", artifact, version))
}

fn maven_relative(name: &str) -> String {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 { return String::new(); }
    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    format!("/{}/{}/{}/{}-{}.jar", group, artifact, version, artifact, version)
}

fn format_maven_url(name: &str) -> String {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 { return String::new(); }
    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    format!(
        "https://libraries.minecraft.net/{}/{}/{}/{}-{}.jar",
        group, artifact, version, artifact, version
    )
}

async fn download_single_lib(
    app: &tauri::AppHandle,
    client: &reqwest::Client,
    url: &str,
    dest: &PathBuf,
    version_id: &str,
    lib_name: &str,
    total_size: u64,
) -> Result<(), String> {
    let urls = vec![
        url.to_string(),
        url.replace("https://libraries.minecraft.net", "https://bmclapi2.bangbang93.com/libraries"),
    ];

    for u in &urls {
        let resp = match client.get(u).send().await {
            Ok(r) => r,
            Err(_) => continue,
        };
        if !resp.status().is_success() { continue; }

        let bytes = resp.bytes().await.map_err(|e| format!("读取失败: {}", e))?;
        tokio::fs::write(dest, &bytes).await.map_err(|e| format!("保存失败: {}", e))?;

        app.emit("download-progress", crate::games::DownloadProgress {
            version_id: version_id.to_string(),
            file_name: lib_name.to_string(),
            total_bytes: total_size,
            downloaded_bytes: bytes.len() as u64,
            speed: 0.0,
            status: "downloading".to_string(),
        }).ok();

        return Ok(());
    }

    Err("所有源下载失败".to_string())
}

async fn copy_dir_recursive(src: &PathBuf, dst: &PathBuf) -> std::io::Result<()> {
    tokio::fs::create_dir_all(dst).await?;
    let mut reader = tokio::fs::read_dir(src).await?;
    while let Some(entry) = reader.next_entry().await? {
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if entry.file_type().await?.is_dir() {
            Box::pin(copy_dir_recursive(&src_path, &dst_path)).await?;
        } else {
            tokio::fs::copy(&src_path, &dst_path).await?;
        }
    }
    Ok(())
}
