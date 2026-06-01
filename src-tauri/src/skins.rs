use std::path::PathBuf;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct SkinFile {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub is_active: bool,
}

#[tauri::command]
pub async fn list_skins(app_dir: String) -> Result<Vec<SkinFile>, String> {
    let skins_dir = PathBuf::from(&app_dir).join("skins");
    if !skins_dir.exists() {
        tokio::fs::create_dir_all(&skins_dir)
            .await
            .map_err(|e| format!("创建皮肤目录失败: {}", e))?;
        return Ok(Vec::new());
    }

    let active_path = skins_dir.join(".active");
    let active_name = if active_path.exists() {
        tokio::fs::read_to_string(&active_path).await.unwrap_or_else(|_| String::new())
    } else {
        String::new()
    };

    let mut skins = Vec::new();
    let mut read_dir = tokio::fs::read_dir(&skins_dir)
        .await
        .map_err(|e| format!("读取皮肤目录失败: {}", e))?;

    while let Some(entry) = read_dir.next_entry().await.map_err(|e| format!("读取目录项失败: {}", e))? {
        let path = entry.path();
        if path.extension().map(|e| e == "png").unwrap_or(false) && path.is_file() {
            let name = entry.file_name().to_string_lossy().to_string();
            let is_active = name == active_name;
            let size = entry.metadata().await.map(|m| m.len()).unwrap_or(0);

            skins.push(SkinFile {
                name,
                path: path.to_string_lossy().to_string(),
                size,
                is_active,
            });
        }
    }

    Ok(skins)
}

#[tauri::command]
pub async fn upload_skin(app_dir: String, source_path: String) -> Result<String, String> {
    let source = PathBuf::from(&source_path);
    if !source.exists() {
        return Err("源文件不存在".to_string());
    }

    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    if ext.to_lowercase() != "png" {
        return Err("仅支持 PNG 格式的皮肤文件".to_string());
    }

    let skins_dir = PathBuf::from(&app_dir).join("skins");
    tokio::fs::create_dir_all(&skins_dir)
        .await
        .map_err(|e| format!("创建皮肤目录失败: {}", e))?;

    let file_name = source
        .file_name()
        .ok_or_else(|| "无效的文件名".to_string())?;

    let dest = skins_dir.join(file_name);
    tokio::fs::copy(&source, &dest)
        .await
        .map_err(|e| format!("复制皮肤文件失败: {}", e))?;

    Ok(format!("皮肤已上传: {}", file_name.to_string_lossy()))
}

#[tauri::command]
pub async fn apply_skin(app_dir: String, skin_name: String) -> Result<String, String> {
    let active_path = PathBuf::from(&app_dir).join("skins").join(".active");
    tokio::fs::write(&active_path, &skin_name)
        .await
        .map_err(|e| format!("应用皮肤失败: {}", e))?;
    Ok(format!("已应用皮肤: {}", skin_name))
}

#[tauri::command]
pub async fn rename_skin(
    app_dir: String,
    old_name: String,
    new_name: String,
) -> Result<String, String> {
    if !new_name.ends_with(".png") { return Err("新文件名必须以 .png 结尾".to_string()); }
    if new_name.contains("..") || new_name.contains('/') || new_name.contains('\\') || old_name.contains("..") { return Err("文件名包含非法字符".into()); }

    let skins_dir = PathBuf::from(&app_dir).join("skins");
    let old_path = skins_dir.join(&old_name);
    let new_path = skins_dir.join(&new_name);

    tokio::fs::rename(&old_path, &new_path)
        .await
        .map_err(|e| format!("重命名失败: {}", e))?;

    // 如果重命名的是当前激活的皮肤，更新 .active 文件
    let active_path = skins_dir.join(".active");
    if active_path.exists() {
        if let Ok(current) = tokio::fs::read_to_string(&active_path).await {
            if current == old_name {
                if let Err(e) = tokio::fs::write(&active_path, &new_name).await {
                    crate::logs::write_log(&app_dir, "WARN", "Skins", &format!("重命名后更新激活状态失败: {}", e)).await;
                }
            }
        }
    }

    Ok(format!("已重命名为: {}", new_name))
}

#[tauri::command]
pub async fn delete_skin(app_dir: String, skin_name: String) -> Result<String, String> {
    let skin_path = PathBuf::from(&app_dir).join("skins").join(&skin_name);
    if skin_path.exists() {
        tokio::fs::remove_file(&skin_path)
            .await
            .map_err(|e| format!("删除皮肤失败: {}", e))?;

        let active_path = PathBuf::from(&app_dir).join("skins").join(".active");
        if active_path.exists() {
            if let Ok(current) = tokio::fs::read_to_string(&active_path).await {
                if current == skin_name {
                    if let Err(e) = tokio::fs::write(&active_path, "").await {
                        crate::logs::write_log(&app_dir, "WARN", "Skins", &format!("删除后清除激活状态失败: {}", e)).await;
                    }
                }
            }
        }

        Ok(format!("已删除: {}", skin_name))
    } else {
        Err("皮肤文件不存在".to_string())
    }
}

#[tauri::command]
pub async fn reset_skin(app_dir: String) -> Result<String, String> {
    let active_path = PathBuf::from(&app_dir).join("skins").join(".active");
    if let Err(e) = tokio::fs::write(&active_path, "").await {
        crate::logs::write_log(&app_dir, "WARN", "Skins", &format!("重置皮肤激活状态失败: {}", e)).await;
    }
    Ok("已重置为默认皮肤".to_string())
}
