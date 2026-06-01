use std::path::PathBuf;
use tokio::io::AsyncWriteExt;

const MODRINTH_API: &str = "https://api.modrinth.com/v2";
const USER_AGENT: &str = "viewgame/1.0";

// ===== 返回给前端 =====

#[derive(serde::Serialize, Clone)]
pub struct ModSearchResult {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub slug: String,
    pub downloads_count: f64,
    pub latest_version: String,
    pub logo_url: String,
    pub author: String,
    pub category: String,
    pub categories_list: Vec<String>,
}

#[derive(serde::Serialize, Clone)]
pub struct ModSearchResponse {
    pub results: Vec<ModSearchResult>,
    pub total_count: i64,
    pub page: i32,
    pub page_size: i32,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct ModFileInfo {
    pub id: String,
    pub file_name: String,
    pub download_url: Option<String>,
    pub game_version: Vec<String>,
    pub file_size: i64,
    pub file_date: String,
}

#[derive(serde::Serialize, Clone)]
pub struct ProjectVersion {
    pub id: String,
    pub version_number: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub date_published: String,
    pub files: Vec<ModFileInfo>,
}

#[derive(serde::Serialize, Clone)]
pub struct DependencyInfo {
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub icon_url: String,
    pub slug: String,
    pub dependency_type: String,  // "required", "optional", "recommended", "incompatible"
}

#[derive(serde::Deserialize)]
struct MRDependencyResponse {
    projects: Vec<MRDependencyProject>,
}

#[derive(serde::Deserialize)]
struct MRDependencyProject {
    project_id: String,
    title: String,
    description: String,
    icon_url: Option<String>,
    slug: String,
    dependency_type: String,
}

// ===== Modrinth API 响应 =====

#[derive(serde::Deserialize)]
struct MRSearchResponse {
    hits: Vec<MRHit>,
    total_hits: i64,
    offset: i32,
    limit: i32,
}

#[derive(serde::Deserialize)]
struct MRHit {
    project_id: String,
    title: String,
    description: String,
    slug: String,
    categories: Vec<String>,
    versions: Vec<String>,
    downloads: i64,
    icon_url: Option<String>,
    author: String,
    date_modified: String,
}

#[derive(serde::Deserialize)]
struct MRVersion {
    id: String,
    name: String,
    version_number: String,
    game_versions: Vec<String>,
    loaders: Vec<String>,
    files: Vec<MRFile>,
    date_published: String,
}

#[derive(serde::Deserialize)]
struct MRFile {
    url: String,
    filename: String,
    size: i64,
    primary: bool,
}

// ===== 分类翻译（Modrinth 分类标签 → 中文） =====

fn translate_category(cat: &str) -> String {
    let translated: &str = match cat.to_lowercase().as_str() {
        "performance" | "optimization" => "性能优化",
        "shaders" => "光影",
        "technology" | "tech" => "科技",
        "magic" => "魔法",
        "adventure" | "rpg" => "冒险/RPG",
        "worldgen" | "world-generation" => "世界生成",
        "storage" => "存储",
        "food" => "食物",
        "decoration" | "cosmetic" => "装饰",
        "utility" => "实用功能",
        "armor" | "tools" | "equipment" => "装备工具",
        "mobs" | "creatures" | "entities" => "生物",
        "biomes" => "生物群系",
        "transportation" | "transport" => "交通",
        "redstone" => "红石",
        "minigame" | "minigames" => "小游戏",
        "challenge" => "挑战",
        "library" | "api" => "库/API",
        "cursed" => "恶搞",
        "datapack" | "data-packs" => "数据包",
        "locale" | "localization" | "translation" => "本地化",
        "fix" | "bug-fix" => "漏洞修复",
        "multiplayer" => "多人游戏",
        "skyblock" => "空岛",
        "pvp" => "PvP",
        "education" => "教育",
        "fabric" => "Fabric",
        "forge" => "Forge",
        "quilt" => "Quilt",
        "neoforge" | "neo-forge" => "NeoForge",
        "rift" => "Rift",
        "liteloader" => "LiteLoader",
        "modloaders" | "modloader" => "模组加载器",
        _ => "",
    };

    if !translated.is_empty() {
        return translated.to_string();
    }

    // 默认：首字母大写原单词
    let mut c = cat.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}

fn is_loader(cat: &str) -> bool {
    matches!(
        cat.to_lowercase().as_str(),
        "fabric" | "forge" | "quilt" | "neoforge" | "neo-forge" | "rift" | "liteloader"
    )
}

// ===== 命令 =====

#[tauri::command]
pub async fn search_mods(
    search_filter: Option<String>,
    game_version: Option<String>,
    category_slug: Option<String>,
    project_type: Option<String>,
    category_slugs: Option<Vec<String>>,
    offset: Option<i32>,
    sort: Option<String>,
    loader_slugs: Option<Vec<String>>,
) -> Result<ModSearchResponse, String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    let query = search_filter.unwrap_or_default();
    let off = offset.unwrap_or(0).max(0);
    let limit = 100;

    // 构建 facets（每个内层数组是 OR 组，外层是 AND 关系）
    let mut and_groups: Vec<Vec<String>> = Vec::new();

    // project_type 作为单独的 AND 组
    if let Some(ref pt) = project_type {
        if !pt.is_empty() {
            and_groups.push(vec![format!("project_type:{}", pt)]);
        }
    }

    // game_version 作为单独的 AND 组
    if let Some(ref gv) = game_version {
        and_groups.push(vec![format!("versions:{}", gv)]);
    }

    // 多选功能分类（OR 组）：category_slugs 优先，兼容旧 category_slug
    let cats: Vec<String> = if let Some(ref slugs) = category_slugs {
        slugs.iter().filter(|s| !s.is_empty()).cloned().collect()
    } else if let Some(ref cat) = category_slug {
        if !cat.is_empty() { vec![cat.clone()] } else { vec![] }
    } else { vec![] };

    if !cats.is_empty() {
        let cat_facets: Vec<String> = cats.iter().map(|c| format!("categories:{}", c)).collect();
        and_groups.push(cat_facets);
    }

    // loader 作为单独的 OR 组（与分类是 AND 关系）
    if let Some(ref loaders) = loader_slugs {
        let lds: Vec<String> = loaders.iter().filter(|s| !s.is_empty()).map(|l| format!("categories:{}", l)).collect();
        if !lds.is_empty() {
            and_groups.push(lds);
        }
    }

    let mut params: Vec<(&str, String)> = vec![
        ("query", query),
        ("offset", off.to_string()),
        ("limit", limit.to_string()),
        ("index", sort.unwrap_or_else(|| "downloads".to_string())),
    ];

    if !and_groups.is_empty() {
        let facets_json = serde_json::to_string(&and_groups).unwrap_or_default();
        params.push(("facets", facets_json));
    }

    let url = format!("{}/search", MODRINTH_API);
    eprintln!("[ViewNM] Modrinth 请求 offset={} limit={} facets={:?}", off, limit, and_groups);

    let resp = client
        .get(&url)
        .header("User-Agent", USER_AGENT)
        .query(&params)
        .send()
        .await
        .map_err(|e| format!("搜索失败: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("API 错误: HTTP {} - {}", status, body));
    }

    let text = resp.text().await.map_err(|e| format!("读取响应失败: {}", e))?;
    let body: MRSearchResponse = serde_json::from_str(&text)
        .map_err(|e| format!("JSON 解析失败: {}", e))?;

    let results: Vec<ModSearchResult> = body.hits.into_iter().map(|h| {
        let all_cats: Vec<String> = h.categories.iter().map(|c| translate_category(c)).collect();
        let display_cats: Vec<String> = h.categories.iter().filter(|c| !is_loader(c)).map(|c| translate_category(c)).collect();
        let latest_ver = h.versions.last().cloned().unwrap_or_default();

        ModSearchResult {
            id: h.project_id,
            name: h.title,
            summary: h.description,
            slug: h.slug,
            downloads_count: h.downloads as f64,
            latest_version: latest_ver,
            logo_url: h.icon_url.unwrap_or_default(),
            author: h.author,
            category: display_cats.first().cloned().unwrap_or_default(),
            categories_list: all_cats,
        }
    }).collect();

    Ok(ModSearchResponse {
        total_count: body.total_hits,
        page: (off / 100) + 1,
        page_size: limit,
        results,
    })
}

#[tauri::command]
pub async fn install_mod(
    app: tauri::AppHandle,
    mod_id: String,
    game_version_str: Option<String>,
    version_dir: String,
    loader: Option<String>,
) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    crate::logs::log_with_app(&app, "INFO", "Mods", &format!("开始安装模组 {} (loader={:?})", mod_id, loader)).await;

    let url = format!("{}/project/{}/version", MODRINTH_API, mod_id);
    let resp = client
        .get(&url)
        .header("User-Agent", USER_AGENT)
        .send()
        .await
        .map_err(|e| format!("获取版本列表失败: {}", e))?;

    let versions: Vec<MRVersion> = resp
        .json()
        .await
        .map_err(|e| format!("解析版本列表失败: {}", e))?;

    let target = if let Some(ref gv) = game_version_str {
        // 优先匹配 game_version + loader，其次只匹配 game_version
        if let Some(ref ld) = loader {
            versions.iter()
                .find(|v| v.game_versions.contains(gv) && v.loaders.iter().any(|l| l.eq_ignore_ascii_case(ld)))
                .or_else(|| versions.iter().find(|v| v.game_versions.contains(gv)))
        } else {
            versions.iter().find(|v| v.game_versions.contains(gv))
        }
    } else if let Some(ref ld) = loader {
        versions.iter()
            .find(|v| v.loaders.iter().any(|l| l.eq_ignore_ascii_case(ld)))
            .or_else(|| versions.first())
    } else {
        versions.first()
    };

    let version = target.ok_or_else(|| "未找到匹配的版本".to_string())?;
    let file = version.files.iter().find(|f| f.primary).or_else(|| version.files.first())
        .ok_or_else(|| "该版本没有可用文件".to_string())?;

    let mods_dir = PathBuf::from(&version_dir).join("mods");
    tokio::fs::create_dir_all(&mods_dir)
        .await
        .map_err(|e| format!("创建 mods 目录失败: {}", e))?;

    let dest = mods_dir.join(&file.filename);

    let total_size = download_with_progress(&app, &client, &file.url, &dest, &mod_id, &file.filename).await?;

    crate::logs::log_with_app(&app, "INFO", "Mods", &format!("模组 {} 安装完成: {}", mod_id, file.filename)).await;

    Ok(format!(
        "模组下载完成: {} ({:.1} MB)",
        file.filename,
        total_size as f64 / 1048576.0
    ))
}

#[tauri::command]
pub async fn get_mod_files(
    mod_id: String,
) -> Result<Vec<ModFileInfo>, String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    let url = format!("{}/project/{}/version", MODRINTH_API, mod_id);
    let resp = client
        .get(&url)
        .header("User-Agent", USER_AGENT)
        .send()
        .await
        .map_err(|e| format!("获取版本列表失败: {}", e))?;

    let versions: Vec<MRVersion> = resp
        .json()
        .await
        .map_err(|e| format!("解析版本列表失败: {}", e))?;

    let files: Vec<ModFileInfo> = versions
        .into_iter()
        .flat_map(|v| {
            v.files.into_iter().map(move |f| ModFileInfo {
                id: v.id.clone(),
                file_name: f.filename,
                download_url: Some(f.url),
                game_version: v.game_versions.clone(),
                file_size: f.size,
                file_date: v.date_published.clone(),
            })
        })
        .collect();

    Ok(files)
}

#[tauri::command]
pub async fn get_project_versions(
    mod_id: String,
) -> Result<Vec<ProjectVersion>, String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    let url = format!("{}/project/{}/version", MODRINTH_API, mod_id);
    let resp = client
        .get(&url)
        .header("User-Agent", USER_AGENT)
        .send()
        .await
        .map_err(|e| format!("获取版本列表失败: {}", e))?;

    let versions: Vec<MRVersion> = resp
        .json()
        .await
        .map_err(|e| format!("解析版本列表失败: {}", e))?;

    let result: Vec<ProjectVersion> = versions
        .into_iter()
        .map(|v| {
            let files: Vec<ModFileInfo> = v.files.into_iter().map(|f| ModFileInfo {
                id: v.id.clone(),
                file_name: f.filename,
                download_url: Some(f.url),
                game_version: v.game_versions.clone(),
                file_size: f.size,
                file_date: v.date_published.clone(),
            }).collect();
            ProjectVersion {
                id: v.id,
                version_number: v.version_number,
                game_versions: v.game_versions,
                loaders: v.loaders,
                date_published: v.date_published,
                files,
            }
        })
        .collect();

    Ok(result)
}

#[tauri::command]
pub async fn get_project_dependencies(
    mod_id: String,
) -> Result<Vec<DependencyInfo>, String> {
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    let url = format!("{}/project/{}/dependencies", MODRINTH_API, mod_id);
    let resp = client
        .get(&url)
        .header("User-Agent", USER_AGENT)
        .send()
        .await
        .map_err(|e| format!("获取依赖列表失败: {}", e))?;

    if !resp.status().is_success() {
        return Ok(Vec::new());
    }

    let raw_text = resp.text().await.unwrap_or_default();
    let body: MRDependencyResponse = serde_json::from_str(&raw_text)
        .map_err(|e| format!("解析依赖列表失败: {} | 原始响应前200字符: {}", e, &raw_text[..raw_text.len().min(200)]))?;

    let deps: Vec<DependencyInfo> = body.projects.into_iter()
        .filter(|p| p.dependency_type == "required" || p.dependency_type == "recommended" || p.dependency_type == "optional")
        .map(|p| DependencyInfo {
            project_id: p.project_id,
            title: p.title,
            description: p.description,
            icon_url: p.icon_url.unwrap_or_default(),
            slug: p.slug,
            dependency_type: p.dependency_type,
        })
        .collect();

    Ok(deps)
}

#[tauri::command]
pub async fn install_file(
    app: tauri::AppHandle,
    url: String,
    file_name: String,
    version_dir: String,
    sub_dir: String,
) -> Result<String, String> {
    let _safe = crate::utils::validate_path(std::path::Path::new(&version_dir), &sub_dir)?;
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    let target_dir = PathBuf::from(&version_dir).join(&sub_dir);
    tokio::fs::create_dir_all(&target_dir).await
        .map_err(|e| format!("创建目录失败: {}", e))?;

    let dest = target_dir.join(&file_name);
    let total_size = download_with_progress(&app, &client, &url, &dest, &file_name, &file_name).await?;

    crate::logs::log_with_app(&app, "INFO", "Mods",
        &format!("安装完成: {} ({:.1} MB)", file_name, total_size as f64 / 1048576.0)).await;
    Ok(format!("安装完成: {} ({:.1} MB)", file_name, total_size as f64 / 1048576.0))
}

// ===== 通用：安装文件到指定子目录（mods / shaderpacks / resourcepacks） =====

#[tauri::command]
pub async fn install_to_directory(
    app: tauri::AppHandle,
    mod_id: String,
    game_version_str: Option<String>,
    version_dir: String,
    sub_dir: String,
    loader: Option<String>,
) -> Result<String, String> {
    crate::utils::validate_path(std::path::Path::new(&version_dir), &sub_dir)?;
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    crate::logs::log_with_app(&app, "INFO", "Mods", &format!("安装 {} 到 {}/ (loader={:?})", mod_id, sub_dir, loader)).await;

    let url = format!("{}/project/{}/version", MODRINTH_API, mod_id);
    let resp = client.get(&url).header("User-Agent", USER_AGENT).send().await
        .map_err(|e| format!("获取版本列表失败: {}", e))?;
    let versions: Vec<MRVersion> = resp.json().await
        .map_err(|e| format!("解析版本列表失败: {}", e))?;

    let target = if let Some(ref gv) = game_version_str {
        if let Some(ref ld) = loader {
            versions.iter()
                .find(|v| v.game_versions.contains(gv) && v.loaders.iter().any(|l| l.eq_ignore_ascii_case(ld)))
                .or_else(|| versions.iter().find(|v| v.game_versions.contains(gv)))
        } else {
            versions.iter().find(|v| v.game_versions.contains(gv))
        }
    } else if let Some(ref ld) = loader {
        versions.iter()
            .find(|v| v.loaders.iter().any(|l| l.eq_ignore_ascii_case(ld)))
            .or_else(|| versions.first())
    } else { versions.first() };

    let version = target.ok_or_else(|| "未找到匹配的版本".to_string())?;
    let file = version.files.iter().find(|f| f.primary).or_else(|| version.files.first())
        .ok_or_else(|| "该版本没有可用文件".to_string())?;

    let target_dir = PathBuf::from(&version_dir).join(&sub_dir);
    tokio::fs::create_dir_all(&target_dir).await
        .map_err(|e| format!("创建目录失败: {}", e))?;

    let dest = target_dir.join(&file.filename);

    let total_size = download_with_progress(&app, &client, &file.url, &dest, &mod_id, &file.filename).await?;

    crate::logs::log_with_app(&app, "INFO", "Mods", &format!("文件安装完成: {} ({:.1} MB)", file.filename, total_size as f64 / 1048576.0)).await;
    Ok(format!("安装完成: {} ({:.1} MB)", file.filename, total_size as f64 / 1048576.0))
}

/// 流式下载文件并发送进度事件，返回文件总大小
async fn download_with_progress(
    app: &tauri::AppHandle,
    client: &reqwest::Client,
    url: &str,
    dest: &PathBuf,
    event_id: &str,
    file_name: &str,
) -> Result<u64, String> {
    use tauri::Emitter;
    use futures::StreamExt;

    let response = client.get(url)
        .header("User-Agent", USER_AGENT)
        .send()
        .await
        .map_err(|e| format!("下载文件失败: {}", e))?;

    let total_size = response.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut stream = response.bytes_stream();
    let mut file = tokio::fs::File::create(dest)
        .await
        .map_err(|e| format!("创建文件失败: {}", e))?;

    let start = std::time::Instant::now();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("读取数据流失败: {}", e))?;
        use tokio::io::AsyncWriteExt;
        file.write_all(&chunk).await.map_err(|e| format!("写入文件失败: {}", e))?;
        downloaded += chunk.len() as u64;
        let elapsed = start.elapsed().as_secs_f64();
        let speed = if elapsed > 0.0 { downloaded as f64 / elapsed } else { 0.0 };
        let _ = app.emit("mod-install-progress", serde_json::json!({
            "id": event_id,
            "file_name": file_name,
            "total_bytes": total_size,
            "downloaded_bytes": downloaded,
            "speed": speed,
        }));
    }
    file.flush().await.ok();
    Ok(total_size)
}

#[tauri::command]
pub async fn open_folder(path: String) -> Result<(), String> {
    let p = std::path::PathBuf::from(&path);
    if std::fs::canonicalize(&p).is_err() { return Err("路径无效".into()); }
    let dir = if p.is_dir() { p.clone() } else { p.parent().map(|d| d.to_path_buf()).unwrap_or(p.clone()) };
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(dir.to_string_lossy().as_ref())
            .spawn()
            .map_err(|e| format!("打开文件夹失败: {}", e))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(dir.to_string_lossy().as_ref())
            .spawn()
            .map_err(|e| format!("打开文件夹失败: {}", e))?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(dir.to_string_lossy().as_ref())
            .spawn()
            .map_err(|e| format!("打开文件夹失败: {}", e))?;
    }
    Ok(())
}

#[derive(serde::Serialize)]
pub struct InstalledFile {
    pub file_name: String,
    pub file_path: String,
    pub file_size: i64,
    pub disabled: bool,
}

#[tauri::command]
pub async fn get_installed_files(version_dir: String, sub_dir: String) -> Result<Vec<InstalledFile>, String> {
    crate::utils::validate_path(std::path::Path::new(&version_dir), &sub_dir)?;
    let dir = PathBuf::from(&version_dir).join(&sub_dir);
    if !dir.exists() { return Ok(Vec::new()); }

    let mut files = Vec::new();
    let mut rd = tokio::fs::read_dir(&dir).await
        .map_err(|e| format!("读取目录失败: {}", e))?;

    while let Ok(Some(entry)) = rd.next_entry().await {
        let path = entry.path();
        let fname = entry.file_name().to_string_lossy().to_string();
        if fname == "." || fname == ".." { continue; }
        let disabled = fname.ends_with(".disabled");
        let file_size = tokio::fs::metadata(&path).await.map(|m| m.len() as i64).unwrap_or(0);
        files.push(InstalledFile { file_name: fname, file_path: path.to_string_lossy().to_string(), file_size, disabled });
    }
    Ok(files)
}

#[derive(serde::Serialize)]
pub struct InstalledMod {
    pub file_name: String,
    pub file_path: String,
    pub file_size: i64,
    pub mod_name: String,
    pub mod_version: String,
    pub disabled: bool,
}

#[tauri::command]
pub async fn get_installed_mods(version_dir: String) -> Result<Vec<InstalledMod>, String> {
    let mods_path = PathBuf::from(&version_dir).join("mods");
    if !mods_path.exists() {
        return Ok(Vec::new());
    }

    let mut mods = Vec::new();
    let mut rd = tokio::fs::read_dir(&mods_path)
        .await
        .map_err(|e| format!("读取 mods 目录失败: {}", e))?;

    while let Ok(Some(entry)) = rd.next_entry().await {
        let path = entry.path();
        let fname = entry.file_name().to_string_lossy().to_string();

        // 检查是否被禁用
        let disabled = fname.ends_with(".disabled");

        // 只处理 .jar 和 .jar.disabled
        let is_jar = fname.ends_with(".jar") || fname.ends_with(".jar.disabled");

        if !is_jar {
            continue;
        }

        let file_size = tokio::fs::metadata(&path).await.map(|m| m.len() as i64).unwrap_or(0);

        // 尝试从 jar 中读取模组元数据
        let (mod_name, mod_version) = read_jar_metadata(&path).await;

        let display_name = if mod_name.is_empty() { fname.trim_end_matches(".disabled").trim_end_matches(".jar").to_string() } else { mod_name };
        mods.push(InstalledMod {
            file_name: fname.clone(),
            file_path: path.to_string_lossy().to_string(),
            file_size,
            mod_name: display_name,
            mod_version: if mod_version.is_empty() { "-".to_string() } else { mod_version },
            disabled,
        });
    }

    Ok(mods)
}

#[tauri::command]
pub async fn toggle_mod(_app: tauri::AppHandle, file_path: String, enable: bool) -> Result<String, String> {
    let path = PathBuf::from(&file_path);
    if !path.starts_with(std::env::var("APPDATA").unwrap_or_default()) { return Err("路径越界".into()); }
    if !path.exists() {
        return Err("文件不存在".to_string());
    }

    if enable {
        // 移除 .disabled 后缀
        let new_path = file_path.strip_suffix(".disabled")
            .ok_or("文件不是禁用状态")?;
        tokio::fs::rename(&path, new_path)
            .await
            .map_err(|e| format!("重命名失败: {}", e))?;
        Ok(format!("已启用: {}", std::path::Path::new(new_path).file_name().unwrap_or_default().to_string_lossy()))
    } else {
        // 添加 .disabled 后缀
        let new_path = format!("{}.disabled", file_path);
        tokio::fs::rename(&path, &new_path)
            .await
            .map_err(|e| format!("重命名失败: {}", e))?;
        Ok(format!("已禁用: {}", std::path::Path::new(&new_path).file_name().unwrap_or_default().to_string_lossy()))
    }
}

#[tauri::command]
pub async fn delete_mod(app: tauri::AppHandle, file_path: String) -> Result<String, String> {
    let path = PathBuf::from(&file_path);
    if !path.starts_with(std::env::var("APPDATA").unwrap_or_default()) { return Err("路径越界".into()); }
    let fname = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    crate::logs::log_with_app(&app, "INFO", "模组管理", &format!("删除文件: {}", fname)).await;
    if !path.exists() { return Err("文件不存在".to_string()); }
    tokio::fs::remove_file(&path)
        .await
        .map_err(|e| format!("删除失败: {}", e))?;
    Ok(format!("已删除: {}", fname))
}

/// 从 jar 中读取模组元数据（fabric.mod.json 或 META-INF/mods.toml）
async fn read_jar_metadata(path: &PathBuf) -> (String, String) {
    let data = match tokio::fs::read(path).await {
        Ok(d) => d,
        Err(_) => return (String::new(), String::new()),
    };

    // 在线程池中解析 zip（避免阻塞 tokio runtime）
    match tokio::task::spawn_blocking(move || {
        let cursor = std::io::Cursor::new(&data);
        let mut archive = match zip::ZipArchive::new(cursor) {
            Ok(a) => a,
            Err(_) => return (String::new(), String::new()),
        };

        // 优先查找 fabric.mod.json
        if let Ok(mut file) = archive.by_name("fabric.mod.json") {
            let mut content = String::new();
            if std::io::Read::read_to_string(&mut file, &mut content).is_ok() {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                    let name = json.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let version = json.get("version").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    if !name.is_empty() { return (name, version); }
                }
            }
        }

        // 其次查找 META-INF/mods.toml (Forge)
        if let Ok(mut file) = archive.by_name("META-INF/mods.toml") {
            let mut content = String::new();
            if std::io::Read::read_to_string(&mut file, &mut content).is_ok() {
                let display_name = content.lines()
                    .find(|l| l.starts_with("displayName"))
                    .and_then(|l| l.split('=').nth(1))
                    .map(|s| s.trim().trim_matches('"').to_string())
                    .unwrap_or_default();
                let version = content.lines()
                    .find(|l| l.starts_with("version"))
                    .and_then(|l| l.split('=').nth(1))
                    .map(|s| s.trim().trim_matches('"').to_string())
                    .unwrap_or_default();
                if !display_name.is_empty() { return (display_name, version); }
            }
        }

        // 查找 META-INF/neoforge.mods.toml (NeoForge)
        if let Ok(mut file) = archive.by_name("META-INF/neoforge.mods.toml") {
            let mut content = String::new();
            if std::io::Read::read_to_string(&mut file, &mut content).is_ok() {
                let display_name = content.lines()
                    .find(|l| l.starts_with("displayName"))
                    .and_then(|l| l.split('=').nth(1))
                    .map(|s| s.trim().trim_matches('"').to_string())
                    .unwrap_or_default();
                if !display_name.is_empty() { return (display_name, String::new()); }
            }
        }

        (String::new(), String::new())
    }).await {
        Ok(result) => result,
        Err(_) => (String::new(), String::new()),
    }
}
