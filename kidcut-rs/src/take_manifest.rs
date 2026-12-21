use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use chrono::Local;

use crate::dto::TakeManifestDto;
use crate::ffmpeg::{hide_window, FfmpegEngine};
use crate::voice_dsp;

pub fn manifest_path(scratch_dir: &Path, stamp: &str) -> PathBuf {
    scratch_dir.join(format!("rec_{}.json", stamp))
}

pub fn save_manifest(scratch_dir: &Path, manifest: &TakeManifestDto) -> std::io::Result<PathBuf> {
    fs::create_dir_all(scratch_dir)?;
    let path = manifest_path(scratch_dir, &manifest.stamp);
    let json = serde_json::to_string_pretty(manifest)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    fs::write(&path, json)?;
    Ok(path)
}

pub fn load_manifest(path: &Path) -> Option<TakeManifestDto> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn find_orphaned_manifests(scratch_dir: &Path) -> Vec<(PathBuf, TakeManifestDto)> {
    let Ok(entries) = fs::read_dir(scratch_dir) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("rec_") && name.ends_with(".json") && p.is_file() {
            if let Some(m) = load_manifest(&p) {
                found.push((p, m));
            }
        }
    }
    found
}

/// Stitches take segments and optional sys/mic WAV tracks into a finalized MP4,
/// applying FFT-tuned voice enhancement on the microphone track when enabled.
pub fn finish_manifest(
    engine: &FfmpegEngine,
    manifest: &TakeManifestDto,
    scratch_dir: &Path,
    recordings_dir: &Path,
) -> Result<String, String> {
    let ffmpeg = engine
        .ffmpeg_path
        .as_ref()
        .ok_or_else(|| "FFmpeg no disponible.".to_string())?;

    let valid_segments: Vec<&String> = manifest
        .segments
        .iter()
        .filter(|s| Path::new(s).is_file())
        .collect();
    if valid_segments.is_empty() {
        return Err("No se encontraron segmentos de video válidos.".to_string());
    }

    fs::create_dir_all(recordings_dir).map_err(|e| e.to_string())?;
    let out_file = recordings_dir.join(format!("Grabacion_{}.mp4", manifest.stamp));

    let mut args: Vec<String> = vec!["-y".into(), "-hide_banner".into(), "-loglevel".into(), "error".into()];

    // Single segment vs concat list
    let concat_list_path = if valid_segments.len() > 1 {
        let list_path = scratch_dir.join(format!("concat_{}.txt", manifest.stamp));
        let content = valid_segments
            .iter()
            .map(|s| format!("file '{}'", s.replace('\'', "'\\''")))
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&list_path, content).map_err(|e| e.to_string())?;
        args.extend(["-f".into(), "concat".into(), "-safe".into(), "0".into(), "-i".into()]);
        args.push(list_path.display().to_string());
        Some(list_path)
    } else {
        args.push("-i".into());
        args.push(valid_segments[0].clone());
        None
    };

    let sys_wav = manifest
        .sys_wav
        .as_ref()
        .filter(|p| Path::new(p).is_file())
        .cloned();
    let mic_wav = manifest
        .mic_wav
        .as_ref()
        .filter(|p| Path::new(p).is_file())
        .cloned();

    let mut next_idx = 1usize;
    let sys_idx = sys_wav.as_ref().map(|p| {
        args.push("-i".into());
        args.push(p.clone());
        let i = next_idx;
        next_idx += 1;
        i
    });
    let mic_idx = mic_wav.as_ref().map(|p| {
        args.push("-i".into());
        args.push(p.clone());
        let i = next_idx;
        next_idx += 1;
        i
    });
    let _ = next_idx;

    let mut filter_parts = Vec::new();
    let mut audio_out_label: Option<&'static str> = None;

    match (sys_idx, mic_idx) {
        (Some(si), Some(mi)) => {
            let mic_chain = if manifest.enhance_voice {
                let f = voice_dsp::build_voice_filter(Path::new(mic_wav.as_ref().unwrap()));
                format!("[{}:a]{}[mic]", mi, f)
            } else {
                format!("[{}:a]anull[mic]", mi)
            };
            filter_parts.push(mic_chain);
            filter_parts.push(format!("[{}:a][mic]amix=inputs=2:duration=longest[amix]", si));
            audio_out_label = Some("amix");
        }
        (Some(si), None) => {
            filter_parts.push(format!("[{}:a]anull[amix]", si));
            audio_out_label = Some("amix");
        }
        (None, Some(mi)) => {
            if manifest.enhance_voice {
                let f = voice_dsp::build_voice_filter(Path::new(mic_wav.as_ref().unwrap()));
                filter_parts.push(format!("[{}:a]{}[amix]", mi, f));
            } else {
                filter_parts.push(format!("[{}:a]anull[amix]", mi));
            }
            audio_out_label = Some("amix");
        }
        (None, None) => {}
    }

    if !filter_parts.is_empty() {
        args.push("-filter_complex".into());
        args.push(filter_parts.join(";"));
        args.extend(["-map".into(), "0:v".into()]);
        if let Some(lbl) = audio_out_label {
            args.extend(["-map".into(), format!("[{}]", lbl)]);
        }
        args.extend(["-c:a".into(), "aac".into(), "-b:a".into(), "192k".into()]);
    }

    args.extend([
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        "veryfast".into(),
        "-crf".into(),
        "18".into(),
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-movflags".into(),
        "+faststart".into(),
        out_file.display().to_string(),
    ]);

    let mut cmd = Command::new(ffmpeg);
    cmd.args(&args)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    hide_window(&mut cmd);

    let output = cmd.output().map_err(|e| e.to_string())?;
    if let Some(lp) = concat_list_path {
        let _ = fs::remove_file(lp);
    }

    if output.status.success() {
        Ok(out_file.display().to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

pub fn create_manifest(stamp: String, fps: u32, segment: String, enhance_voice: bool) -> TakeManifestDto {
    TakeManifestDto {
        stamp,
        fps,
        segments: vec![segment],
        segment_starts: vec![0.0],
        sys_wav: None,
        mic_wav: None,
        enhance_voice,
        created_at: Local::now().to_rfc3339(),
    }
}
