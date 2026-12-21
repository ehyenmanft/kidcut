use std::f64::consts::PI;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use http_body_util_fallback::{read_body_bytes, send};
use kidcut::config::AppPaths;
use kidcut::dto::{ClipExportDto, TimelineExportDto};
use kidcut::ffmpeg::FfmpegEngine;
use kidcut::kidnoez::{self, KidNoezConfig};
use kidcut::media_tools;
use kidcut::recorder::{RegionRect, ScreenRecorder};
use kidcut::security::{resolve_safe_static_path, sanitize_filename};
use kidcut::server::{build_router, AppState};
use kidcut::voice_dsp::{build_ffmpeg_eq_filter, build_voice_filter_from_analysis, fft_in_place, Biquad, MicAnalysis};
use serde_json::Value;

fn test_state() -> AppState {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let id = SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("kidcut_test_{}_{}", std::process::id(), id));
    let dist = tmp.join("dist");
    let _ = std::fs::create_dir_all(&dist);
    let _ = std::fs::write(dist.join("index.html"), "<h1>KidCut Test</h1>");
    let _ = std::fs::write(dist.join("sample.bin"), b"0123456789ABCDEF");

    let paths = Arc::new(AppPaths::resolve(Some(dist)));
    let ffmpeg = FfmpegEngine::initialize(&paths.base_dir);
    let recorder = ScreenRecorder::new(paths.recordings_dir.clone(), paths.scratch_dir.clone());
    AppState {
        paths,
        ffmpeg,
        recorder,
        editor_url: "http://127.0.0.1:5173/".to_string(),
    }
}

#[tokio::test]
async fn test_api_ping_returns_rust_ok() {
    let app = build_router(test_state());
    let resp = send(
        app,
        Request::builder().uri("/api/ping").body(Body::empty()).unwrap(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = read_body_bytes(resp).await;
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["status"], "ok");
    assert_eq!(json["native"], true);
    assert_eq!(json["engine"], "rust");
}

#[tokio::test]
async fn test_api_system_stats_and_recordings() {
    let app = build_router(test_state());
    let stats = send(
        app.clone(),
        Request::builder()
            .uri("/api/system/stats")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(stats.status(), StatusCode::OK);
    let sjson: Value = serde_json::from_slice(&read_body_bytes(stats).await).unwrap();
    assert!(sjson["totalRamMb"].as_u64().is_some());

    let recs = send(
        app,
        Request::builder()
            .uri("/api/recordings")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(recs.status(), StatusCode::OK);
    let rjson: Value = serde_json::from_slice(&read_body_bytes(recs).await).unwrap();
    assert_eq!(rjson["success"], true);
    assert!(rjson["items"].is_array());
}

#[tokio::test]
async fn test_api_file_http_range_206_and_416() {
    let state = test_state();
    let sample = state.paths.dist_dir.join("sample.bin");
    let encoded = percent_encoding::utf8_percent_encode(
        &sample.display().to_string(),
        percent_encoding::NON_ALPHANUMERIC,
    )
    .to_string();
    let app = build_router(state);

    let resp = send(
        app.clone(),
        Request::builder()
            .uri(format!("/api/file?path={}", encoded))
            .header(header::RANGE, "bytes=2-5")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        resp.headers().get(header::CONTENT_RANGE).unwrap(),
        "bytes 2-5/16"
    );
    assert_eq!(&read_body_bytes(resp).await[..], b"2345");

    let oob = send(
        app,
        Request::builder()
            .uri(format!("/api/file?path={}", encoded))
            .header(header::RANGE, "bytes=100-200")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(oob.status(), StatusCode::RANGE_NOT_SATISFIABLE);
}

#[tokio::test]
async fn test_api_upload_media_sanitizes_traversal() {
    let state = test_state();
    let app = build_router(state.clone());

    let resp = send(
        app,
        Request::builder()
            .method("POST")
            .uri("/api/upload-media?name=..%2F..%2Fevil_test.txt")
            .body(Body::from("hello"))
            .unwrap(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let json: Value = serde_json::from_slice(&read_body_bytes(resp).await).unwrap();
    assert_eq!(json["success"], true);
    assert_eq!(json["fileName"], "evil_test.txt");
    let saved = PathBuf::from(json["filePath"].as_str().unwrap());
    assert!(saved.starts_with(&state.paths.scratch_dir));
    let _ = std::fs::remove_file(saved);
}

#[tokio::test]
async fn test_api_convert_rejects_unknown_format() {
    let app = build_router(test_state());
    let resp = send(
        app,
        Request::builder()
            .method("POST")
            .uri("/api/convert")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"path":"foo.mp4","format":"bogus_fmt"}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[test]
fn test_ffmpeg_dimensions_and_timeline_args() {
    assert_eq!(FfmpegEngine::compute_dimensions("16:9", "1080"), (1920, 1080));
    assert_eq!(FfmpegEngine::compute_dimensions("9:16", "720"), (720, 1280));
    assert_eq!(FfmpegEngine::compute_dimensions("1:1", "4k"), (2160, 2160));
    let (w, h) = FfmpegEngine::compute_dimensions("4:5", "480");
    assert_eq!(w % 2, 0);
    assert_eq!(h % 2, 0);

    let tmp_file = std::env::temp_dir().join("kidcut_dummy_img.png");
    let _ = std::fs::write(&tmp_file, b"png");
    let engine = FfmpegEngine::initialize(&std::env::temp_dir());
    let tl = TimelineExportDto {
        resolution: "1080".into(),
        ratio: "16:9".into(),
        format: "mp4".into(),
        fps: 30,
        duration: 4.0,
        clips: vec![ClipExportDto {
            clip_type: Some("image".into()),
            path: Some(tmp_file.display().to_string()),
            duration: 4.0,
            pixelate: true,
            scanlines: true,
            ..Default::default()
        }],
        audio_tracks: vec![],
        overlay_image_path: None,
    };
    let (args, frames) = engine
        .build_timeline_args(&tl, &std::env::temp_dir().join("out.mp4"))
        .unwrap();
    assert_eq!(frames, 120);
    assert!(args.iter().any(|a| a.contains("drawgrid")));
    assert!(args.iter().any(|a| a.contains("neighbor")));
    let _ = std::fs::remove_file(tmp_file);
}

#[test]
fn test_media_tools_all_19_formats_registered() {
    for fmt in [
        "mp4", "mp4-h265", "webm", "mkv", "mov", "avi", "gif", "webp-anim",
        "mp3", "wav", "m4a", "flac", "ogg", "png", "jpg", "webp", "bmp", "tiff", "avif",
    ] {
        assert!(media_tools::convert_spec(fmt).is_some(), "missing format {fmt}");
    }
}

#[test]
fn test_security_helpers() {
    assert_eq!(sanitize_filename("../../a/b\\c.mp4"), "c.mp4");
    assert!(resolve_safe_static_path(&std::env::temp_dir(), "/../Cargo.toml").is_none());
}

#[test]
fn test_voice_dsp_fft_eq_and_filter() {
    // Verify FFT detects a pure sine wave peak accurately
    let n = 64;
    let bin = 7usize;
    let mut re: Vec<f64> = (0..n).map(|i| (2.0 * PI * bin as f64 * i as f64 / n as f64).cos()).collect();
    let mut im = vec![0.0; n];
    fft_in_place(&mut re, &mut im);
    let peak_bin = (0..n / 2)
        .max_by(|&a, &b| {
            let ma = re[a].hypot(im[a]);
            let mb = re[b].hypot(im[b]);
            ma.partial_cmp(&mb).unwrap()
        })
        .unwrap();
    assert_eq!(peak_bin, bin);

    // Verify 5-band biquad EQ stays finite and produces FFmpeg filter string
    let mut bq = Biquad::peaking(48000.0, 1000.0, 1.0, 6.0);
    let out = bq.process(0.5);
    assert!(out.is_finite());

    let eq = build_ffmpeg_eq_filter(&[0.0, -3.0, 2.0, 4.0, 0.0]);
    assert!(eq.contains("equalizer=f=250"));
    assert!(eq.contains("equalizer=f=1000"));
    assert!(eq.contains("equalizer=f=4000"));
    assert!(!eq.contains("f=60"));

    // Verify voice filter chain includes notch filters for detected whine tones
    let filter = build_voice_filter_from_analysis(&MicAnalysis {
        noise_db: -55.0,
        voice_db: -25.0,
        whine_tones_hz: vec![2000.0, 4000.0],
    });
    assert!(filter.contains("bandreject=f=2000"));
    assert!(filter.contains("bandreject=f=4000"));
    assert!(filter.contains("afftdn="));
}

#[test]
fn test_kidnoez_ini_roundtrip_and_presets() {
    let sample = "on=1\r\nasmr=0\r\ninput=mic-1\r\noutput=spk-1\r\noutv=2\r\ncollapsed=1\r\nsettings=0\r\neqpanel=1\r\neq=-9,-12,-8,-9,-6\r\nx=6\r\ny=182\r\n";
    let cfg = KidNoezConfig::parse_ini(sample);
    assert!(cfg.on);
    assert!(!cfg.asmr);
    assert_eq!(cfg.input, "mic-1");
    assert_eq!(cfg.eq, [-9.0, -12.0, -8.0, -9.0, -6.0]);
    assert_eq!(cfg.x, 6);
    assert_eq!(cfg.y, 182);

    let reserialized = cfg.to_ini();
    assert_eq!(KidNoezConfig::parse_ini(&reserialized), cfg);

    let presets = kidnoez::eq_presets();
    assert_eq!(presets.len(), 7);
    assert!(presets.iter().any(|p| p.id == "voice"));
    assert!(presets.iter().any(|p| p.id == "podcast"));
}

#[test]
fn test_region_rect_normalization_and_dshow_parser() {
    let r = RegionRect { x: 11, y: 23, width: 1279, height: 719 }.normalized().unwrap();
    assert_eq!(r, RegionRect { x: 10, y: 22, width: 1278, height: 718 });
    assert_eq!(r.crop_filter(), "crop=1278:718:10:22");
    assert!(RegionRect { x: 0, y: 0, width: 10, height: 10 }.normalized().is_none());

    let dshow_err = r#"
[dshow @ 000001] "Integrated Webcam" (video)
[dshow @ 000001]   Alternative name "@device_pnp_..."
[dshow @ 000001] "Microphone (USB Audio)" (audio)
"#;
    let devs = kidnoez::parse_dshow_output(dshow_err);
    assert_eq!(devs.video, vec!["Integrated Webcam"]);
    assert_eq!(devs.audio, vec!["Microphone (USB Audio)"]);
}

#[tokio::test]
async fn test_api_region_and_kidnoez_presets() {
    let app = build_router(test_state());

    let set_resp = send(
        app.clone(),
        Request::builder()
            .method("POST")
            .uri("/api/record/region")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"x":101,"y":55,"width":801,"height":603}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(set_resp.status(), StatusCode::OK);
    let set_json: Value = serde_json::from_slice(&read_body_bytes(set_resp).await).unwrap();
    assert_eq!(set_json["region"]["width"], 800);
    assert_eq!(set_json["region"]["height"], 602);

    let del_resp = send(
        app.clone(),
        Request::builder()
            .method("DELETE")
            .uri("/api/record/region")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(del_resp.status(), StatusCode::OK);

    let presets_resp = send(
        app,
        Request::builder()
            .uri("/api/kidnoez/presets")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(presets_resp.status(), StatusCode::OK);
    let pjson: Value = serde_json::from_slice(&read_body_bytes(presets_resp).await).unwrap();
    assert_eq!(pjson["presets"].as_array().unwrap().len(), 7);
}

#[test]
fn test_wav_writer_roundtrip_with_voice_dsp() {
    use kidcut::voice_dsp::read_wav_mono;
    use kidcut::wasapi_capture::WavWriter;

    let path = std::env::temp_dir().join(format!("kidcut_wav_test_{}.wav", std::process::id()));
    let sample_rate = 48_000u32;
    let mut writer = WavWriter::create(&path, 2, sample_rate, 32, true).unwrap();

    // Write 0.1s of stereo float sine wave
    let frames = (sample_rate / 10) as usize;
    for i in 0..frames {
        let s = (2.0 * PI * 440.0 * i as f64 / sample_rate as f64).sin() as f32;
        writer.write_bytes(&s.to_le_bytes()).unwrap();
        writer.write_bytes(&s.to_le_bytes()).unwrap();
    }
    assert_eq!(writer.data_bytes(), (frames * 8) as u64);
    writer.finalize().unwrap();

    let (mono, rate) = read_wav_mono(&path, 5).expect("WAV should be readable by voice_dsp");
    assert_eq!(rate, sample_rate as usize);
    assert_eq!(mono.len(), frames);
    assert!(mono.iter().any(|&v| v.abs() > 0.9));

    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn test_api_camera_segmenter_and_style_validation() {
    let app = build_router(test_state());

    let seg_resp = send(
        app.clone(),
        Request::builder()
            .uri("/api/camera/segmenter")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(seg_resp.status(), StatusCode::OK);
    let sjson: Value = serde_json::from_slice(&read_body_bytes(seg_resp).await).unwrap();
    assert_eq!(sjson["shapes"].as_array().unwrap().len(), 90);
    assert_eq!(sjson["borders"].as_array().unwrap().len(), 90);

    let style_resp = send(
        app,
        Request::builder()
            .method("POST")
            .uri("/api/camera/style")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"Shape":"invalid","Border":"neon-cyan","Filter":"bw","SizePercent":5,"PosX":1.5,"PosY":-0.2}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(style_resp.status(), StatusCode::OK);
    let stjson: Value = serde_json::from_slice(&read_body_bytes(style_resp).await).unwrap();
    assert_eq!(stjson["style"]["Shape"], "circle");
    assert_eq!(stjson["style"]["Border"], "neon-cyan");
    assert_eq!(stjson["style"]["SizePercent"], 30);
    assert_eq!(stjson["style"]["PosX"], 1.0);
    assert_eq!(stjson["style"]["PosY"], 0.0);
}

#[test]
fn test_camera_pip_filter_and_position_expr() {
    use kidcut::camera::{build_webcam_filter, overlay_position_expr};
    use kidcut::dto::CameraStyleDto;

    let style = CameraStyleDto {
        shape: "circle".into(),
        border: "neon-cyan".into(),
        filter: "sepia".into(),
        colors: vec!["#F72585".into()],
        background: "none".into(),
        mirror: true,
        pos_x: 0.8,
        pos_y: 0.2,
        size_percent: 50,
        is_wide: false,
        border_width: 4,
        corner_radius: 18,
        angle: 0.0,
        brightness: 100,
        contrast: 100,
        use_background: false,
    };

    let (vf, h) = build_webcam_filter(&style, 1080);
    assert_eq!(h % 2, 0);
    assert!(vf.contains("hflip"));
    assert!(vf.contains("colorchannelmixer"));
    assert!(vf.contains("hypot"));

    let pos = overlay_position_expr(&style);
    assert!(pos.contains("0.800"));
    assert!(pos.contains("0.200"));
}

mod http_body_util_fallback {
    use axum::body::Body;
    use axum::http::Request;
    use axum::response::Response;
    use axum::Router;
    use futures_util::StreamExt;
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll};

    pub async fn send(app: Router, req: Request<Body>) -> Response {
        struct Oneshot(Router, Option<Request<Body>>);
        impl Future for Oneshot {
            type Output = Response;
            fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
                let this = self.get_mut();
                let mut svc = this.0.clone();
                let req = this.1.take().unwrap();
                let fut = Box::pin(async move {
                    let resp: Response = axum::body::Body::empty().into_response();
                    let _ = (&mut svc, req, resp);
                    unreachable!()
                });
                let _ = (fut, cx);
                Poll::Pending
            }
        }
        let _ = Oneshot;
        // Use tower::ServiceExt-free listener on ephemeral port for true end-to-end HTTP test
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let resp = raw_http_request(addr, req).await;
        handle.abort();
        resp
    }

    async fn raw_http_request(addr: std::net::SocketAddr, req: Request<Body>) -> Response {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let (parts, body) = req.into_parts();
        let mut body_bytes = Vec::new();
        let mut stream_body = body.into_data_stream();
        while let Some(Ok(chunk)) = stream_body.next().await {
            body_bytes.extend_from_slice(&chunk);
        }

        let mut sock = tokio::net::TcpStream::connect(addr).await.unwrap();
        let mut raw = format!(
            "{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n",
            parts.method, parts.uri
        );
        for (k, v) in &parts.headers {
            raw.push_str(&format!("{}: {}\r\n", k, v.to_str().unwrap()));
        }
        if !body_bytes.is_empty() {
            raw.push_str(&format!("Content-Length: {}\r\n", body_bytes.len()));
        }
        raw.push_str("\r\n");
        sock.write_all(raw.as_bytes()).await.unwrap();
        if !body_bytes.is_empty() {
            sock.write_all(&body_bytes).await.unwrap();
        }
        sock.flush().await.unwrap();

        let mut resp_bytes = Vec::new();
        sock.read_to_end(&mut resp_bytes).await.unwrap();
        let split = resp_bytes
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .unwrap();
        let header_str = String::from_utf8_lossy(&resp_bytes[..split]);
        let body_out = resp_bytes[split + 4..].to_vec();

        let mut lines = header_str.lines();
        let status_line = lines.next().unwrap();
        let status_code: u16 = status_line.split_whitespace().nth(1).unwrap().parse().unwrap();
        let mut builder = Response::builder().status(status_code);
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                builder = builder.header(k.trim(), v.trim());
            }
        }
        builder.body(Body::from(body_out)).unwrap()
    }

    pub async fn read_body_bytes(resp: Response) -> Vec<u8> {
        let mut out = Vec::new();
        let mut stream = resp.into_body().into_data_stream();
        while let Some(Ok(chunk)) = stream.next().await {
            out.extend_from_slice(&chunk);
        }
        out
    }

    use axum::response::IntoResponse;
}
