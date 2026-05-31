use std::collections::HashSet;

const MODRINTH_API: &str = "https://api.modrinth.com/v2";
const UA: &str = "viewgame/1.0";

// ===== 返回给前端的推荐条目 =====

#[derive(serde::Serialize, Clone)]
pub struct RecommendationItem {
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub icon_url: String,
    pub slug: String,
    pub reason: String,
    pub is_required: bool,
}

// ===== Modrinth API 响应 =====

#[derive(serde::Deserialize)]
struct MRProject {
    id: String,
    title: String,
    description: String,
    icon_url: Option<String>,
    slug: Option<String>,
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

#[derive(serde::Deserialize)]
struct MRDependencyResponse {
    projects: Vec<MRDependencyProject>,
}

// ===== GPU 档次 =====

#[derive(PartialEq, Clone, Copy)]
pub enum GpuTier {
    Low,
    Mid,
    High,
}

pub fn classify_gpu_tier(name: &str) -> GpuTier {
    let n = name.to_lowercase();

    let low_patterns = [
        "intel hd", "intel uhd", "radeon graphics", "radeon vega",
        "radeon r5", "radeon r7", "radeon rx vega",
        "gt 1030", "gt 710", "gt 730", "gt 610", "gt 620", "gt 630",
        "gt 520", "gt 430", "geforce 610m", "geforce 710m",
        "geforce 820m", "geforce 920m",
        "hd graphics", "uhd graphics",
    ];
    if low_patterns.iter().any(|p| n.contains(p)) {
        return GpuTier::Low;
    }

    // MX series (laptop discrete, low-to-mid)
    if n.contains("mx") {
        let after: String = n.chars().skip_while(|c| *c != 'x').collect();
        let num: i32 = after.chars().skip(1).take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(999);
        if num <= 350 {
            return GpuTier::Low;
        } else if num <= 570 {
            return GpuTier::Mid;
        }
    }

    let high_patterns = [
        "rtx", "rx 6", "rx 7", "rx 9",
        "arc a", "quadro rtx", "geforce rtx",
        "radeon rx 66", "radeon rx 67", "radeon rx 68", "radeon rx 69",
        "radeon rx 76", "radeon rx 77", "radeon rx 78", "radeon rx 79",
        "radeon rx 90",
    ];
    if high_patterns.iter().any(|p| n.contains(p)) {
        return GpuTier::High;
    }

    // GTX 16xx and newer = mid at least
    if n.contains("gtx 16") || n.contains("gtx 10") || n.contains("rx 5") || n.contains("rx 4") {
        return GpuTier::Mid;
    }

    GpuTier::Mid
}

// ===== 规则引擎 =====

struct RuleContext {
    installed_type: String,
    installed_mod_id: String,
    installed_slug: String,
    loader: Option<String>,
    gpu_tier: GpuTier,
    memory_total_mb: u64,
    cpu_cores: u32,
    game_version: Option<String>,
    already_set: HashSet<String>,
}

struct Rule {
    trigger: fn(&RuleContext) -> Option<Vec<(&'static str, String, bool)>>,
    // returns Some(vec of (modrinth_slug, chinese_reason, is_required)) if triggered
}

fn shader_rules(ctx: &RuleContext) -> Option<Vec<(&'static str, String, bool)>> {
    if ctx.installed_type != "shader" {
        return None;
    }
    let mut out = Vec::new();
    // Iris 是 Fabric 模组 → 安装光影时 loader="iris" 等同 Fabric 环境
    let is_fabric = ctx.loader.as_deref() == Some("fabric") || ctx.loader.as_deref() == Some("iris");
    let is_forge = ctx.loader.as_deref() == Some("forge");

    if is_fabric && !ctx.already_set.contains("iris") {
        out.push(("iris", "光影需要 Iris 模组才能加载运行".to_string(), true));
    }
    if is_forge && !ctx.already_set.contains("oculus") {
        out.push(("oculus", "光影需要 Oculus 模组才能加载运行".to_string(), true));
    }
    if is_fabric && !ctx.already_set.contains("sodium") {
        out.push(("sodium", "提升渲染性能，让光影运行更流畅".to_string(), false));
    }
    if is_forge && !ctx.already_set.contains("embeddium") {
        out.push(("embeddium", "Forge 端的渲染优化，提升光影流畅度".to_string(), false));
    }
    if out.is_empty() { None } else { Some(out) }
}

fn low_gpu_rules(ctx: &RuleContext) -> Option<Vec<(&'static str, String, bool)>> {
    if ctx.gpu_tier != GpuTier::Low {
        return None;
    }
    let mut out = Vec::new();
    let is_fabric = ctx.loader.as_deref() == Some("fabric");

    if is_fabric && !ctx.already_set.contains("sodium") {
        out.push(("sodium", "适配低性能显卡的渲染优化模组".to_string(), false));
    }
    if is_fabric && !ctx.already_set.contains("lithium") {
        out.push(("lithium", "优化游戏服务端逻辑，降低 CPU 占用".to_string(), false));
    }
    if !ctx.already_set.contains("immediatelyfast") {
        out.push(("immediatelyfast", "降低渲染延迟，稳定帧率".to_string(), false));
    }
    if is_fabric && !ctx.already_set.contains("ferritecore") {
        out.push(("ferritecore", "减少内存占用，让低配电脑运行更流畅".to_string(), false));
    }
    if !ctx.already_set.contains("modernfix") {
        out.push(("modernfix", "综合性能优化，加快加载速度".to_string(), false));
    }
    if out.is_empty() { None } else { Some(out) }
}

fn low_ram_rules(ctx: &RuleContext) -> Option<Vec<(&'static str, String, bool)>> {
    if ctx.memory_total_mb >= 8192 {
        return None;
    }
    let mut out = Vec::new();
    let is_fabric = ctx.loader.as_deref() == Some("fabric");
    let ram_gb = ctx.memory_total_mb / 1024;

    if is_fabric && !ctx.already_set.contains("ferritecore") {
        out.push(("ferritecore", format!("内存优化（您仅有 {}GB 内存）", ram_gb), false));
    }
    if is_fabric && !ctx.already_set.contains("lithium") {
        out.push(("lithium", "优化游戏逻辑，降低内存压力".to_string(), false));
    }
    if !ctx.already_set.contains("modernfix") {
        out.push(("modernfix", "综合优化，减少内存和加载时间".to_string(), false));
    }
    if out.is_empty() { None } else { Some(out) }
}

fn general_optimization_rules(ctx: &RuleContext) -> Option<Vec<(&'static str, String, bool)>> {
    // 所有内容类型都推荐性能优化，不限制类型
    let mut out = Vec::new();
    let is_fabric = ctx.loader.as_deref() == Some("fabric") || ctx.loader.as_deref() == Some("iris");

    if is_fabric && ctx.gpu_tier != GpuTier::High && !ctx.already_set.contains("sodium") {
        out.push(("sodium", "显著提升 FPS，核心渲染优化".to_string(), false));
    }
    if is_fabric && ctx.cpu_cores >= 4 && !ctx.already_set.contains("lithium") {
        out.push(("lithium", "优化服务端逻辑性能".to_string(), false));
    }
    if !ctx.already_set.contains("immediatelyfast") {
        out.push(("immediatelyfast", "降低渲染延迟，稳定帧率".to_string(), false));
    }
    if !ctx.already_set.contains("entityculling") {
        out.push(("entityculling", "跳过不可见实体渲染，提升帧率".to_string(), false));
    }
    if !ctx.already_set.contains("modernfix") {
        out.push(("modernfix", "综合性能优化，加快加载速度".to_string(), false));
    }
    if out.is_empty() { None } else { Some(out) }
}

fn resourcepack_rules(ctx: &RuleContext) -> Option<Vec<(&'static str, String, bool)>> {
    if ctx.installed_type != "resourcepack" {
        return None;
    }
    let mut out = Vec::new();
    let is_fabric = ctx.loader.as_deref() == Some("fabric");

    if is_fabric && !ctx.already_set.contains("continuity") {
        out.push(("continuity", "让资源包获得连接纹理效果".to_string(), false));
    }
    if is_fabric && !ctx.already_set.contains("entity_texture_features") {
        out.push(("entity_texture_features", "支持随机/发光实体纹理特性".to_string(), false));
    }
    if is_fabric && !ctx.already_set.contains("cit-resewn") {
        out.push(("cit-resewn", "支持自定义物品纹理（CIT）".to_string(), false));
    }
    if out.is_empty() { None } else { Some(out) }
}

// ===== 公开命令 =====

#[tauri::command]
pub async fn get_recommendations(
    app: tauri::AppHandle,
    installed_type: String,
    installed_mod_id: String,
    loader: Option<String>,
    game_version: Option<String>,
) -> Result<Vec<RecommendationItem>, String> {
    // 1. 获取系统信息
    let (ram_mb, _gpu) = tokio::task::spawn_blocking(crate::settings::detect_hardware_sync)
        .await
        .unwrap_or((8192, "Unknown".into()));
    let gpu_tier = classify_gpu_tier(&_gpu);

    // 2. 查 Modrinth 声明的依赖
    let declared_deps = fetch_project_dependencies(&installed_mod_id).await;
    let installed_slug = fetch_project_slug(&installed_mod_id).await;

    // 3. 构建规则上下文
    let already_set: HashSet<String> = declared_deps.iter().map(|d| d.0.clone()).collect();
    let ctx = RuleContext {
        installed_type: installed_type.clone(),
        installed_mod_id,
        installed_slug,
        loader: loader.clone(),
        gpu_tier,
        memory_total_mb: ram_mb,
        cpu_cores: num_cpus::get() as u32,
        game_version,
        already_set,
    };

    // 4. 运行规则表
    let rules: &[Rule] = &[
        Rule { trigger: shader_rules },
        Rule { trigger: low_gpu_rules },
        Rule { trigger: low_ram_rules },
        Rule { trigger: general_optimization_rules },
        Rule { trigger: resourcepack_rules },
    ];

    let mut recommendations: Vec<(String, String, bool)> = declared_deps; // (slug, reason, is_required)

    for rule in rules {
        if let Some(items) = (rule.trigger)(&ctx) {
            for (slug, reason, required) in items {
                if !ctx.already_set.contains(slug) && !recommendations.iter().any(|r| r.0 == slug) {
                    recommendations.push((slug.to_string(), reason.to_string(), required));
                }
            }
        }
    }

    // 限制最多 6 条推荐
    recommendations.truncate(6);

    if recommendations.is_empty() {
        return Ok(Vec::new());
    }

    // 5. 批量获取项目元数据
    let slugs: Vec<&str> = recommendations.iter().map(|r| r.0.as_str()).collect();
    let metadata = fetch_projects_bulk(&slugs).await;

    // 6. 组装返回
    let items: Vec<RecommendationItem> = recommendations
        .into_iter()
        .filter_map(|(slug, reason, is_required)| {
            let meta = metadata.iter().find(|m| {
                m.slug.as_deref() == Some(&slug) || m.id == slug
            });
            Some(RecommendationItem {
                project_id: meta.map(|m| m.id.clone()).unwrap_or_else(|| slug.clone()),
                title: meta.map(|m| m.title.clone()).unwrap_or_else(|| slug.clone()),
                description: reason.clone(),
                icon_url: meta.and_then(|m| m.icon_url.clone()).unwrap_or_default(),
                slug,
                reason,
                is_required,
            })
        })
        .collect();

    crate::logs::log_with_app(&app, "INFO", "Recommend",
        &format!("为 {} 类型生成 {} 条推荐", installed_type, items.len())).await;

    Ok(items)
}

// ===== Modrinth API 辅助 =====

async fn fetch_project_dependencies(mod_id: &str) -> Vec<(String, String, bool)> {
    let client = match reqwest::Client::builder().user_agent(UA).build() {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let url = format!("{}/project/{}/dependencies", MODRINTH_API, mod_id);
    let resp = match client.get(&url).header("User-Agent", UA).send().await {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };
    if !resp.status().is_success() {
        return Vec::new();
    }
    let body: MRDependencyResponse = match resp.json().await {
        Ok(b) => b,
        Err(_) => return Vec::new(),
    };
    body.projects
        .into_iter()
        .filter(|p| p.dependency_type == "required" || p.dependency_type == "recommended")
        .map(|p| (p.slug, p.description, p.dependency_type == "required"))
        .collect()
}

async fn fetch_project_slug(mod_id: &str) -> String {
    let client = match reqwest::Client::builder().user_agent(UA).build() {
        Ok(c) => c,
        Err(_) => return String::new(),
    };
    let url = format!("{}/project/{}", MODRINTH_API, mod_id);
    if let Ok(resp) = client.get(&url).header("User-Agent", UA).send().await {
        if let Ok(json) = resp.json::<serde_json::Value>().await {
            return json.get("slug").and_then(|s| s.as_str()).unwrap_or("").to_string();
        }
    }
    String::new()
}

async fn fetch_projects_bulk(slugs: &[&str]) -> Vec<MRProject> {
    if slugs.is_empty() {
        return Vec::new();
    }
    let client = match reqwest::Client::builder().user_agent(UA).build() {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let ids: String = slugs.iter().map(|s| format!("\"{}\"", s)).collect::<Vec<_>>().join(",");
    let url = format!("{}/projects?ids=[{}]", MODRINTH_API, ids);
    match client.get(&url).header("User-Agent", UA).send().await {
        Ok(resp) => {
            if resp.status().is_success() {
                resp.json::<Vec<MRProject>>().await.unwrap_or_default()
            } else {
                Vec::new()
            }
        }
        Err(_) => Vec::new(),
    }
}
