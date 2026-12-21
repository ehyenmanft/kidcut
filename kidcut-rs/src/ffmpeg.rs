use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use chrono::Local;

use crate::dto::{ExportStatusDto, StreamStartRequestDto, TimelineExportDto};

#[derive(Clone)]
pub struct FfmpegEngine {
    pub ffmpeg_path: Option<PathBuf>,
    pub ffprobe_path: Option<PathBuf>,
    state: Arc<Mutex<EngineState>>,
}

struct EngineState {
    status: ExportStatusDto,
    active_child: Option<Child>,
    stream_stdin: Option<ChildStdin>,
    cancel_requested: bool,
}

impl FfmpegEngine {
    pub fn initialize(base_dir: &Path) -> Self {
        let ffmpeg_path = find_ffmpeg(base_dir);
        let ffprobe_path = find_ffprobe(ffmpeg_path.as_deref(), base_dir);
        Self {
            ffmpeg_path,
            ffprobe_path,
            state: Arc::new(Mutex::new(EngineState {
                status: ExportStatusDto {
                    speed: "0.0x".to_string(),
                    ..Default::default()
                },
                active_child: None,
                stream_stdin: None,
                cancel_requested: false,
            })),
        }
    }

    pub fn is_available(&self) -> bool {
        self.ffmpeg_path.as_ref().is_some_and(|p| p.is_file())
    }

    pub fn ffmpeg_path_str(&self) -> Option<String> {
        self.ffmpeg_path.as_ref().map(|p| p.display().to_string())
    }

    pub fn get_status(&self) -> ExportStatusDto {
        self.state
            .lock()
            .map(|s| s.status.clone())
            .unwrap_or_default()
    }

    pub fn output_path(&self) -> Option<String> {
        self.state
            .lock()
            .ok()
            .and_then(|s| s.status.output_path.clone())
    }

    pub fn active_pid(&self) -> Option<u32> {
        self.state
            .lock()
            .ok()
            .and_then(|s| s.active_child.as_ref().map(|c| c.id()))
    }

    pub fn cancel(&self) {
        if let Ok(mut st) = self.state.lock() {
            st.cancel_requested = true;
            st.stream_stdin.take();
            if let Some(mut child) = st.active_child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
            st.status.is_running = false;
        }
    }

    pub fn has_audio_stream(&self, path: &Path) -> bool {
        if !path.is_file() {
            return false;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp") {
            return false;
        }
        let Some(probe) = self.ffprobe_path.as_ref() else {
            return true;
        };
        let mut cmd = Command::new(probe);
        cmd.args([
            "-v",
            "error",
            "-select_streams",
            "a:0",
            "-show_entries",
            "stream=codec_name",
            "-of",
            "csv=p=0",
        ])
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
        hide_window(&mut cmd);

        match cmd.output() {
            Ok(out) => !String::from_utf8_lossy(&out.stdout).trim().is_empty(),
            Err(_) => true,
        }
    }

    /// Computes even target (width, height) from ratio & resolution.
    pub fn compute_dimensions(ratio: &str, resolution: &str) -> (u32, u32) {
        let (mut w, mut h) = match ratio {
            "9:16" => (1080.0_f64, 1920.0_f64),
            "1:1" => (1080.0, 1080.0),
            "4:5" => (1080.0, 1350.0),
            _ => (1920.0, 1080.0),
        };
        match resolution {
            "720" => {
                w *= 0.6667;
                h *= 0.6667;
            }
            "480" => {
                w *= 0.4444;
                h *= 0.4444;
            }
            "4k" => {
                w *= 2.0;
                h *= 2.0;
            }
            _ => {}
        }
        let mut wi = w as u32;
        let mut hi = h as u32;
        if wi % 2 != 0 {
            wi += 1;
        }
        if hi % 2 != 0 {
            hi += 1;
        }
        (wi, hi)
    }

    pub fn build_timeline_args(
        &self,
        timeline: &TimelineExportDto,
        output_path: &Path,
    ) -> Result<(Vec<String>, u64), String> {
        let (target_w, target_h) = Self::compute_dimensions(&timeline.ratio, &timeline.resolution);
        let fps = if timeline.fps > 0 { timeline.fps } else { 30 };
        let total_duration = if timeline.duration > 0.0 {
            timeline.duration
        } else {
            5.0
        };
        let total_frames = (total_duration * fps as f64).ceil() as u64;
        let ext = output_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("mp4")
            .to_lowercase();

        let mut args: Vec<String> = vec!["-y".into(), "-hide_banner".into()];

        let mut clips = timeline.clips.clone();
        clips.sort_by(|a, b| {
            a.track_order
                .cmp(&b.track_order)
                .then_with(|| a.start.partial_cmp(&b.start).unwrap_or(std::cmp::Ordering::Equal))
        });

        let mut valid_video_clips = Vec::new();
        for c in clips {
            if let Some(ref p) = c.path {
                let pb = PathBuf::from(p);
                if pb.is_file() {
                    let in_ext = pb
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_lowercase();
                    let is_image = c.clip_type.as_deref() == Some("image")
                        || matches!(
                            in_ext.as_str(),
                            "png" | "jpg" | "jpeg" | "bmp" | "gif" | "webp"
                        );
                    let dur = c.duration.max(0.1);
                    if is_image {
                        args.push("-loop".into());
                        args.push("1".into());
                        args.push("-t".into());
                        args.push(format!("{:.3}", dur));
                    } else {
                        args.push("-ss".into());
                        args.push(format!("{:.3}", c.trim_in.max(0.0)));
                        args.push("-t".into());
                        args.push(format!("{:.3}", dur));
                    }
                    args.push("-i".into());
                    args.push(p.clone());
                    valid_video_clips.push(c);
                }
            }
        }

        let mut valid_audio_inputs = Vec::new();
        for a in &timeline.audio_tracks {
            if let Some(ref p) = a.path {
                if Path::new(p).is_file() {
                    args.push("-ss".into());
                    args.push(format!("{:.3}", a.trim_in.max(0.0)));
                    args.push("-t".into());
                    args.push(format!("{:.3}", a.duration.max(0.1)));
                    args.push("-i".into());
                    args.push(p.clone());
                    valid_audio_inputs.push(p.clone());
                }
            }
        }

        if valid_video_clips.is_empty() && valid_audio_inputs.is_empty() {
            return Err("No se recibieron archivos de video ni de audio válidos para exportar.".into());
        }

        let has_overlay = timeline
            .overlay_image_path
            .as_ref()
            .is_some_and(|p| Path::new(p).is_file());
        if has_overlay {
            args.push("-i".into());
            args.push(timeline.overlay_image_path.clone().unwrap());
        }

        let mut filter_parts: Vec<String> = Vec::new();
        let mut final_video = "0:v".to_string();
        let mut final_audio: Option<String> = None;

        if ext != "wav" {
            filter_parts.push(format!(
                "color=c=0x080611:s={}x{}:r={}:d={:.3}[vbase]",
                target_w, target_h, fps, total_duration
            ));
            let mut current_base = "vbase".to_string();

            for (i, c) in valid_video_clips.iter().enumerate() {
                let mut rw = if c.render_width > 0 {
                    c.render_width as u32
                } else {
                    target_w
                };
                let mut rh = if c.render_height > 0 {
                    c.render_height as u32
                } else {
                    target_h
                };
                if rw % 2 != 0 {
                    rw += 1;
                }
                if rh % 2 != 0 {
                    rh += 1;
                }

                let mut chain = format!("[{}:v]", i);
                if (c.speed - 1.0).abs() > 0.01 && c.speed > 0.0 {
                    chain.push_str(&format!("setpts=PTS/{:.3},", c.speed));
                }
                chain.push_str(&format!("scale={}:{}:flags=bicubic,", rw, rh));
                if c.pixelate {
                    chain.push_str(&format!(
                        "scale=iw/4:ih/4:flags=neighbor,scale={}:{}:flags=neighbor,",
                        rw, rh
                    ));
                }
                if c.scanlines {
                    chain.push_str("drawgrid=width=0:height=4:thickness=1:color=black@0.35,");
                }
                if c.monochrome {
                    chain.push_str("hue=s=0,");
                }
                let op = if c.opacity > 0.001 { c.opacity } else { 1.0 };
                if op < 0.99 {
                    chain.push_str(&format!("format=rgba,colorchannelmixer=aa={:.2},", op));
                }
                chain.push_str(&format!(
                    "fps={},setsar=1,setpts=PTS-STARTPTS+{:.3}/TB[vclip{}]",
                    fps,
                    c.start.max(0.0),
                    i
                ));
                filter_parts.push(chain);
            }

            for (i, c) in valid_video_clips.iter().enumerate() {
                let (off_x, off_y) = if c.render_width > 0 && c.render_height > 0 {
                    (c.offset_x, c.offset_y)
                } else {
                    let sc = if c.scale > 0.0 { c.scale } else { 1.0 };
                    let rw = (target_w as f64 * sc).round();
                    let rh = (target_h as f64 * sc).round();
                    let px = if c.pos_x > 0.0 { c.pos_x } else { 0.5 };
                    let py = if c.pos_y > 0.0 { c.pos_y } else { 0.5 };
                    (
                        (px * target_w as f64 - rw / 2.0).round() as i32,
                        (py * target_h as f64 - rh / 2.0).round() as i32,
                    )
                };
                let next_base = if i == valid_video_clips.len() - 1 && !has_overlay {
                    "vcomp".to_string()
                } else {
                    format!("vlayer{}", i)
                };
                filter_parts.push(format!(
                    "[{}][vclip{}]overlay=x={}:y={}:eof_action=pass[{}]",
                    current_base, i, off_x, off_y, next_base
                ));
                current_base = next_base;
            }

            final_video = current_base;

            if has_overlay {
                let overlay_idx = valid_video_clips.len() + valid_audio_inputs.len();
                filter_parts.push(format!(
                    "[{}][{}:v]overlay=0:0:format=auto[voverlay]",
                    final_video, overlay_idx
                ));
                final_video = "voverlay".to_string();
            }
        }

        if !valid_audio_inputs.is_empty() {
            let base_idx = valid_video_clips.len();
            if valid_audio_inputs.len() == 1 {
                filter_parts.push(format!("[{}:a]anull[aout]", base_idx));
            } else {
                let mut mix_inputs = String::new();
                for i in 0..valid_audio_inputs.len() {
                    filter_parts.push(format!("[{}:a]volume=1.0[ain{}]", base_idx + i, i));
                    mix_inputs.push_str(&format!("[ain{}]", i));
                }
                filter_parts.push(format!(
                    "{}amix=inputs={}:duration=longest[aout]",
                    mix_inputs,
                    valid_audio_inputs.len()
                ));
            }
            final_audio = Some("aout".to_string());
        } else if !valid_video_clips.is_empty() {
            let mut audio_clips = Vec::new();
            for (i, c) in valid_video_clips.iter().enumerate() {
                if let Some(ref p) = c.path {
                    if self.has_audio_stream(Path::new(p)) {
                        audio_clips.push((i, c.volume.max(0.0), c.start.max(0.0)));
                        filter_parts.push(format!("[{}:a]volume={:.2}[va{}]", i, c.volume.max(0.0), i));
                    }
                }
            }
            if audio_clips.len() > 1 {
                let mut mix_inputs = String::new();
                for (idx, _, start) in &audio_clips {
                    let delay_ms = (start * 1000.0).round() as u64;
                    if delay_ms > 0 {
                        filter_parts.push(format!("[va{}]adelay={}|{}[vad{}]", idx, delay_ms, delay_ms, idx));
                    } else {
                        filter_parts.push(format!("[va{}]anull[vad{}]", idx, idx));
                    }
                    mix_inputs.push_str(&format!("[vad{}]", idx));
                }
                filter_parts.push(format!(
                    "{}amix=inputs={}:duration=longest[aout]",
                    mix_inputs,
                    audio_clips.len()
                ));
                final_audio = Some("aout".to_string());
            } else if audio_clips.len() == 1 {
                filter_parts.push(format!("[va{}]anull[aout]", audio_clips[0].0));
                final_audio = Some("aout".to_string());
            }
        }

        if !filter_parts.is_empty() {
            args.push("-filter_complex".into());
            args.push(filter_parts.join(";"));
            if ext != "wav" {
                args.push("-map".into());
                args.push(format!("[{}]", final_video));
            }
            if let Some(ref aout) = final_audio {
                if ext != "gif" {
                    args.push("-map".into());
                    args.push(format!("[{}]", aout));
                }
            }
        }

        match ext.as_str() {
            "mp4" | "mov" | "mkv" => {
                args.extend([
                    "-c:v", "libx264", "-preset", "veryfast", "-crf", "18",
                    "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k",
                ].into_iter().map(String::from));
                if ext == "mp4" {
                    args.extend(["-movflags".into(), "+faststart".into()]);
                }
            }
            "webm" => {
                args.extend([
                    "-c:v", "libvpx-vp9", "-crf", "30", "-b:v", "0",
                    "-row-mt", "1", "-deadline", "good", "-cpu-used", "4",
                    "-c:a", "libopus", "-b:a", "160k",
                ].into_iter().map(String::from));
            }
            "gif" => {
                args.extend(["-loop".into(), "0".into()]);
            }
            "wav" => {
                args.extend(["-vn".into(), "-c:a".into(), "pcm_s16le".into()]);
            }
            _ => {}
        }

        args.push(output_path.display().to_string());
        Ok((args, total_frames))
    }

    pub fn start_render_from_timeline(
        &self,
        timeline: TimelineExportDto,
        exports_dir: &Path,
    ) -> Result<String, String> {
        self.cancel();

        let ffmpeg = self
            .ffmpeg_path
            .clone()
            .filter(|p| p.is_file())
            .ok_or_else(|| "FFmpeg nativo no fue encontrado en el sistema.".to_string())?;

        let ext = match timeline.format.as_str() {
            "webm" => "webm",
            "mov" => "mov",
            "mkv" => "mkv",
            "gif" => "gif",
            "wav" => "wav",
            _ => "mp4",
        };
        let filename = format!("KidCut_{}.{}", Local::now().format("%Y%m%d_%H%M%S"), ext);
        let output_path = exports_dir.join(filename);
        let output_str = output_path.display().to_string();

        let (args, total_frames) = self.build_timeline_args(&timeline, &output_path)?;

        let mut cmd = Command::new(&ffmpeg);
        cmd.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        hide_window(&mut cmd);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("No se pudo iniciar FFmpeg: {}", e))?;
        let stderr = child.stderr.take();

        {
            let mut st = self.state.lock().map_err(|_| "Mutex error".to_string())?;
            st.cancel_requested = false;
            st.status = ExportStatusDto {
                is_running: true,
                is_finished: false,
                is_error: false,
                current_frame: 0,
                total_frames,
                percent: 0,
                fps: 0.0,
                speed: "0.0x".to_string(),
                ram_mb: 35,
                output_path: Some(output_str.clone()),
                error_message: None,
            };
            st.active_child = Some(child);
        }

        let state_arc = Arc::clone(&self.state);
        thread::spawn(move || {
            let mut last_err = String::new();
            if let Some(err_stream) = stderr {
                let reader = BufReader::new(err_stream);
                for line in reader.lines().map_while(Result::ok) {
                    if let Some(frame) = parse_kv_u64(&line, "frame=") {
                        if let Ok(mut st) = state_arc.lock() {
                            st.status.current_frame = frame;
                            if total_frames > 0 {
                                st.status.percent =
                                    ((frame as f64 / total_frames as f64) * 100.0).min(99.0) as u32;
                            }
                            if let Some(fps) = parse_kv_f64(&line, "fps=") {
                                st.status.fps = fps;
                            }
                            if let Some(spd) = parse_kv_token(&line, "speed=") {
                                st.status.speed = spd;
                            }
                        }
                    } else if !line.trim().is_empty() {
                        last_err = line;
                    }
                }
            }

            let exit_ok = if let Ok(mut st) = state_arc.lock() {
                if let Some(mut c) = st.active_child.take() {
                    c.wait().map(|s| s.success()).unwrap_or(false)
                } else {
                    false
                }
            } else {
                false
            };

            if let Ok(mut st) = state_arc.lock() {
                st.status.is_running = false;
                if st.cancel_requested {
                    st.status.is_finished = false;
                    st.status.is_error = false;
                } else if exit_ok {
                    st.status.is_finished = true;
                    st.status.percent = 100;
                    st.status.current_frame = total_frames;
                } else {
                    st.status.is_error = true;
                    st.status.error_message = Some(if last_err.is_empty() {
                        "FFmpeg terminó con un error.".to_string()
                    } else {
                        last_err
                    });
                }
            }
        });

        Ok(output_str)
    }

    pub fn start_stream_render(
        &self,
        req: StreamStartRequestDto,
        exports_dir: &Path,
    ) -> Result<String, String> {
        self.cancel();
        let ffmpeg = self
            .ffmpeg_path
            .clone()
            .filter(|p| p.is_file())
            .ok_or_else(|| "FFmpeg nativo no disponible.".to_string())?;

        let ext = match req.format.as_str() {
            "webm" => "webm",
            "mov" => "mov",
            "mkv" => "mkv",
            "gif" => "gif",
            _ => "mp4",
        };
        let filename = format!("KidCut_Stream_{}.{}", Local::now().format("%Y%m%d_%H%M%S"), ext);
        let output_path = exports_dir.join(filename);
        let output_str = output_path.display().to_string();

        let fps = if req.fps > 0 { req.fps } else { 30 };
        let mut cmd = Command::new(&ffmpeg);
        cmd.args([
            "-y",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-r",
            &fps.to_string(),
            "-i",
            "-",
        ]);
        if let Some(ref audio) = req.audio_path {
            if Path::new(audio).is_file() {
                cmd.args(["-i", audio]);
            }
        }
        cmd.args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "18", "-pix_fmt", "yuv420p"])
            .arg(&output_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        hide_window(&mut cmd);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Error iniciando pipe FFmpeg: {}", e))?;
        let stdin = child.stdin.take();

        let mut st = self.state.lock().map_err(|_| "Mutex error".to_string())?;
        st.cancel_requested = false;
        st.stream_stdin = stdin;
        st.active_child = Some(child);
        st.status = ExportStatusDto {
            is_running: true,
            total_frames: req.total_frames,
            output_path: Some(output_str.clone()),
            speed: "1.0x".to_string(),
            ..Default::default()
        };

        Ok(output_str)
    }

    pub fn write_stream_frame(&self, bytes: &[u8]) -> Result<(), String> {
        let mut st = self.state.lock().map_err(|_| "Mutex error".to_string())?;
        if let Some(ref mut stdin) = st.stream_stdin {
            stdin
                .write_all(bytes)
                .map_err(|e| format!("Error escribiendo cuadro: {}", e))?;
            st.status.current_frame += 1;
            if st.status.total_frames > 0 {
                st.status.percent = ((st.status.current_frame as f64
                    / st.status.total_frames as f64)
                    * 100.0)
                    .min(99.0) as u32;
            }
            Ok(())
        } else {
            Err("No hay una sesión de stream-export activa.".into())
        }
    }

    pub fn finish_stream_render(&self) -> Result<Option<String>, String> {
        let (child, out_path) = {
            let mut st = self.state.lock().map_err(|_| "Mutex error".to_string())?;
            st.stream_stdin.take();
            (st.active_child.take(), st.status.output_path.clone())
        };
        if let Some(mut c) = child {
            let ok = c.wait().map(|s| s.success()).unwrap_or(false);
            if let Ok(mut st) = self.state.lock() {
                st.status.is_running = false;
                st.status.is_finished = ok;
                st.status.is_error = !ok;
                if ok {
                    st.status.percent = 100;
                }
            }
        }
        Ok(out_path)
    }
}

pub fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

fn find_ffmpeg(base_dir: &Path) -> Option<PathBuf> {
    let local = base_dir.join("ffmpeg.exe");
    if local.is_file() {
        return Some(local);
    }
    if let Some(local_appdata) = std::env::var_os("LOCALAPPDATA") {
        let winget = PathBuf::from(local_appdata).join(r"Microsoft\WinGet\Packages");
        if winget.is_dir() {
            if let Some(found) = find_file_recursive(&winget, "ffmpeg.exe", 5) {
                return Some(found);
            }
        }
    }
    let mut cmd = Command::new(if cfg!(windows) { "where.exe" } else { "which" });
    cmd.arg("ffmpeg").stdout(Stdio::piped()).stderr(Stdio::null());
    hide_window(&mut cmd);
    if let Ok(out) = cmd.output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let p = PathBuf::from(line.trim());
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn find_ffprobe(ffmpeg: Option<&Path>, base_dir: &Path) -> Option<PathBuf> {
    if let Some(ff) = ffmpeg {
        if let Some(dir) = ff.parent() {
            let probe = dir.join(if cfg!(windows) { "ffprobe.exe" } else { "ffprobe" });
            if probe.is_file() {
                return Some(probe);
            }
        }
    }
    let local = base_dir.join(if cfg!(windows) { "ffprobe.exe" } else { "ffprobe" });
    if local.is_file() {
        return Some(local);
    }
    None
}

fn find_file_recursive(dir: &Path, target: &str, max_depth: usize) -> Option<PathBuf> {
    if max_depth == 0 {
        return None;
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.file_name().is_some_and(|n| n.eq_ignore_ascii_case(target)) {
            return Some(path);
        } else if path.is_dir() {
            if let Some(found) = find_file_recursive(&path, target, max_depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

fn parse_kv_token(line: &str, key: &str) -> Option<String> {
    let idx = line.find(key)?;
    let rest = line[idx + key.len()..].trim_start();
    let tok = rest.split_whitespace().next()?;
    Some(tok.to_string())
}

fn parse_kv_u64(line: &str, key: &str) -> Option<u64> {
    parse_kv_token(line, key)?.parse::<u64>().ok()
}

fn parse_kv_f64(line: &str, key: &str) -> Option<f64> {
    parse_kv_token(line, key)?.parse::<f64>().ok()
}
