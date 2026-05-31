use std::path::{Path, PathBuf};

/// Resolve and validate a user-provided path is within a base directory.
/// Returns the canonical absolute path, or an error if it escapes base.
pub fn validate_path(base: &Path, relative: &str) -> Result<PathBuf, String> {
    let resolved = base.join(relative);

    // Canonicalize to resolve .. and symlinks
    let canonical = match std::fs::canonicalize(&resolved) {
        Ok(p) => p,
        Err(_) => {
            // Path may not exist yet (e.g. for writes), resolve manually
            let clean = normalize_path(&resolved);
            let base_canon = std::fs::canonicalize(base)
                .map_err(|e| format!("无法访问基础目录: {}", e))?;
            // Check the clean path starts with base
            if !clean.starts_with(&base_canon) {
                return Err(format!("路径越界: {}", clean.display()));
            }
            return Ok(clean);
        }
    };

    let base_canon = std::fs::canonicalize(base)
        .map_err(|e| format!("无法访问基础目录: {}", e))?;

    if !canonical.starts_with(&base_canon) {
        return Err(format!("路径越界: {}", canonical.display()));
    }

    Ok(canonical)
}

/// Normalize a path by removing .. and . components without touching the filesystem.
fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            c => out.push(c.as_os_str()),
        }
    }
    out
}
