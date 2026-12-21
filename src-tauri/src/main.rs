#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

use std::net::SocketAddr;
use std::sync::Arc;

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::net::TcpListener;

use kidcut::config::AppPaths;
use kidcut::ffmpeg::FfmpegEngine;
use kidcut::overlay;
use kidcut::recorder::ScreenRecorder;
use kidcut::server::{build_router, AppState};

fn main() {
    let paths = Arc::new(AppPaths::resolve(None));
    paths.log_boot(&format!("KidCut Tauri Desktop v{} starting", env!("CARGO_PKG_VERSION")));

    let ffmpeg = FfmpegEngine::initialize(&paths.base_dir);
    let recorder = ScreenRecorder::new(paths.recordings_dir.clone(), paths.scratch_dir.clone());

    // Bind local backend port on 127.0.0.1:5173..5199 synchronously before creating the WebView2 window
    let rt = tokio::runtime::Runtime::new().expect("Failed to create Tokio runtime");
    let (listener, port) = rt.block_on(bind_first_available(5173, 5199));
    paths.write_port_file(port);
    let url_str = format!("http://127.0.0.1:{}/", port);
    paths.log_boot(&format!("Tauri embedded backend listening at {}", url_str));

    let state = AppState {
        paths: Arc::clone(&paths),
        ffmpeg: ffmpeg.clone(),
        recorder: recorder.clone(),
        editor_url: url_str.clone(),
    };

    // Run Axum HTTP server + Range streaming on background thread
    let server_url = url_str.clone();
    std::thread::spawn(move || {
        rt.block_on(async move {
            let app = build_router(state);
            if let Err(e) = axum::serve(listener, app).await {
                eprintln!("KidCut embedded server error ({}): {}", server_url, e);
            }
        });
    });

    // Show the always-on-top native Win32 floating recorder bar + system tray icon
    overlay::show_overlay(
        Arc::clone(&paths),
        ffmpeg.clone(),
        recorder.clone(),
        url_str.clone(),
    );

    let parsed_url: tauri::Url = url_str.parse().expect("Invalid localhost URL");
    let bubble_url: tauri::Url = format!("{}?open=bubble", url_str)
        .parse()
        .expect("Invalid bubble URL");
    let ff_cleanup = ffmpeg;
    let rec_cleanup = recorder;

    // Tell the Win32 floating bar that Tauri will spawn the native transparent bubble window
    #[cfg(windows)]
    overlay::HANDLE_BUBBLE_EXTERNALLY.store(true, std::sync::atomic::Ordering::Relaxed);

    tauri::Builder::default()
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(parsed_url))
                .title("KidCut - 8-Bit Pixel Video Studio")
                .inner_size(1360.0, 860.0)
                .min_inner_size(960.0, 620.0)
                .center()
                .build()?;

            #[cfg(windows)]
            {
                let app_handle = app.handle().clone();
                let studio_url: tauri::Url = format!("{}?open=camera&config=1", url_str)
                    .parse()
                    .expect("Invalid studio URL");
                std::thread::spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_millis(120));
                    if overlay::REQUEST_OPEN_BUBBLE
                        .swap(false, std::sync::atomic::Ordering::Relaxed)
                    {
                        if let Some(existing) = app_handle.get_webview_window("camera-bubble") {
                            let _ = existing.show();
                            let _ = existing.set_focus();
                        } else {
                            let _ = WebviewWindowBuilder::new(
                                &app_handle,
                                "camera-bubble",
                                WebviewUrl::External(bubble_url.clone()),
                            )
                            .title("KidCut Camara")
                            .inner_size(320.0, 320.0)
                            .transparent(true)
                            .decorations(false)
                            .always_on_top(true)
                            .skip_taskbar(true)
                            .shadow(false)
                            .build();
                        }
                    }
                    if overlay::REQUEST_OPEN_STUDIO
                        .swap(false, std::sync::atomic::Ordering::Relaxed)
                    {
                        if let Some(existing) = app_handle.get_webview_window("camera-studio") {
                            let _ = existing.show();
                            let _ = existing.set_focus();
                        } else {
                            let _ = WebviewWindowBuilder::new(
                                &app_handle,
                                "camera-studio",
                                WebviewUrl::External(studio_url.clone()),
                            )
                            .title("KidCut Studio - Camara y Fondos")
                            .inner_size(780.0, 680.0)
                            .min_inner_size(640.0, 520.0)
                            .center()
                            .build();
                        }
                    }
                    if overlay::REQUEST_CLOSE_BUBBLE
                        .swap(false, std::sync::atomic::Ordering::Relaxed)
                    {
                        if let Some(existing) = app_handle.get_webview_window("camera-bubble") {
                            let _ = existing.close();
                        }
                    }
                });
            }
            Ok(())
        })
        .on_window_event(move |window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                // Keep the floating recorder bar alive on taskbar/tray when the editor window is closed
                api.prevent_close();
                let _ = window.hide();
            }
            tauri::WindowEvent::Destroyed => {
                ff_cleanup.cancel();
                rec_cleanup.stop();
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("Error running KidCut Tauri Desktop");
}

async fn bind_first_available(start_port: u16, end_port: u16) -> (TcpListener, u16) {
    for port in start_port..=end_port {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        if let Ok(listener) = TcpListener::bind(addr).await {
            return (listener, port);
        }
    }
    panic!(
        "No se pudo iniciar el servidor embebido en el rango de puertos {}-{}",
        start_port, end_port
    );
}
