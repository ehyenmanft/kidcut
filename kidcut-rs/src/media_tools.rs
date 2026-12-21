use std::path::Path;
use std::process::{Command, Stdio};

use chrono::Local;

use crate::ffmpeg::{hide_window, FfmpegEngine};

/// Conversion format specification: (output extension, ffmpeg arguments slice).
pub fn convert_spec(format: &str) -> Option<(&'static str, &'static [&'static str])> {
    match format {
        "mp4" => Some((
            ".mp4",
            &["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart"],
        )),
        "mp4-h265" => Some((
            ".mp4",
            &["-c:v", "libx265", "-preset", "medium", "-crf", "22", "-pix_fmt", "yuv420p", "-tag:v", "hvc1", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart"],
        )),
        "webm" => Some((
            ".webm",
            &["-c:v", "libvpx-vp9", "-crf", "30", "-b:v", "0", "-row-mt", "1", "-deadline", "good", "-cpu-used", "4", "-c:a", "libopus", "-b:a", "160k"],
        )),
        "mkv" => Some((".mkv", &["-map", "0", "-c", "copy"])),
        "mov" => Some((
            ".mov",
            &["-c:v", "libx264", "-preset", "medium", "-crf", "18", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k"],
        )),
        "avi" => Some((
            ".avi",
            &["-c:v", "mpeg4", "-q:v", "2", "-c:a", "libmp3lame", "-q:a", "2"],
        )),
        "gif" => Some((
            ".gif",
            &["-vf", "fps=15,scale='min(960,iw)':-2:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse", "-loop", "0"],
        )),
        "webp-anim" => Some((
            ".webp",
            &["-vf", "fps=15,scale='min(960,iw)':-2", "-c:v", "libwebp_anim", "-quality", "80", "-loop", "0", "-an"],
        )),
        "mp3" => Some((".mp3", &["-vn", "-c:a", "libmp3lame", "-q:a", "2"])),
        "wav" => Some((".wav", &["-vn", "-c:a", "pcm_s16le"])),
        "m4a" => Some((".m4a", &["-vn", "-c:a", "aac", "-b:a", "192k"])),
        "flac" => Some((".flac", &["-vn", "-c:a", "flac"])),
        "ogg" => Some((".ogg", &["-vn", "-c:a", "libvorbis", "-q:a", "6"])),
        "png" => Some((".png", &["-frames:v", "1"])),
        "jpg" => Some((".jpg", &["-frames:v", "1", "-q:v", "2"])),
        "webp" => Some((".webp", &["-frames:v", "1", "-c:v", "libwebp", "-quality", "90"])),
        "bmp" => Some((".bmp", &["-frames:v", "1"])),
        "tiff" => Some((".tiff", &["-frames:v", "1"])),
        "avif" => Some((
            ".avif",
            &["-frames:v", "1", "-c:v", "libaom-av1", "-still-picture", "1", "-crf", "28"],
        )),
        _ => None,
    }
}

pub fn probe_duration(engine: &FfmpegEngine, path: &Path) -> f64 {
    let Some(ref probe) = engine.ffprobe_path else {
        return 0.0;
    };
    let mut cmd = Command::new(probe);
    cmd.args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0"])
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    hide_window(&mut cmd);
    if let Ok(out) = cmd.output() {
        let s = String::from_utf8_lossy(&out.stdout);
        if let Ok(d) = s.trim().parse::<f64>() {
            if d > 0.0 {
                return d;
            }
        }
    }

    // Fallback for unfinalized capture files: inspect last video packet PTS
    let mut pkt_cmd = Command::new(probe);
    pkt_cmd
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "packet=pts_time",
            "-of",
            "csv=p=0",
        ])
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    hide_window(&mut pkt_cmd);
    if let Ok(out) = pkt_cmd.output() {
        let mut last = 0.0_f64;
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if let Ok(d) = line.trim().trim_end_matches(',').parse::<f64>() {
                last = last.max(d);
            }
        }
        return last;
    }
    0.0
}

pub fn count_audio_streams(engine: &FfmpegEngine, path: &Path) -> usize {
    let Some(ref probe) = engine.ffprobe_path else {
        return 0;
    };
    let mut cmd = Command::new(probe);
    cmd.args([
        "-v",
        "error",
        "-select_streams",
        "a",
        "-show_entries",
        "stream=index",
        "-of",
        "csv=p=0",
    ])
    .arg(path)
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
    hide_window(&mut cmd);
    cmd.output()
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count()
        })
        .unwrap_or(0)
}

pub fn extract_audio_stream(
    engine: &FfmpegEngine,
    input: &Path,
    stream_index: usize,
    output_wav: &Path,
) -> Result<(), String> {
    let ffmpeg = engine
        .ffmpeg_path
        .as_ref()
        .ok_or_else(|| "FFmpeg no disponible.".to_string())?;
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-y", "-hide_banner", "-loglevel", "error", "-i"])
        .arg(input)
        .args([
            "-map",
            &format!("0:a:{}", stream_index),
            "-vn",
            "-ac",
            "2",
            "-ar",
            "48000",
            "-c:a",
            "pcm_s16le",
        ])
        .arg(output_wav)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    hide_window(&mut cmd);

    let out = cmd.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn convert_media(
    engine: &FfmpegEngine,
    input: &Path,
    format: &str,
    exports_dir: &Path,
) -> Result<String, String> {
    let (ext, ff_args) =
        convert_spec(format).ok_or_else(|| format!("Formato no soportado: {}", format))?;
    if !input.is_file() {
        return Err("Archivo no encontrado.".to_string());
    }
    let ffmpeg = engine
        .ffmpeg_path
        .as_ref()
        .ok_or_else(|| "FFmpeg no disponible.".to_string())?;

    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("media");
    let out_name = format!(
        "{}_{}_{}{}",
        stem,
        format,
        Local::now().format("%H%M%S"),
        ext
    );
    let output_path = exports_dir.join(out_name);

    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-y", "-hide_banner", "-loglevel", "error", "-i"])
        .arg(input)
        .args(ff_args)
        .arg(&output_path)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    hide_window(&mut cmd);

    let out = cmd.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(output_path.display().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() {
            "FFmpeg no pudo convertir el archivo.".to_string()
        } else {
            err
        })
    }
}
