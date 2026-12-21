use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::dto::CameraStyleDto;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub base_dir: PathBuf,
    pub dist_dir: PathBuf,
    pub scratch_dir: PathBuf,
    pub exports_dir: PathBuf,
    pub recordings_dir: PathBuf,
    pub camera_config: PathBuf,
    pub kidnoez_ini: PathBuf,
    pub port_file: PathBuf,
    pub boot_log: PathBuf,
    pub error_log: PathBuf,
}

impl AppPaths {
    pub fn resolve(dist_override: Option<PathBuf>) -> Self {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

        let cwd = std::env::current_dir().unwrap_or_else(|_| exe_dir.clone());

        let base_dir = if exe_dir.join("dist").join("index.html").exists() {
            exe_dir.clone()
        } else if cwd.join("dist").join("index.html").exists() {
            cwd.clone()
        } else if exe_dir.join("..").join("dist").join("index.html").exists() {
            fs::canonicalize(exe_dir.join("..")).unwrap_or_else(|_| exe_dir.clone())
        } else if cwd.join("..").join("dist").join("index.html").exists() {
            fs::canonicalize(cwd.join("..")).unwrap_or_else(|_| cwd.clone())
        } else {
            cwd
        };

        let dist_dir = if let Some(d) = dist_override {
            d
        } else if base_dir.join("dist").join("index.html").exists() {
            base_dir.join("dist")
        } else if base_dir.join("index.html").exists() {
            base_dir.clone()
        } else {
            base_dir.join("dist")
        };

        let scratch_dir = base_dir.join("scratch").join("media");
        let _ = fs::create_dir_all(&scratch_dir);

        let user_profile = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| base_dir.clone());
        let videos_dir = user_profile.join("Videos");
        let exports_dir = videos_dir.join("KidCut_Exports");
        let recordings_dir = videos_dir.join("KidCut_Grabaciones");
        let _ = fs::create_dir_all(&exports_dir);
        let _ = fs::create_dir_all(&recordings_dir);

        Self {
            camera_config: base_dir.join("kidcut_camera.json"),
            kidnoez_ini: base_dir.join("voz").join("KidNoez.ini"),
            port_file: base_dir.join("kidcut_port.json"),
            boot_log: base_dir.join("kidcut_boot.log"),
            error_log: base_dir.join("kidcut_error.log"),
            base_dir,
            dist_dir,
            scratch_dir,
            exports_dir,
            recordings_dir,
        }
    }

    pub fn write_port_file(&self, port: u16) {
        let json = format!("{{\"port\":{}}}", port);
        let _ = fs::write(&self.port_file, &json);
        if self.dist_dir.exists() {
            let _ = fs::write(self.dist_dir.join("kidcut_port.json"), &json);
        }
    }

    pub fn load_camera_style(&self) -> Option<CameraStyleDto> {
        let data = fs::read_to_string(&self.camera_config).ok()?;
        serde_json::from_str(&data).ok()
    }

    pub fn save_camera_style(&self, style: &CameraStyleDto) -> std::io::Result<()> {
        let data = serde_json::to_string_pretty(style)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(&self.camera_config, data)
    }

    pub fn log_boot(&self, msg: &str) {
        append_log(&self.boot_log, msg);
    }

    pub fn log_error(&self, msg: &str) {
        append_log(&self.error_log, msg);
    }
}

fn append_log(path: &Path, msg: &str) {
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(file, "[{}] {}", ts, msg);
    }
}
