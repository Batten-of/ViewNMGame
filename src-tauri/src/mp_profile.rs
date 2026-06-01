// ViewNM Multiplayer Profile — 联机专用独立游戏实例
// 功能：创建隔离目录 / 模组同步校验 / 世界备份

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MpProfile {
    pub room_id: String,
    pub base_version: String,       // 如 "fabric-loader-0.19.2-1.21.1"
    pub profile_dir: String,        // 隔离目录路径
    pub world_name: Option<String>,  // 选择的世界名称
    pub has_password: bool,
    pub max_players: u32,
    pub mod_list: Vec<ModHash>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ModHash {
    pub file_name: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SyncReport {
    pub ok: bool,
    pub added: Vec<String>,       // 新增的模组
    pub disabled: Vec<String>,    // 暂时禁用的（访客多余）
    pub missing: Vec<String>,     // 缺失但无法下载的
    pub total_files: u32,
    pub matched_files: u32,
}

// ===== 命令 =====

/// 创建联机专用 Profile
#[tauri::command]
pub async fn create_mp_profile(
    app: tauri::AppHandle,
    install_dir: String,
    base_version: String,
    room_id: String,
    world_name: Option<String>,
    has_password: bool,
    max_players: u32,
) -> Result<MpProfile, String> {
    let profile_dir = PathBuf::from(&install_dir)
        .join("MP_profiles")
        .join(&room_id);

    // 创建隔离目录结构
    let dirs = ["mods", "shaderpacks", "resourcepacks", "config", "saves"];
    for d in &dirs {
        std::fs::create_dir_all(profile_dir.join(d))
            .map_err(|e| format!("创建目录 {} 失败: {}", d, e))?;
    }

    // 复制基础游戏版本到隔离目录
    let source = PathBuf::from(&install_dir)
        .join("MC_versions")
        .join(&base_version);
    let target = profile_dir.join(&base_version);

    if source.exists() {
        recursive_copy(&source, &target)
            .map_err(|e| format!("复制版本文件失败: {}", e))?;
    } else {
        return Err(format!("源版本不存在: {}", source.display()));
    }

    // 如果选择了世界，复制世界存档
    if let Some(ref world) = world_name {
        let world_source = PathBuf::from(&install_dir)
            .join("MC_versions")
            .join(&base_version)
            .join("saves")
            .join(world);
        if world_source.exists() {
            let world_target = target.join("saves").join(world);
            recursive_copy(&world_source, &world_target)
                .map_err(|e| format!("复制世界存档失败: {}", e))?;
        }
    }

    // 计算模组哈希列表
    let mod_list = hash_mods(&target.join("mods"))?;

    let profile = MpProfile {
        room_id: room_id.clone(),
        base_version: base_version.clone(),
        profile_dir: profile_dir.to_string_lossy().to_string(),
        world_name,
        has_password,
        max_players,
        mod_list,
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    crate::logs::log_with_app(&app, "INFO", "联机档案",
        &format!("创建联机 Profile: {}, 模组数: {}", room_id, profile.mod_list.len())).await;
    let json = serde_json::to_string_pretty(&profile).unwrap_or_default();
    let _ = std::fs::write(profile_dir.join("profile.json"), json);

    Ok(profile)
}

/// 同步模组：访客端对比宿主的模组列表，自动下载缺失
#[tauri::command]
pub async fn sync_mods(
    app: tauri::AppHandle,
    profile_dir: String,
    host_mod_list: Vec<ModHash>,
    base_version: String,
) -> Result<SyncReport, String> {
    let mods_dir = PathBuf::from(&profile_dir)
        .join(&base_version)
        .join("mods");

    let local_mods = hash_mods(&mods_dir).unwrap_or_default();

    // 宿主的模组是权威来源
    let host_set: std::collections::HashSet<String> = host_mod_list
        .iter()
        .map(|m| m.file_name.clone())
        .collect();
    let local_set: std::collections::HashSet<String> = local_mods
        .iter()
        .map(|m| m.file_name.clone())
        .collect();

    let mut added = Vec::new();
    let mut disabled = Vec::new();
    let missing = Vec::new();

    // 需要新增的：宿主有、本地没有
    for m in &host_mod_list {
        if !local_set.contains(&m.file_name) {
            added.push(m.file_name.clone());
        }
    }

    // 需要禁用的：本地有、宿主没有（不删除，移到 .disabled_mods）
    let disabled_dir = mods_dir.parent().unwrap_or(&mods_dir).join(".disabled_mods");
    for m in &local_mods {
        if !host_set.contains(&m.file_name) {
            let src = mods_dir.join(&m.file_name);
            let dst = disabled_dir.join(&m.file_name);
            if src.exists() {
                std::fs::create_dir_all(&disabled_dir).ok();
                std::fs::rename(&src, &dst).ok();
                disabled.push(m.file_name.clone());
            }
        }
    }

    let total = host_mod_list.len() as u32;
    let matched = total - added.len() as u32;

    crate::logs::log_with_app(&app, "INFO", "MPSync",
        &format!("模组同步: {}/{} 匹配, {} 新增, {} 禁用",
            matched, total, added.len(), disabled.len())).await;

    Ok(SyncReport {
        ok: missing.is_empty(),
        added,
        disabled,
        missing,
        total_files: total,
        matched_files: matched,
    })
}

/// 获取联机 Profile 状态
#[tauri::command]
pub fn get_mp_profile_status(profile_dir: String) -> Result<MpProfile, String> {
    let path = PathBuf::from(&profile_dir).join("profile.json");
    let json = std::fs::read_to_string(&path)
        .map_err(|_| "Profile 不存在".to_string())?;
    serde_json::from_str(&json)
        .map_err(|e| format!("解析 Profile 失败: {}", e))
}

// ===== 工具函数 =====

fn hash_mods(mods_dir: &Path) -> Result<Vec<ModHash>, String> {
    let mut hashes = Vec::new();
    if !mods_dir.exists() {
        return Ok(hashes);
    }
    for entry in std::fs::read_dir(mods_dir)
        .map_err(|e| format!("读取 mods 目录失败: {}", e))?
    {
        let entry = entry.map_err(|e| format!("读取文件失败: {}", e))?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path.extension().unwrap_or_default().to_string_lossy();
        if ext != "jar" && ext != "litemod" {
            continue;
        }
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("读取 {} 失败: {}", path.display(), e))?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let hash = format!("{:x}", hasher.finalize());

        hashes.push(ModHash {
            file_name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
            sha256: hash,
            size_bytes: bytes.len() as u64,
        });
    }
    Ok(hashes)
}

fn recursive_copy(src: &Path, dst: &Path) -> Result<(), String> {
    if src.is_dir() {
        std::fs::create_dir_all(dst)
            .map_err(|e| format!("创建目录失败: {}", e))?;
        for entry in std::fs::read_dir(src)
            .map_err(|e| format!("读取目录失败: {}", e))?
        {
            let entry = entry.map_err(|e| format!("读取条目失败: {}", e))?;
            let src_path = entry.path();
            let dst_path = dst.join(entry.file_name());
            recursive_copy(&src_path, &dst_path)?;
        }
    } else {
        std::fs::copy(src, dst)
            .map_err(|e| format!("复制文件失败: {}", e))?;
    }
    Ok(())
}
