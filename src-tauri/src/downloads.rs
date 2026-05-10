use std::path::PathBuf;

#[derive(serde::Serialize)]
pub struct DownloadedItem {
    pub id: String,
    pub name: String,
    pub item_type: String,
    pub path: String,
    pub size: u64,
    pub has_jar: bool,
    pub has_json: bool,
    pub mod_count: usize,
    pub shader_count: usize,
    pub resourcepack_count: usize,
    pub lib_count: usize,
    pub version_type: String,
    pub parent_version: String,
}

#[tauri::command]
pub async fn get_downloaded_items(install_dir: String) -> Result<Vec<DownloadedItem>, String> {
    let base = PathBuf::from(&install_dir);
    let mut items = Vec::new();

    // 扫描 MC_versions 下的游戏版本
    let mc_dir = base.join("MC_versions");
    if mc_dir.exists() {
        if let Ok(mut rd) = tokio::fs::read_dir(&mc_dir).await {
            while let Ok(Some(entry)) = rd.next_entry().await {
                if entry.file_type().await.map(|t| t.is_dir()).unwrap_or(false) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let ver_path = entry.path();

                    let has_jar = ver_path.join(format!("{}.jar", name)).exists();
                    let has_json = ver_path.join(format!("{}.json", name)).exists();

                    let mods_path = ver_path.join("mods");
                    let shaders_path = ver_path.join("shaderpacks");
                    let rp_path = ver_path.join("resourcepacks");
                    let lib_path = ver_path.join("libraries");
                    let _assets_path = ver_path.join("assets");

                    let mod_count = if mods_path.exists() { count_files(&mods_path).await } else { 0 };
                    let shader_count = if shaders_path.exists() { count_files(&shaders_path).await } else { 0 };
                    let rp_count = if rp_path.exists() { count_files(&rp_path).await } else { 0 };
                    let lib_count = if lib_path.exists() { count_dirs(&lib_path).await } else { 0 };

                    let size = dir_size(&ver_path).await;

                    items.push(DownloadedItem {
                        id: format!("game_{}", name),
                        name: name.clone(),
                        item_type: "game".to_string(),
                        path: ver_path.to_string_lossy().to_string(),
                        size,
                        has_jar,
                        has_json,
                        mod_count,
                        shader_count,
                        resourcepack_count: rp_count,
                        lib_count,
                        version_type: detect_version_type(&name, &ver_path),
                        parent_version: extract_game_version_dl(&name, &ver_path),
                    });
                }
            }
        }
    }

    // 按名称降序排序（新版在前）
    items.sort_by(|a, b| b.name.cmp(&a.name));
    Ok(items)
}

#[tauri::command]
pub async fn delete_downloaded_item(path: String) -> Result<String, String> {
    let p = PathBuf::from(&path);
    if !p.exists() {
        return Err("路径不存在".to_string());
    }

    tokio::fs::remove_dir_all(&p)
        .await
        .map_err(|e| format!("删除失败: {}", e))?;

    Ok("删除成功".to_string())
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
            if entry.file_type().await.map(|t| t.is_file()).unwrap_or(false) { count += 1; }
        }
    }
    count
}

async fn count_dirs(path: &PathBuf) -> usize {
    let mut count = 0;
    if let Ok(mut rd) = tokio::fs::read_dir(path).await {
        while let Ok(Some(entry)) = rd.next_entry().await {
            if entry.file_type().await.map(|t| t.is_dir()).unwrap_or(false) { count += 1; }
        }
    }
    count
}

// ===== 版本类型检测 =====

fn detect_version_type(name: &str, ver_path: &PathBuf) -> String {
    if name.starts_with("fabric-loader-") {
        "fabric".to_string()
    } else if name.contains("-forge-") {
        "forge".to_string()
    } else if name.starts_with("quilt-loader-") {
        "quilt".to_string()
    } else {
        let json_path = ver_path.join(format!("{}.json", name));
        if let Ok(content) = std::fs::read_to_string(&json_path) {
            if let Ok(meta) = serde_json::from_str::<serde_json::Value>(&content) {
                if meta.get("inheritsFrom").is_some() {
                    return "modded".to_string();
                }
            }
        }
        "vanilla".to_string()
    }
}

fn extract_game_version_dl(name: &str, _ver_path: &PathBuf) -> String {
    if let Some(after) = name.strip_prefix("fabric-loader-") {
        if let Some(pos) = after.rfind('-') { return after[pos+1..].to_string(); }
        return after.to_string();
    }
    if let Some(after) = name.strip_prefix("quilt-loader-") {
        if let Some(pos) = after.rfind('-') { return after[pos+1..].to_string(); }
        return after.to_string();
    }
    if let Some(pos) = name.find("-forge-") {
        return name[..pos].to_string();
    }
    name.to_string()
}
