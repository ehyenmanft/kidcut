use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::dto::RecordingItemDto;
use crate::ffmpeg::{hide_window, FfmpegEngine};
use crate::take_manifest;
use crate::wasapi_capture::{self, WasapiHandle};

/// Recording region in physical pixels; width and height are rounded down to even numbers for x264 4:2:0.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegionRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl RegionRect {
    pub fn normalized(self) -> Option<Self> {
        let x = self.x.max(0) & !1;
        let y = self.y.max(0) & !1;
        let w = self.width.max(0) & !1;
        let h = self.height.max(0) & !1;
        if w >= 16 && h >= 16 {
            Some(Self { x, y, width: w, height: h })
        } else {
            None
        }
    }

    pub fn crop_filter(&self) -> String {
        format!("crop={}:{}:{}:{}", self.width, self.height, self.x, self.y)
    }
}

#[derive(Clone)]
pub struct ScreenRecorder {
    recordings_dir: PathBuf,
    scratch_dir: PathBuf,
    state: Arc<Mutex<RecorderState>>,
}

struct RecorderState {
    is_recording: bool,
    is_processing: bool,
    last_output: Option<String>,
    last_error: Option<String>,
    region: Option<RegionRect>,
    active_ffmpeg: Option<Child>,
    active_segment: Option<PathBuf>,
    active_manifest_stamp: Option<String>,
    active_sys_audio: Option<WasapiHandle>,
    active_mic_audio: Option<WasapiHandle>,
    active_enhance_voice: bool,
    active_fps: u32,
    active_engine: Option<FfmpegEngine>,
    cached_encoder_args: Option<Vec<String>>,
}

impl ScreenRecorder {
    pub fn new(recordings_dir: PathBuf, scratch_dir: PathBuf) -> Self {
        Self {
            recordings_dir,
            scratch_dir,
            state: Arc::new(Mutex::new(RecorderState {
                is_recording: false,
                is_processing: false,
                last_output: None,
                last_error: None,
                region: None,
                active_ffmpeg: None,
                active_segment: None,
                active_manifest_stamp: None,
                active_sys_audio: None,
                active_mic_audio: None,
                active_enhance_voice: true,
                active_fps: 30,
                active_engine: None,
                cached_encoder_args: None,
            })),
        }
    }

    pub fn recordings_dir(&self) -> &Path {
        &self.recordings_dir
    }

    pub fn set_region(&self, rect: Option<RegionRect>) -> Option<RegionRect> {
        let normalized = rect.and_then(|r| r.normalized());
        if let Ok(mut st) = self.state.lock() {
            st.region = normalized;
        }
        normalized
    }

    pub fn get_region(&self) -> Option<RegionRect> {
        self.state.lock().ok().and_then(|st| st.region)
    }

    pub fn status(&self) -> (bool, bool, Option<String>, Option<String>) {
        self.state
            .lock()
            .map(|s| {
                (
                    s.is_recording,
                    s.is_processing,
                    s.last_output.clone(),
                    s.last_error.clone(),
                )
            })
            .unwrap_or((false, false, None, None))
    }

    pub fn list_recordings(&self) -> Vec<RecordingItemDto> {
        let Ok(entries) = std::fs::read_dir(&self.recordings_dir) else {
            return Vec::new();
        };
        let mut items: Vec<(std::time::SystemTime, RecordingItemDto)> = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let modified_sys = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            let dt: chrono::DateTime<Local> = modified_sys.into();
            items.push((
                modified_sys,
                RecordingItemDto {
                    name: entry.file_name().to_string_lossy().to_string(),
                    file_path: path.display().to_string(),
                    size_mb: ((meta.len() as f64 / 1_048_576.0) * 10.0).round() / 10.0,
                    modified: dt.format("%Y-%m-%d %H:%M").to_string(),
                },
            ));
        }
        items.sort_by(|a, b| b.0.cmp(&a.0));
        items.into_iter().map(|(_, item)| item).collect()
    }

    /// Recovers orphaned takes from `scratch/media/rec_*.json`.
    pub fn recover_orphaned_takes(&self, engine: &FfmpegEngine) -> Vec<String> {
        let orphans = take_manifest::find_orphaned_manifests(&self.scratch_dir);
        let mut recovered = Vec::new();
        for (manifest_file, manifest) in orphans {
            if let Ok(out) = take_manifest::finish_manifest(
                engine,
                &manifest,
                &self.scratch_dir,
                &self.recordings_dir,
            ) {
                let _ = std::fs::remove_file(&manifest_file);
                recovered.push(out);
            }
        }
        recovered
    }

    /// Probes the best available H.264 encoder (NVENC -> AMF -> QSV -> libx264 ultrafast).
    pub fn probe_encoder(&self, engine: &FfmpegEngine) -> Vec<String> {
        if let Ok(st) = self.state.lock() {
            if let Some(ref cached) = st.cached_encoder_args {
                return cached.clone();
            }
        }

        let Some(ref ffmpeg) = engine.ffmpeg_path else {
            return vec!["-c:v".into(), "libx264".into(), "-preset".into(), "ultrafast".into(), "-crf".into(), "18".into(), "-pix_fmt".into(), "yuv420p".into()];
        };

        let candidates: &[&[&str]] = &[
            &["-c:v", "h264_nvenc", "-preset", "p4", "-rc", "vbr", "-cq", "19", "-b:v", "0", "-pix_fmt", "yuv420p"],
            &["-c:v", "h264_amf", "-quality", "balanced", "-rc", "cqp", "-qp_i", "18", "-qp_p", "20", "-pix_fmt", "yuv420p"],
            &["-c:v", "h264_qsv", "-global_quality", "20", "-pix_fmt", "nv12"],
        ];

        for c in candidates {
            let mut cmd = Command::new(ffmpeg);
            cmd.args(["-y", "-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i", "color=black:s=1280x720:d=0.1"])
                .args(*c)
                .args(["-f", "null", "-"])
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            hide_window(&mut cmd);
            if cmd.status().is_ok_and(|s| s.success()) {
                let args: Vec<String> = c.iter().map(|s| s.to_string()).collect();
                if let Ok(mut st) = self.state.lock() {
                    st.cached_encoder_args = Some(args.clone());
                }
                return args;
            }
        }

        let fallback: Vec<String> = ["-c:v", "libx264", "-preset", "ultrafast", "-crf", "18", "-pix_fmt", "yuv420p"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        if let Ok(mut st) = self.state.lock() {
            st.cached_encoder_args = Some(fallback.clone());
        }
        fallback
    }

    pub fn start(&self, engine: &FfmpegEngine, fps: u32) -> Result<(), String> {
        self.start_with_options(engine, fps, true, true, false, true)
    }

    pub fn start_with_options(
        &self,
        engine: &FfmpegEngine,
        fps: u32,
        capture_sys: bool,
        capture_mic: bool,
        capture_cam: bool,
        enhance_voice: bool,
    ) -> Result<(), String> {
        let ffmpeg = engine
            .ffmpeg_path
            .clone()
            .ok_or_else(|| "FFmpeg no disponible para grabar.".to_string())?;
        let fps = if fps == 60 { 60 } else { 30 };

        let region = {
            let st = self.state.lock().map_err(|_| "Mutex error".to_string())?;
            if st.is_recording {
                return Ok(());
            }
            st.region
        };

        let enc_args = self.probe_encoder(engine);
        let stamp = Local::now().format("%Y%m%d_%H%M%S_%3f").to_string();
        let _ = std::fs::create_dir_all(&self.recordings_dir);
        let _ = std::fs::create_dir_all(&self.scratch_dir);
        let segment_file = self.scratch_dir.join(format!("rec_{}_v0.mkv", stamp));

        let dda_vf = match region {
            Some(r) => format!("hwdownload,format=bgra,{}", r.crop_filter()),
            None => "hwdownload,format=bgra".to_string(),
        };

        let mut gdi_src = vec![
            "-f".into(), "gdigrab".into(),
            "-framerate".into(), fps.to_string(),
            "-draw_mouse".into(), "1".into(),
            "-i".into(), "desktop".into(),
        ];
        if let Some(r) = region {
            gdi_src.push("-vf".into());
            gdi_src.push(r.crop_filter());
        }

        let cam_name = if capture_cam {
            crate::kidnoez::list_dshow_devices(engine)
                .video
                .into_iter()
                .next()
        } else {
            None
        };
        let cam_style = crate::config::AppPaths::resolve(None)
            .load_camera_style()
            .map(crate::segmenter::normalize_camera_style)
            .unwrap_or_else(|| crate::dto::CameraStyleDto {
                shape: "circle".into(),
                border: "solid".into(),
                filter: "none".into(),
                colors: vec!["#F72585".into()],
                background: "none".into(),
                mirror: false,
                pos_x: 0.85,
                pos_y: 0.80,
                size_percent: 40,
                is_wide: false,
                border_width: 4,
                corner_radius: 18,
                angle: 0.0,
                brightness: 100,
                contrast: 100,
                use_background: false,
            });

        // Try Desktop Duplication (`ddagrab`) first, then `gdigrab`
        let sources: Vec<Vec<String>> = vec![
            vec![
                "-f".into(), "lavfi".into(),
                "-i".into(), format!("ddagrab=output_idx=0:framerate={}:draw_mouse=1", fps),
                "-vf".into(), dda_vf,
            ],
            gdi_src,
        ];

        for src in sources {
            let mut cmd = Command::new(&ffmpeg);
            cmd.args(["-y", "-hide_banner", "-nostats", "-loglevel", "error"])
                .args(&src);
            if let Some(ref cam) = cam_name {
                let (cam_vf, _) = crate::camera::build_webcam_filter(&cam_style, 1080);
                let pos_expr = crate::camera::overlay_position_expr(&cam_style);
                cmd.args(["-f", "dshow", "-i", &format!("video={}", cam)])
                    .args([
                        "-filter_complex",
                        &format!("[1:v]{}[cam];[0:v][cam]overlay={}:eof_action=pass[vout]", cam_vf, pos_expr),
                        "-map",
                        "[vout]",
                    ]);
            }
            cmd.args(&enc_args)
                .args(["-g", &(fps * 2).to_string(), "-cluster_time_limit", "1000"])
                .arg(&segment_file)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            hide_window(&mut cmd);

            if let Ok(mut child) = cmd.spawn() {
                std::thread::sleep(std::time::Duration::from_millis(800));
                if child.try_wait().ok().flatten().is_none() {
                    let sys_handle = if capture_sys {
                        let sys_wav = self.scratch_dir.join(format!("rec_{}_sys.wav", stamp));
                        Some(wasapi_capture::start_capture(sys_wav, true))
                    } else {
                        None
                    };
                    let mic_handle = if capture_mic {
                        let mic_wav = self.scratch_dir.join(format!("rec_{}_mic.wav", stamp));
                        Some(wasapi_capture::start_capture(mic_wav, false))
                    } else {
                        None
                    };

                    let mut manifest = take_manifest::create_manifest(
                        stamp.clone(),
                        fps,
                        segment_file.display().to_string(),
                        enhance_voice,
                    );
                    manifest.sys_wav = sys_handle.as_ref().map(|h| h.output_path().display().to_string());
                    manifest.mic_wav = mic_handle.as_ref().map(|h| h.output_path().display().to_string());
                    let _ = take_manifest::save_manifest(&self.scratch_dir, &manifest);

                    let mut st = self.state.lock().map_err(|_| "Mutex error".to_string())?;
                    st.is_recording = true;
                    st.last_error = None;
                    st.last_output = None;
                    st.active_ffmpeg = Some(child);
                    st.active_segment = Some(segment_file);
                    st.active_manifest_stamp = Some(stamp);
                    st.active_sys_audio = sys_handle;
                    st.active_mic_audio = mic_handle;
                    st.active_enhance_voice = enhance_voice;
                    st.active_fps = fps;
                    st.active_engine = Some(engine.clone());
                    return Ok(());
                }
            }
        }

        let err = "FFmpeg no pudo capturar la pantalla (ddagrab/gdigrab).".to_string();
        if let Ok(mut st) = self.state.lock() {
            st.last_error = Some(err.clone());
        }
        Err(err)
    }

    pub fn stop(&self) {
        let (child, stamp, segment, sys_h, mic_h, enhance, fps, engine_opt) = {
            let Ok(mut st) = self.state.lock() else {
                return;
            };
            if !st.is_recording {
                return;
            }
            st.is_recording = false;
            st.is_processing = true;
            (
                st.active_ffmpeg.take(),
                st.active_manifest_stamp.take(),
                st.active_segment.take(),
                st.active_sys_audio.take(),
                st.active_mic_audio.take(),
                st.active_enhance_voice,
                st.active_fps,
                st.active_engine.take(),
            )
        };

        let scratch_dir = self.scratch_dir.clone();
        let recordings_dir = self.recordings_dir.clone();
        let state_arc = Arc::clone(&self.state);

        std::thread::spawn(move || {
            if let Some(mut c) = child {
                if let Some(mut stdin) = c.stdin.take() {
                    let _ = stdin.write_all(b"q");
                    let _ = stdin.flush();
                }
                let _ = c.wait();
            }

            let sys_wav = sys_h.and_then(|h| {
                let (p, _err) = h.stop();
                p.is_file().then(|| p.display().to_string())
            });
            let mic_wav = mic_h.and_then(|h| {
                let (p, _err) = h.stop();
                p.is_file().then(|| p.display().to_string())
            });

            let mut final_out = None;
            let mut final_err = None;

            if let (Some(stamp_val), Some(seg_val), Some(engine)) = (stamp, segment, engine_opt) {
                let mut manifest = take_manifest::create_manifest(
                    stamp_val.clone(),
                    fps,
                    seg_val.display().to_string(),
                    enhance,
                );
                manifest.sys_wav = sys_wav.clone();
                manifest.mic_wav = mic_wav.clone();

                match take_manifest::finish_manifest(&engine, &manifest, &scratch_dir, &recordings_dir) {
                    Ok(out) => {
                        final_out = Some(out);
                        let _ = std::fs::remove_file(take_manifest::manifest_path(&scratch_dir, &stamp_val));
                        let _ = std::fs::remove_file(&seg_val);
                        if let Some(ref sw) = sys_wav { let _ = std::fs::remove_file(sw); }
                        if let Some(ref mw) = mic_wav { let _ = std::fs::remove_file(mw); }
                    }
                    Err(e) => {
                        final_err = Some(e);
                    }
                }
            }

            if let Ok(mut st) = state_arc.lock() {
                st.is_processing = false;
                if final_out.is_some() {
                    st.last_output = final_out;
                }
                if final_err.is_some() {
                    st.last_error = final_err;
                }
            }
        });
    }

    pub fn take_screenshot(&self, engine: &FfmpegEngine) -> Result<String, String> {
        let ffmpeg = engine
            .ffmpeg_path
            .as_ref()
            .ok_or_else(|| "FFmpeg no disponible.".to_string())?;
        let _ = std::fs::create_dir_all(&self.recordings_dir);
        let out_file = self
            .recordings_dir
            .join(format!("Captura_{}.png", Local::now().format("%Y%m%d_%H%M%S_%3f")));

        let mut cmd = Command::new(ffmpeg);
        cmd.args([
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "gdigrab",
            "-draw_mouse",
            "1",
            "-i",
            "desktop",
            "-frames:v",
            "1",
        ])
        .arg(&out_file)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
        hide_window(&mut cmd);

        let out = cmd.output().map_err(|e| e.to_string())?;
        if out.status.success() {
            let p = out_file.display().to_string();
            if let Ok(mut st) = self.state.lock() {
                st.last_output = Some(p.clone());
            }
            Ok(p)
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }

    pub fn scratch_dir(&self) -> &Path {
        &self.scratch_dir
    }
}
