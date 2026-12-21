use std::path::{Path, PathBuf};
use std::process::Command;

/// Opens the given URL in Edge or Chrome `--app` mode (chromeless window),
/// falling back to the system default browser.
pub fn open_in_browser(url: &str) {
    open_in_browser_sized(url, 1360, 860);
}

/// Opens the given URL in Edge or Chrome `--app` mode with custom window dimensions.
pub fn open_in_browser_sized(url: &str, width: u32, height: u32) {
    #[cfg(windows)]
    {
        let size_arg = format!("--window-size={},{}", width, height);
        if let Some(edge) = find_windows_exe(r"Microsoft\Edge\Application\msedge.exe") {
            if Command::new(edge)
                .arg(format!("--app={}", url))
                .arg(&size_arg)
                .spawn()
                .is_ok()
            {
                return;
            }
        }
        if let Some(chrome) = find_windows_exe(r"Google\Chrome\Application\chrome.exe") {
            if Command::new(chrome)
                .arg(format!("--app={}", url))
                .arg(&size_arg)
                .spawn()
                .is_ok()
            {
                return;
            }
        }
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }

    #[cfg(not(windows))]
    {
        let _ = (width, height);
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

/// Reveals a file (or opens a folder) in Windows Explorer.
pub fn reveal_in_explorer(target: &Path, fallback_dir: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        if target.is_file() {
            Command::new("explorer.exe")
                .arg(format!("/select,{}", target.display()))
                .spawn()?;
        } else if target.is_dir() {
            Command::new("explorer.exe").arg(target).spawn()?;
        } else {
            Command::new("explorer.exe").arg(fallback_dir).spawn()?;
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let dir = if target.is_file() {
            target.parent().unwrap_or(fallback_dir)
        } else {
            fallback_dir
        };
        Command::new("xdg-open").arg(dir).spawn()?;
        Ok(())
    }
}

#[cfg(windows)]
fn find_windows_exe(rel: &str) -> Option<PathBuf> {
    for var in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            let candidate = PathBuf::from(base).join(rel);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
