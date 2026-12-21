use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    #[cfg(windows)]
    embed_windows_icon();
}

#[cfg(windows)]
fn embed_windows_icon() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon_path = manifest_dir.join("..").join("icon.ico");
    if !icon_path.is_file() {
        return;
    }
    println!("cargo:rerun-if-changed={}", icon_path.display());

    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=rc.exe not found; skipping Windows icon embedding");
        return;
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_file = out_dir.join("kidcut_icon.rc");
    let res_file = out_dir.join("kidcut_icon.res");

    let ico_escaped = icon_path
        .canonicalize()
        .unwrap_or(icon_path)
        .display()
        .to_string()
        .replace(r"\\?\", "")
        .replace('\\', "\\\\");

    let rc_content = format!("1 ICON \"{}\"\n", ico_escaped);
    if fs::write(&rc_file, rc_content).is_err() {
        return;
    }

    let status = Command::new(&rc_exe)
        .args(["/nologo", "/fo"])
        .arg(&res_file)
        .arg(&rc_file)
        .status();

    if status.is_ok_and(|s| s.success()) && res_file.is_file() {
        println!("cargo:rustc-link-arg-bin=kidcut={}", res_file.display());
    } else {
        println!("cargo:warning=rc.exe failed to compile icon resource");
    }
}

#[cfg(windows)]
fn find_rc_exe() -> Option<PathBuf> {
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if !kits.is_dir() {
        return None;
    }
    let mut versions: Vec<PathBuf> = fs::read_dir(kits)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.join("x64").join("rc.exe").is_file())
        .collect();
    versions.sort();
    versions.last().map(|p| p.join("x64").join("rc.exe"))
}
