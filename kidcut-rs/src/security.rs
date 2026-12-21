use std::path::{Component, Path, PathBuf};

/// Sanitizes a user-supplied filename for safe storage inside a target directory.
/// Strips directory separators, traversal segments (`..`), drive prefixes, and control characters.
pub fn sanitize_filename(raw: &str) -> String {
    let base = Path::new(raw)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("media.dat");

    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();

    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() || trimmed == ".." {
        format!("media_{}.dat", chrono::Utc::now().timestamp_millis())
    } else {
        trimmed.to_string()
    }
}

/// Resolves a relative URL path safely inside `root_dir`, preventing path traversal (`../`).
/// Returns `None` if the resolved path escapes `root_dir`.
pub fn resolve_safe_static_path(root_dir: &Path, req_path: &str) -> Option<PathBuf> {
    let rel = req_path.trim_start_matches('/');
    let mut candidate = PathBuf::from(root_dir);

    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(part) => candidate.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }

    let canonical_root = std::fs::canonicalize(root_dir).ok()?;
    let canonical_file = std::fs::canonicalize(&candidate).ok()?;

    if canonical_file.starts_with(&canonical_root) && canonical_file.is_file() {
        Some(canonical_file)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename_blocks_traversal() {
        assert_eq!(sanitize_filename("../../evil.exe"), "evil.exe");
        assert_eq!(sanitize_filename("C:\\Windows\\System32\\cmd.exe"), "cmd.exe");
        assert_eq!(sanitize_filename("bad:name?.mp4"), "bad_name_.mp4");
        assert!(!sanitize_filename("..").contains(".."));
    }

    #[test]
    fn test_static_path_rejects_parent_dir() {
        let root = std::env::temp_dir();
        assert!(resolve_safe_static_path(&root, "/../../windows/win.ini").is_none());
        assert!(resolve_safe_static_path(&root, "/../secret.txt").is_none());
    }
}
