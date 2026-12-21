use std::path::Path;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::ffmpeg::{hide_window, FfmpegEngine};

#[derive(Debug, Clone, Serialize)]
pub struct EqPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub gains: [f64; 5],
}

/// Exact 5-band EQ presets matching KidCut frontend (`src/engine/AudioEngine.js`).
pub fn eq_presets() -> Vec<EqPreset> {
    vec![
        EqPreset { id: "flat", label: "Plano", gains: [0.0, 0.0, 0.0, 0.0, 0.0] },
        EqPreset { id: "voice", label: "Voz clara", gains: [-6.0, -2.0, 2.0, 4.0, 2.0] },
        EqPreset { id: "podcast", label: "Podcast / locución", gains: [-3.0, 2.0, 0.0, 3.0, 1.0] },
        EqPreset { id: "bass", label: "Más graves", gains: [6.0, 3.0, 0.0, 0.0, 0.0] },
        EqPreset { id: "bright", label: "Brillo", gains: [0.0, 0.0, 0.0, 3.0, 6.0] },
        EqPreset { id: "music", label: "Música (V)", gains: [4.0, 1.0, -2.0, 1.0, 4.0] },
        EqPreset { id: "phone", label: "Teléfono", gains: [-12.0, -6.0, 6.0, 0.0, -12.0] },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct KidNoezConfig {
    pub on: bool,
    pub asmr: bool,
    pub input: String,
    pub output: String,
    pub outv: i32,
    pub collapsed: bool,
    pub settings: bool,
    pub eqpanel: bool,
    pub eq: [f64; 5],
    pub x: i32,
    pub y: i32,
}

impl Default for KidNoezConfig {
    fn default() -> Self {
        Self {
            on: false,
            asmr: false,
            input: String::new(),
            output: String::new(),
            outv: 1,
            collapsed: false,
            settings: false,
            eqpanel: true,
            eq: [0.0; 5],
            x: 0,
            y: 0,
        }
    }
}

impl KidNoezConfig {
    pub fn parse_ini(text: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            match key.as_str() {
                "on" => cfg.on = val == "1" || val.eq_ignore_ascii_case("true"),
                "asmr" => cfg.asmr = val == "1" || val.eq_ignore_ascii_case("true"),
                "input" => cfg.input = val.to_string(),
                "output" => cfg.output = val.to_string(),
                "outv" => cfg.outv = val.parse().unwrap_or(1),
                "collapsed" => cfg.collapsed = val == "1" || val.eq_ignore_ascii_case("true"),
                "settings" => cfg.settings = val == "1" || val.eq_ignore_ascii_case("true"),
                "eqpanel" => cfg.eqpanel = val == "1" || val.eq_ignore_ascii_case("true"),
                "eq" => {
                    let parts: Vec<f64> = val
                        .split(',')
                        .filter_map(|p| p.trim().parse::<f64>().ok())
                        .collect();
                    if parts.len() == 5 {
                        cfg.eq = [
                            parts[0].clamp(-12.0, 12.0),
                            parts[1].clamp(-12.0, 12.0),
                            parts[2].clamp(-12.0, 12.0),
                            parts[3].clamp(-12.0, 12.0),
                            parts[4].clamp(-12.0, 12.0),
                        ];
                    }
                }
                "x" => cfg.x = val.parse().unwrap_or(0),
                "y" => cfg.y = val.parse().unwrap_or(0),
                _ => {}
            }
        }
        cfg
    }

    pub fn to_ini(&self) -> String {
        let eq_str = self
            .eq
            .iter()
            .map(|v| {
                let c = v.clamp(-12.0, 12.0);
                if (c - c.round()).abs() < 1e-6 {
                    format!("{}", c.round() as i32)
                } else {
                    format!("{:.1}", c)
                }
            })
            .collect::<Vec<_>>()
            .join(",");

        format!(
            "on={}\r\nasmr={}\r\ninput={}\r\noutput={}\r\noutv={}\r\ncollapsed={}\r\nsettings={}\r\neqpanel={}\r\neq={}\r\nx={}\r\ny={}\r\n",
            if self.on { 1 } else { 0 },
            if self.asmr { 1 } else { 0 },
            self.input,
            self.output,
            self.outv,
            if self.collapsed { 1 } else { 0 },
            if self.settings { 1 } else { 0 },
            if self.eqpanel { 1 } else { 0 },
            eq_str,
            self.x,
            self.y
        )
    }

    pub fn load_from(path: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        Some(Self::parse_ini(&text))
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(path, self.to_ini())
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct MediaDevices {
    pub video: Vec<String>,
    pub audio: Vec<String>,
}

/// Discovers DirectShow video (webcams) and audio (microphones) devices via FFmpeg.
pub fn list_dshow_devices(engine: &FfmpegEngine) -> MediaDevices {
    let Some(ref ffmpeg) = engine.ffmpeg_path else {
        return MediaDevices::default();
    };
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-list_devices", "true", "-f", "dshow", "-i", "dummy"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    hide_window(&mut cmd);

    let Ok(out) = cmd.output() else {
        return MediaDevices::default();
    };
    let text = String::from_utf8_lossy(&out.stderr);
    parse_dshow_output(&text)
}

pub fn parse_dshow_output(stderr: &str) -> MediaDevices {
    let mut devices = MediaDevices::default();
    for line in stderr.lines() {
        // FFmpeg prints e.g.: [dshow @ ...] "Integrated Camera" (video)
        if !line.contains('"') {
            continue;
        }
        if line.contains("Alternative name") {
            continue;
        }
        let Some(start) = line.find('"') else {
            continue;
        };
        let rest = &line[start + 1..];
        let Some(end) = rest.find('"') else {
            continue;
        };
        let name = rest[..end].trim().to_string();
        if name.is_empty() {
            continue;
        }
        if line.contains("(video)") {
            devices.video.push(name);
        } else if line.contains("(audio)") {
            devices.audio.push(name);
        }
    }
    devices
}
