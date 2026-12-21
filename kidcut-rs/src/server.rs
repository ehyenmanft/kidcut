use std::io::SeekFrom;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use sysinfo::{Pid, ProcessesToUpdate, System};
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;
use tower_http::cors::{Any, CorsLayer};

use crate::config::AppPaths;
use crate::dto::{CameraStyleDto, ConvertRequestDto, StreamStartRequestDto, TimelineExportDto};
use crate::ffmpeg::FfmpegEngine;
use crate::kidnoez::{self, KidNoezConfig};
use crate::launcher::reveal_in_explorer;
use crate::media_tools;
use crate::overlay;
use crate::recorder::{RegionRect, ScreenRecorder};
use crate::security::{resolve_safe_static_path, sanitize_filename};
use crate::segmenter;

#[derive(Clone)]
pub struct AppState {
    pub paths: Arc<AppPaths>,
    pub ffmpeg: FfmpegEngine,
    pub recorder: ScreenRecorder,
    pub editor_url: String,
}

pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/ping", get(api_ping))
        .route("/api/file", get(api_file))
        .route("/api/pick-file", get(api_pick_file))
        .route("/api/upload-media", post(api_upload_media))
        .route("/api/export", post(api_export))
        .route("/api/export/progress", get(api_export_progress))
        .route("/api/export/cancel", post(api_export_cancel))
        .route("/api/open-output", post(api_open_output))
        .route("/api/stream-export/start", post(api_stream_start))
        .route("/api/stream-export/frame", post(api_stream_frame))
        .route("/api/stream-export/finish", post(api_stream_finish))
        .route("/api/system/stats", get(api_system_stats))
        .route("/api/recordings", get(api_recordings))
        .route("/api/probe", get(api_probe))
        .route("/api/extract-audio", get(api_extract_audio))
        .route("/api/convert", post(api_convert))
        .route("/api/record/start", post(api_record_start))
        .route("/api/record/stop", post(api_record_stop))
        .route(
            "/api/record/region",
            get(api_get_region)
                .post(api_set_region)
                .delete(api_clear_region),
        )
        .route("/api/record/recover", post(api_record_recover))
        .route("/api/audio/devices", get(api_audio_devices))
        .route(
            "/api/kidnoez/config",
            get(api_get_kidnoez_config).post(api_set_kidnoez_config),
        )
        .route("/api/kidnoez/presets", get(api_kidnoez_presets))
        .route("/api/screenshot", post(api_screenshot))
        .route("/api/overlay/show", post(api_overlay_show))
        .route("/api/reveal", post(api_reveal))
        .route("/api/camera/style", get(api_get_camera_style).post(api_set_camera_style))
        .route("/api/camera/segmenter", get(api_camera_segmenter))
        .route("/api/camera/open-studio", post(api_camera_open_studio))
        .route("/api/camera/close-bubble", post(api_camera_close_bubble))
        .fallback(serve_static)
        .layer(cors)
        .with_state(state)
}

async fn api_ping(State(state): State<AppState>) -> impl IntoResponse {
    let seg = segmenter::inspect_segmenter(&state.paths.base_dir);
    Json(json!({
        "status": "ok",
        "native": true,
        "engine": "rust",
        "version": env!("CARGO_PKG_VERSION"),
        "ffmpeg": state.ffmpeg.is_available(),
        "ffmpegPath": state.ffmpeg.ffmpeg_path_str(),
        "segmenterAvailable": seg.available,
        "exportsDir": state.paths.exports_dir.display().to_string(),
    }))
}

#[derive(Deserialize)]
struct PathQuery {
    path: Option<String>,
}

async fn api_file(
    Query(q): Query<PathQuery>,
    headers: HeaderMap,
) -> Response {
    let Some(ref raw_path) = q.path else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let path = PathBuf::from(raw_path);
    if !path.is_file() {
        return StatusCode::NOT_FOUND.into_response();
    }

    serve_file_with_ranges(&path, &headers).await
}

async fn serve_file_with_ranges(path: &Path, headers: &HeaderMap) -> Response {
    let Ok(mut file) = File::open(path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(meta) = file.metadata().await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let len = meta.len();
    let mime = mime_guess::from_path(path).first_or_octet_stream();

    let (start, end, is_partial) = if let Some(range_val) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        if let Ok(ranges) = http_range_header::parse_range_header(range_val) {
            match ranges.validate(len) {
                Ok(validated) if !validated.is_empty() => {
                    let r = &validated[0];
                    (*r.start(), *r.end(), true)
                }
                _ => {
                    return Response::builder()
                        .status(StatusCode::RANGE_NOT_SATISFIABLE)
                        .header(header::CONTENT_RANGE, format!("bytes */{}", len))
                        .body(Body::empty())
                        .unwrap();
                }
            }
        } else {
            (0, len.saturating_sub(1), false)
        }
    } else {
        (0, len.saturating_sub(1), false)
    };

    if len == 0 {
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, mime.as_ref())
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::CONTENT_LENGTH, 0)
            .body(Body::empty())
            .unwrap();
    }

    let chunk_len = end - start + 1;
    if file.seek(SeekFrom::Start(start)).await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    let stream = ReaderStream::new(file.take(chunk_len));

    let mut builder = Response::builder()
        .status(if is_partial {
            StatusCode::PARTIAL_CONTENT
        } else {
            StatusCode::OK
        })
        .header(header::CONTENT_TYPE, mime.as_ref())
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, chunk_len);

    if is_partial {
        builder = builder.header(
            header::CONTENT_RANGE,
            format!("bytes {}-{}/{}", start, end, len),
        );
    }

    builder.body(Body::from_stream(stream)).unwrap()
}

async fn api_pick_file() -> impl IntoResponse {
    let picked = tokio::task::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("KidCut - Seleccionar Archivo Multimedia")
            .add_filter(
                "Archivos Multimedia",
                &[
                    "mp4", "webm", "mov", "mkv", "avi", "mp3", "wav", "ogg", "aac", "m4a", "flac",
                    "png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff",
                ],
            )
            .add_filter("Videos", &["mp4", "webm", "mov", "mkv", "avi"])
            .add_filter("Audio", &["mp3", "wav", "ogg", "aac", "m4a", "flac"])
            .add_filter("Imágenes", &["png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff"])
            .pick_file()
    })
    .await
    .ok()
    .flatten();

    if let Some(p) = picked {
        let file_name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        Json(json!({
            "success": true,
            "filePath": p.display().to_string(),
            "fileName": file_name,
        }))
    } else {
        Json(json!({ "success": false, "cancelled": true }))
    }
}

#[derive(Deserialize)]
struct UploadQuery {
    name: Option<String>,
}

async fn api_upload_media(
    State(state): State<AppState>,
    Query(q): Query<UploadQuery>,
    body: axum::body::Bytes,
) -> Response {
    let raw_name = q
        .name
        .unwrap_or_else(|| format!("media_{}.dat", chrono::Utc::now().timestamp_millis()));
    let safe_name = sanitize_filename(&raw_name);
    let save_path = state.paths.scratch_dir.join(&safe_name);

    match tokio::fs::write(&save_path, &body).await {
        Ok(()) => Json(json!({
            "success": true,
            "filePath": save_path.display().to_string(),
            "fileName": safe_name,
        }))
        .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn api_export(
    State(state): State<AppState>,
    Json(timeline): Json<TimelineExportDto>,
) -> Response {
    match state
        .ffmpeg
        .start_render_from_timeline(timeline, &state.paths.exports_dir)
    {
        Ok(out) => Json(json!({
            "success": true,
            "message": "Exportación nativa Rust/FFmpeg iniciada en segundo plano.",
            "outputPath": out,
        }))
        .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "error": err })),
        )
            .into_response(),
    }
}

async fn api_export_progress(State(state): State<AppState>) -> impl IntoResponse {
    Json(state.ffmpeg.get_status())
}

async fn api_export_cancel(State(state): State<AppState>) -> impl IntoResponse {
    state.ffmpeg.cancel();
    Json(json!({ "success": true, "message": "Cancelado." }))
}

async fn api_open_output(State(state): State<AppState>) -> impl IntoResponse {
    let target = state
        .ffmpeg
        .output_path()
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .unwrap_or_else(|| state.paths.exports_dir.clone());

    match reveal_in_explorer(&target, &state.paths.exports_dir) {
        Ok(()) => Json(json!({ "success": true })),
        Err(e) => Json(json!({ "success": false, "error": e.to_string() })),
    }
}

async fn api_stream_start(
    State(state): State<AppState>,
    Json(req): Json<StreamStartRequestDto>,
) -> Response {
    match state
        .ffmpeg
        .start_stream_render(req, &state.paths.exports_dir)
    {
        Ok(out) => Json(json!({ "success": true, "outputPath": out })).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "error": err })),
        )
            .into_response(),
    }
}

async fn api_stream_frame(
    State(state): State<AppState>,
    body: axum::body::Bytes,
) -> Response {
    match state.ffmpeg.write_stream_frame(&body) {
        Ok(()) => Json(json!({ "success": true })).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "error": err })),
        )
            .into_response(),
    }
}

async fn api_stream_finish(State(state): State<AppState>) -> Response {
    match state.ffmpeg.finish_stream_render() {
        Ok(out) => Json(json!({ "success": true, "outputPath": out })).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "error": err })),
        )
            .into_response(),
    }
}

async fn api_system_stats(State(state): State<AppState>) -> impl IntoResponse {
    let mut sys = System::new();
    let self_pid = Pid::from_u32(std::process::id());
    let mut pids = vec![self_pid];
    let ff_pid = state.ffmpeg.active_pid().map(Pid::from_u32);
    if let Some(p) = ff_pid {
        pids.push(p);
    }
    sys.refresh_processes(ProcessesToUpdate::Some(&pids), true);

    let app_ram_mb = sys
        .process(self_pid)
        .map(|p| p.memory() / (1024 * 1024))
        .unwrap_or(0);
    let ffmpeg_ram_mb = ff_pid
        .and_then(|p| sys.process(p))
        .map(|p| p.memory() / (1024 * 1024))
        .unwrap_or(0);

    Json(json!({
        "kidcutRamMb": app_ram_mb,
        "ffmpegRamMb": ffmpeg_ram_mb,
        "totalRamMb": app_ram_mb + ffmpeg_ram_mb,
    }))
}

async fn api_recordings(State(state): State<AppState>) -> impl IntoResponse {
    let (is_recording, is_processing, last_output, last_error) = state.recorder.status();
    let items = state.recorder.list_recordings();
    Json(json!({
        "success": true,
        "folder": state.recorder.recordings_dir().display().to_string(),
        "isRecording": is_recording,
        "isProcessing": is_processing,
        "lastOutput": last_output,
        "lastError": last_error,
        "items": items,
    }))
}

async fn api_probe(
    State(state): State<AppState>,
    Query(q): Query<PathQuery>,
) -> Response {
    let Some(ref raw_path) = q.path else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "error": "Parámetro path requerido." })),
        )
            .into_response();
    };
    let path = PathBuf::from(raw_path);
    if !path.is_file() {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "error": "Archivo no encontrado." })),
        )
            .into_response();
    }

    let ff = state.ffmpeg.clone();
    let res = tokio::task::spawn_blocking(move || {
        let dur = media_tools::probe_duration(&ff, &path);
        let streams = media_tools::count_audio_streams(&ff, &path);
        (dur, streams)
    })
    .await
    .unwrap_or((0.0, 0));

    Json(json!({
        "success": true,
        "duration": res.0,
        "audioStreams": res.1,
    }))
    .into_response()
}

#[derive(Deserialize)]
struct ExtractAudioQuery {
    path: Option<String>,
    stream: Option<usize>,
}

async fn api_extract_audio(
    State(state): State<AppState>,
    Query(q): Query<ExtractAudioQuery>,
) -> Response {
    let Some(ref raw_path) = q.path else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "error": "Parámetro path requerido." })),
        )
            .into_response();
    };
    let input = PathBuf::from(raw_path);
    if !input.is_file() {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "error": "Archivo no encontrado." })),
        )
            .into_response();
    }
    let stream_idx = q.stream.unwrap_or(0);
    let wav_path = state.paths.scratch_dir.join(format!(
        "audio_{}_{}.wav",
        chrono::Utc::now().timestamp_millis(),
        stream_idx
    ));
    let wav_out = wav_path.clone();
    let ff = state.ffmpeg.clone();

    let result = tokio::task::spawn_blocking(move || {
        media_tools::extract_audio_stream(&ff, &input, stream_idx, &wav_out)
    })
    .await;

    match result {
        Ok(Ok(())) => Json(json!({
            "success": true,
            "filePath": wav_path.display().to_string(),
        }))
        .into_response(),
        Ok(Err(err)) => Json(json!({ "success": false, "error": err })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn api_convert(
    State(state): State<AppState>,
    Json(req): Json<ConvertRequestDto>,
) -> Response {
    if media_tools::convert_spec(&req.format).is_none() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "error": format!("Formato no soportado: {}", req.format) })),
        )
            .into_response();
    }
    let input = PathBuf::from(&req.path);
    if !input.is_file() {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "error": "Archivo no encontrado." })),
        )
            .into_response();
    }
    let ff = state.ffmpeg.clone();
    let exports_dir = state.paths.exports_dir.clone();
    let fmt = req.format.clone();
    let result = tokio::task::spawn_blocking(move || {
        media_tools::convert_media(&ff, &input, &fmt, &exports_dir)
    })
    .await;

    match result {
        Ok(Ok(out)) => Json(json!({ "success": true, "outputPath": out })).into_response(),
        Ok(Err(err)) => Json(json!({ "success": false, "error": err })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct RecordStartQuery {
    fps: Option<u32>,
    sys: Option<String>,
    mic: Option<String>,
    cam: Option<String>,
    enhance: Option<String>,
}

async fn api_record_start(
    State(state): State<AppState>,
    Query(q): Query<RecordStartQuery>,
) -> impl IntoResponse {
    let fps = match q.fps {
        Some(60) => 60,
        _ => 30,
    };
    let capture_sys = q.sys.as_deref() != Some("0");
    let capture_mic = q.mic.as_deref() != Some("0");
    let capture_cam = q.cam.as_deref() == Some("1");
    let enhance_voice = q.enhance.as_deref() != Some("0");
    let ff = state.ffmpeg.clone();
    let rec = state.recorder.clone();
    match tokio::task::spawn_blocking(move || {
        rec.start_with_options(&ff, fps, capture_sys, capture_mic, capture_cam, enhance_voice)
    })
    .await
    {
        Ok(Ok(())) => Json(json!({ "success": true })),
        Ok(Err(err)) => Json(json!({ "success": false, "warning": err })),
        Err(e) => Json(json!({ "success": false, "warning": e.to_string() })),
    }
}

async fn api_record_stop(State(state): State<AppState>) -> impl IntoResponse {
    state.recorder.stop();
    Json(json!({ "success": true }))
}

async fn api_get_region(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({ "success": true, "region": state.recorder.get_region() }))
}

async fn api_set_region(
    State(state): State<AppState>,
    Json(rect): Json<RegionRect>,
) -> Response {
    match state.recorder.set_region(Some(rect)) {
        Some(norm) => Json(json!({ "success": true, "region": norm })).into_response(),
        None => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "error": "La región debe ser de al menos 16x16 píxeles." })),
        )
            .into_response(),
    }
}

async fn api_clear_region(State(state): State<AppState>) -> impl IntoResponse {
    state.recorder.set_region(None);
    Json(json!({ "success": true, "region": serde_json::Value::Null }))
}

async fn api_record_recover(State(state): State<AppState>) -> impl IntoResponse {
    let ff = state.ffmpeg.clone();
    let rec = state.recorder.clone();
    let recovered = tokio::task::spawn_blocking(move || rec.recover_orphaned_takes(&ff))
        .await
        .unwrap_or_default();
    Json(json!({ "success": true, "recovered": recovered }))
}

async fn api_audio_devices(State(state): State<AppState>) -> impl IntoResponse {
    let ff = state.ffmpeg.clone();
    let devices = tokio::task::spawn_blocking(move || kidnoez::list_dshow_devices(&ff))
        .await
        .unwrap_or_default();
    Json(json!({ "success": true, "video": devices.video, "audio": devices.audio }))
}

async fn api_get_kidnoez_config(State(state): State<AppState>) -> impl IntoResponse {
    let cfg = KidNoezConfig::load_from(&state.paths.kidnoez_ini).unwrap_or_default();
    Json(json!({ "success": true, "config": cfg }))
}

async fn api_set_kidnoez_config(
    State(state): State<AppState>,
    Json(cfg): Json<KidNoezConfig>,
) -> Response {
    match cfg.save_to(&state.paths.kidnoez_ini) {
        Ok(()) => Json(json!({ "success": true, "config": cfg })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn api_kidnoez_presets() -> impl IntoResponse {
    Json(json!({ "success": true, "presets": kidnoez::eq_presets() }))
}

async fn api_screenshot(State(state): State<AppState>) -> Response {
    let ff = state.ffmpeg.clone();
    let rec = state.recorder.clone();
    match tokio::task::spawn_blocking(move || rec.take_screenshot(&ff)).await {
        Ok(Ok(file_path)) => Json(json!({ "success": true, "filePath": file_path })).into_response(),
        Ok(Err(err)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "error": err })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn api_overlay_show(State(state): State<AppState>) -> impl IntoResponse {
    overlay::show_overlay(
        Arc::clone(&state.paths),
        state.ffmpeg.clone(),
        state.recorder.clone(),
        state.editor_url.clone(),
    );
    Json(json!({ "success": true }))
}

async fn api_reveal(
    State(state): State<AppState>,
    Query(q): Query<PathQuery>,
) -> impl IntoResponse {
    if let Some(ref raw) = q.path {
        let target = PathBuf::from(raw);
        let _ = reveal_in_explorer(&target, &state.paths.exports_dir);
    }
    Json(json!({ "success": true }))
}

async fn api_get_camera_style(State(state): State<AppState>) -> impl IntoResponse {
    match state.paths.load_camera_style() {
        Some(style) => Json(json!({ "success": true, "style": style })),
        None => Json(json!({ "success": false, "style": serde_json::Value::Null })),
    }
}

async fn api_set_camera_style(
    State(state): State<AppState>,
    Json(style): Json<CameraStyleDto>,
) -> Response {
    let clean = segmenter::normalize_camera_style(style);
    match state.paths.save_camera_style(&clean) {
        Ok(()) => Json(json!({ "success": true, "style": clean })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn api_camera_segmenter(State(state): State<AppState>) -> impl IntoResponse {
    let status = segmenter::inspect_segmenter(&state.paths.base_dir);
    Json(json!({
        "success": true,
        "segmenter": status,
        "shapes": segmenter::CAMERA_SHAPES,
        "borders": segmenter::CAMERA_BORDERS,
        "filters": segmenter::CAMERA_FILTERS,
    }))
}

async fn api_camera_open_studio(State(state): State<AppState>) -> impl IntoResponse {
    #[cfg(windows)]
    {
        if overlay::HANDLE_BUBBLE_EXTERNALLY.load(std::sync::atomic::Ordering::Relaxed) {
            overlay::REQUEST_OPEN_STUDIO.store(true, std::sync::atomic::Ordering::Relaxed);
        } else {
            let url = format!("{}?open=camera&config=1", state.editor_url);
            crate::launcher::open_in_browser_sized(&url, 780, 680);
        }
    }
    #[cfg(not(windows))]
    {
        let url = format!("{}?open=camera&config=1", state.editor_url);
        crate::launcher::open_in_browser_sized(&url, 780, 680);
    }
    Json(json!({ "success": true }))
}

async fn api_camera_close_bubble() -> impl IntoResponse {
    #[cfg(windows)]
    overlay::REQUEST_CLOSE_BUBBLE.store(true, std::sync::atomic::Ordering::Relaxed);
    Json(json!({ "success": true }))
}

async fn serve_static(State(state): State<AppState>, uri: Uri) -> Response {
    let raw_path = uri.path();
    let req_path = if raw_path == "/" || raw_path.is_empty() {
        "/index.html"
    } else {
        raw_path
    };

    let target = resolve_safe_static_path(&state.paths.dist_dir, req_path)
        .or_else(|| resolve_safe_static_path(&state.paths.dist_dir, "/index.html"));

    let Some(file_path) = target else {
        return (StatusCode::NOT_FOUND, "dist/index.html no encontrado").into_response();
    };

    match tokio::fs::read(&file_path).await {
        Ok(bytes) => {
            let ext = file_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let mime = match ext.as_str() {
                "mjs" | "js" => "application/javascript; charset=utf-8".to_string(),
                "wasm" => "application/wasm".to_string(),
                "onnx" => "application/octet-stream".to_string(),
                _ => mime_guess::from_path(&file_path)
                    .first_or_octet_stream()
                    .to_string(),
            };
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime)
                .header(header::CACHE_CONTROL, "no-cache")
                .body(Body::from(bytes))
                .unwrap()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
