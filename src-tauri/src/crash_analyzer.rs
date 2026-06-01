// ViewNM 崩溃分析引擎
// 自动解析 Fabric/Forge 兼容性错误，生成一键修复方案
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CrashAnalysis {
    pub error_type: String,           // "incompatible_mods" | "missing_dependency" | "outdated_loader" | etc
    pub summary: String,              // 人类可读摘要
    pub suggestions: Vec<FixSuggestion>,
    pub conflicts: Vec<ModConflict>,
    pub raw_error_block: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FixSuggestion {
    pub action: String,               // "install" | "replace" | "remove" | "update_loader" | "switch_java"
    pub mod_name: String,             // 模组名
    pub mod_id: Option<String>,       // Modrinth slug
    pub target_version: Option<String>, // 目标版本
    pub current_version: Option<String>,
    pub reason: String,               // 修复原因
    pub auto_fixable: bool,           // 是否支持一键修复
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ModConflict {
    pub mod_a: String,
    pub mod_b: String,
    pub description: String,
}

#[tauri::command]
pub fn analyze_crash_log(version_dir: String) -> Result<CrashAnalysis, String> {
    let log_path = std::path::PathBuf::from(&version_dir).join("game.log");
    let content = std::fs::read_to_string(&log_path)
        .or_else(|_| {
            // try logs/latest.log for older Minecraft versions
            let latest = std::path::PathBuf::from(&version_dir).join("logs").join("latest.log");
            std::fs::read_to_string(&latest)
        })
        .map_err(|e| format!("读取日志失败: {}", e))?;

    if let Some(analysis) = parse_fabric_incompatible(&content) { return Ok(analysis); }
    if let Some(analysis) = parse_missing_dependency(&content) { return Ok(analysis); }
    if let Some(analysis) = parse_loader_outdated(&content) { return Ok(analysis); }
    if let Some(analysis) = parse_minecraft_version_mismatch(&content) { return Ok(analysis); }
    if let Some(analysis) = parse_java_version_error(&content) { return Ok(analysis); }
    if let Some(analysis) = parse_forge_mod_issue(&content) { return Ok(analysis); }
    if let Some(analysis) = parse_mod_crash_on_startup(&content) { return Ok(analysis); }
    if let Some(analysis) = parse_mixin_error(&content) { return Ok(analysis); }

    Ok(CrashAnalysis {
        error_type: "unknown".into(),
        summary: "未能自动识别错误类型，请查看原始日志".into(),
        suggestions: vec![],
        conflicts: vec![],
        raw_error_block: content[..content.len().min(2000)].into(),
    })
}

// ===== 类型 1: 模组不兼容 (Incompatible mods) =====

fn parse_fabric_incompatible(content: &str) -> Option<CrashAnalysis> {
    if !content.contains("Incompatible mods found") && !content.contains("Some of your mods are incompatible") { return None; }

    let mut suggestions = Vec::new();
    let mut conflicts = Vec::new();
    let mut summary = String::from("模组兼容性冲突");

    // 提取建议: "Replace mod 'X' (id) version with version Y or later"
    let replace_re = regex::Regex::new(
        r"Replace mod '([^']+)' \(([^)]+)\) ([^ ]+) with (?:mod '([^']+)' \([^)]+\),? )?(.+?)(?:\.|$)"
    ).unwrap();
    for cap in replace_re.captures_iter(content) {
        let mod_name = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
        let mod_id = cap.get(2).map(|m| m.as_str().to_string()).unwrap_or_default();
        let current = cap.get(3).map(|m| m.as_str().to_string()).unwrap_or_default();
        let target_desc = cap.get(5).map(|m| m.as_str().to_string()).unwrap_or_default();

        suggestions.push(FixSuggestion {
            action: "replace".into(),
            mod_name: mod_name.clone(),
            mod_id: Some(mod_id.clone()),
            target_version: Some(extract_version(&target_desc)),
            current_version: Some(current),
            reason: format!("{} 当前版本 {} 不兼容", mod_name, target_desc),
            auto_fixable: true,
        });
    }

    // 提取冲突详情: "Mod 'X' requires version Y of mod 'Z'"
    let conflict_re = regex::Regex::new(
        r"Mod '([^']+)' \(([^)]+)\) \S+ requires (?:version (\S+) of |any version (?:between (\S+) and (\S+) )?of )?mod '([^']+)' \(([^)]+)\)"
    ).unwrap();
    for cap in conflict_re.captures_iter(content) {
        let _mod_name = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let _mod_id = cap.get(2).map(|m| m.as_str()).unwrap_or("");
        let dep_name = cap.get(6).map(|m| m.as_str()).unwrap_or("");
        let _dep_id = cap.get(7).map(|m| m.as_str()).unwrap_or("");
        let _ver_req = cap.get(3).map(|m| m.as_str()).unwrap_or("any");

        conflicts.push(ModConflict {
            mod_a: _mod_name.into(),
            mod_b: dep_name.into(),
            description: format!("{} 需要 {} 的特定版本", _mod_name, dep_name),
        });
    }

    if !suggestions.is_empty() { summary = suggestions[0].reason.clone(); }

    Some(CrashAnalysis {
        error_type: "incompatible_mods".into(),
        summary,
        suggestions,
        conflicts,
        raw_error_block: extract_error_block(content),
    })
}

// ===== 类型 2: 缺少依赖 =====

fn parse_missing_dependency(content: &str) -> Option<CrashAnalysis> {
    if !content.contains("which is missing") && !content.contains("Install ") { return None; }

    let install_re = regex::Regex::new(
        r"Install (\S+), (?:version (\S+) or later|any version)"
    ).unwrap();
    let mut suggestions = Vec::new();

    for cap in install_re.captures_iter(content) {
        let mod_name = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
        let version = cap.get(2).map(|m| m.as_str().to_string());
        suggestions.push(FixSuggestion {
            action: "install".into(),
            mod_name: mod_name.clone(),
            mod_id: Some(mod_name.clone()),
            target_version: version,
            current_version: None,
            reason: format!("缺少前置模组: {}", mod_name),
            auto_fixable: true,
        });
    }

    // Fallback: parse "requires X, which is missing"
    if suggestions.is_empty() {
        let missing_re = regex::Regex::new(
            r"requires (?:version (\S+) of |any version (?:between (\S+) and (\S+) )?of )?mod '([^']+)' \(([^)]+)\), which is missing"
        ).unwrap();
        for cap in missing_re.captures_iter(content) {
            let dep_name = cap.get(4).map(|m| m.as_str()).unwrap_or("");
            let dep_id = cap.get(5).map(|m| m.as_str()).unwrap_or("");
            suggestions.push(FixSuggestion {
                action: "install".into(),
                mod_name: dep_name.into(),
                mod_id: Some(dep_id.into()),
                target_version: None,
                current_version: None,
                reason: format!("缺少前置模组: {}", dep_name),
                auto_fixable: true,
            });
        }
    }

    if suggestions.is_empty() { return None; }

    Some(CrashAnalysis {
        error_type: "missing_dependency".into(),
        summary: format!("缺少 {} 个前置模组", suggestions.len()),
        suggestions,
        conflicts: vec![],
        raw_error_block: extract_error_block(content),
    })
}

// ===== 类型 3: Fabric Loader 版本过旧 =====

fn parse_loader_outdated(content: &str) -> Option<CrashAnalysis> {
    let loader_re = regex::Regex::new(
        r"Replace mod 'Fabric Loader' \(fabricloader\) (\S+) with (?:version (\S+) or later|any version between (\S+) and (\S+))"
    ).unwrap();

    if let Some(cap) = loader_re.captures(content) {
        let current = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let target = cap.get(2).or(cap.get(3)).map(|m| m.as_str()).unwrap_or("latest");

        return Some(CrashAnalysis {
            error_type: "outdated_loader".into(),
            summary: format!("Fabric Loader 需要从 {} 升级到 {} 或更高", current, target),
            suggestions: vec![FixSuggestion {
                action: "update_loader".into(),
                mod_name: "Fabric Loader".into(),
                mod_id: Some("fabric-loader".into()),
                target_version: Some(target.into()),
                current_version: Some(current.into()),
                reason: "当前 Fabric Loader 版本过旧，不兼容已安装的模组".into(),
                auto_fixable: true,
            }],
            conflicts: vec![],
            raw_error_block: extract_error_block(content),
        });
    }
    None
}

// ===== 类型 4: Minecraft 版本不匹配 =====

fn parse_minecraft_version_mismatch(content: &str) -> Option<CrashAnalysis> {
    let mc_re = regex::Regex::new(
        r"Replace 'Minecraft' \(minecraft\) (\S+) with any version between (\S+) and (\S+)"
    ).unwrap();

    if let Some(cap) = mc_re.captures(content) {
        let current = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let min = cap.get(2).map(|m| m.as_str()).unwrap_or("");
        let max = cap.get(3).map(|m| m.as_str()).unwrap_or("");

        return Some(CrashAnalysis {
            error_type: "wrong_mc_version".into(),
            summary: format!("当前 Minecraft {} 不兼容，需要 {}~{}", current, min, max),
            suggestions: vec![FixSuggestion {
                action: "switch_java".into(),
                mod_name: "Minecraft".into(),
                mod_id: None,
                target_version: Some(format!("{}-{}", min, max)),
                current_version: Some(current.into()),
                reason: format!("需要 Minecraft 版本 {}~{}", min, max),
                auto_fixable: false, // 不能自动切换 MC 版本
            }],
            conflicts: vec![],
            raw_error_block: extract_error_block(content),
        });
    }
    None
}

// ===== 类型 5: Java 版本错误 =====

fn parse_java_version_error(content: &str) -> Option<CrashAnalysis> {
    if !content.contains("java.lang.UnsupportedClassVersionError") &&
       !content.contains("has been compiled by a more recent version") { return None; }

    Some(CrashAnalysis {
        error_type: "wrong_java".into(),
        summary: "Java 版本过低，无法运行此模组".into(),
        suggestions: vec![FixSuggestion {
            action: "switch_java".into(),
            mod_name: "Java Runtime".into(),
            mod_id: None,
            target_version: Some("21".into()),
            current_version: None,
            reason: "部分模组需要 Java 21+ 运行".into(),
            auto_fixable: false,
        }],
        conflicts: vec![],
        raw_error_block: extract_error_block(content),
    })
}

// ===== 类型 6: Forge 模组问题 =====

fn parse_forge_mod_issue(content: &str) -> Option<CrashAnalysis> {
    if !content.contains("net.minecraftforge") && !content.contains("ModLoadingException") { return None; }

    let missing_re = regex::Regex::new(
        r"Mod '([^']+)' requires mod '([^']+)'"
    ).unwrap();
    let mut suggestions = Vec::new();

    for cap in missing_re.captures_iter(content) {
        let dep = cap.get(2).map(|m| m.as_str()).unwrap_or("");
        suggestions.push(FixSuggestion {
            action: "install".into(),
            mod_name: dep.into(),
            mod_id: Some(dep.to_lowercase()),
            target_version: None,
            current_version: None,
            reason: format!("Forge 前置模组缺失: {}", dep),
            auto_fixable: true,
        });
    }

    if suggestions.is_empty() { return None; }

    Some(CrashAnalysis {
        error_type: "forge_mod_issue".into(),
        summary: "Forge 模组加载失败".into(),
        suggestions,
        conflicts: vec![],
        raw_error_block: extract_error_block(content),
    })
}

// ===== 类型 7: 模组启动时崩溃 (A mod crashed on startup!) =====

fn parse_mod_crash_on_startup(content: &str) -> Option<CrashAnalysis> {
    if !content.contains("A mod crashed on startup") { return None; }

    let mut suggestions = Vec::new();

    // 提取崩溃的模组: "provided by 'sodium'" / "provided by 'iris'"
    let provider_re = regex::Regex::new(r"provided by '([^']+)'").unwrap();
    let crashed_mods: Vec<String> = provider_re.captures_iter(content)
        .map(|c| c.get(1).unwrap().as_str().to_string())
        .collect();

    // 提取 Mixin 来源: "from mod iris" / "from mod sodium"
    let mixin_re = regex::Regex::new(r"from mod (\S+)").unwrap();
    let related_mods: Vec<String> = mixin_re.captures_iter(content)
        .filter_map(|c| {
            let name = c.get(1)?.as_str();
            if name != "iris" && name != "sodium" { return None; }
            Some(name.to_string())
        })
        .collect();

    // 提取具体错误原因
    let mut reason = String::from("模组代码兼容性错误");
    if content.contains("target type mismatch") {
        reason = "Mixin 注入失败：模组版本与 Minecraft 版本不匹配".into();
    } else if content.contains("entrypoint stage") {
        reason = "模组 preLaunch 阶段崩溃：可能是版本不兼容或依赖缺失".into();
    }

    let all_mods: Vec<String> = crashed_mods.iter().chain(related_mods.iter()).cloned().collect();
    let unique_mods: Vec<String> = {
        let mut seen = std::collections::HashSet::new();
        all_mods.into_iter().filter(|m| seen.insert(m.clone())).collect()
    };

    for m in unique_mods {
        suggestions.push(FixSuggestion {
            action: "replace".into(),
            mod_name: m.clone(),
            mod_id: Some(m.clone()),
            target_version: Some("compatible".into()),
            current_version: None,
            reason: format!("{} 版本不兼容，需更换为匹配当前 Minecraft/Fabric 的版本", m),
            auto_fixable: false, // 需要用户确认版本
        });
    }

    if suggestions.is_empty() { return None; }

    Some(CrashAnalysis {
        error_type: "mod_crash_startup".into(),
        summary: reason,
        suggestions,
        conflicts: vec![],
        raw_error_block: extract_error_block(content),
    })
}

// ===== 类型 8: Mixin 注入失败 =====

fn parse_mixin_error(content: &str) -> Option<CrashAnalysis> {
    if !content.contains("MixinApplyError") && !content.contains("InvalidMixinException") { return None; }

    // 提取失败的 mixin: "Mixins from mod iris" / "Mixin [...] from mod iris"
    let mixin_mod_re = regex::Regex::new(r"(?:Mixins from|Mixin \[|from) mod (\S+)").unwrap();
    let mod_name = mixin_mod_re.captures_iter(content)
        .filter_map(|c| {
            let name = c.get(1)?.as_str();
            if name == "minecraft" || name == "fabricloader" { return None; }
            Some(name.to_string())
        })
        .next()
        .unwrap_or_else(|| "unknown mod".into());

    let mut reason = format!("{} 的 Mixin 注入失败", mod_name);
    if content.contains("target type mismatch") {
        reason = format!("{} 版本不兼容：其 Mixin 目标类在当前 Minecraft 版本中不存在或类型已变更", mod_name);
    }

    Some(CrashAnalysis {
        error_type: "mixin_error".into(),
        summary: reason.clone(),
        suggestions: vec![FixSuggestion {
            action: "replace".into(),
            mod_name: mod_name.clone(),
            mod_id: Some(mod_name),
            target_version: Some("compatible".into()),
            current_version: None,
            reason,
            auto_fixable: false,
        }],
        conflicts: vec![],
        raw_error_block: extract_error_block(content),
    })
}

// ===== 工具函数 =====

fn extract_version(desc: &str) -> String {
    let re = regex::Regex::new(r"(\d+\.\d+(?:\.\d+)?(?:[a-zA-Z]+\d+)?)").unwrap();
    re.find(desc).map(|m| m.as_str().to_string()).unwrap_or_else(|| desc.into())
}

fn extract_error_block(content: &str) -> String {
    let block: String = content.lines()
        .skip_while(|l| !l.contains("Exception") && !l.contains("Error") && !l.contains("Incompatible"))
        .take(60)
        .collect::<Vec<_>>()
        .join("\n");
    block.chars().take(3000).collect()
}
