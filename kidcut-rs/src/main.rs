#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use clap::Parser;
use tokio::net::TcpListener;

use kidcut::config::AppPaths;
use kidcut::ffmpeg::FfmpegEngine;
use kidcut::launcher::open_in_browser;
use kidcut::recorder::ScreenRecorder;
use kidcut::server::{build_router, AppState};

#[derive(Parser, Debug)]
#[command(name = "kidcut", about = "KidCut - 8-Bit Retro Pixel Video Studio (Rust)")]
struct Cli {
    /// Run in headless server mode without opening a browser window
    #[arg(long, alias = "headless")]
    server: bool,

    /// Preferred starting port (searches up to +26 ports if busy)
    #[arg(long, default_value_t = 5173)]
    port: u16,

    /// Override path to the compiled frontend `dist/` directory
    #[arg(long)]
    dist: Option<PathBuf>,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let paths = Arc::new(AppPaths::resolve(cli.dist));
    paths.log_boot(&format!(
        "KidCut Rust v{} starting (server_mode={})",
        env!("CARGO_PKG_VERSION"),
        cli.server
    ));

    if !paths.dist_dir.join("index.html").is_file() {
        let msg = format!(
            "No se encontró 'dist\\index.html' en: {}",
            paths.dist_dir.display()
        );
        eprintln!("{}", msg);
        paths.log_error(&msg);
    }

    let ffmpeg = FfmpegEngine::initialize(&paths.base_dir);
    let recorder = ScreenRecorder::new(paths.recordings_dir.clone(), paths.scratch_dir.clone());

    paths.log_boot(&format!(
        "FFmpeg available={} path={:?}",
        ffmpeg.is_available(),
        ffmpeg.ffmpeg_path
    ));

    let (listener, port) = bind_first_available(cli.port, cli.port.saturating_add(26)).await;
    paths.write_port_file(port);
    let url = format!("http://127.0.0.1:{}/", port);
    println!("KidCut Rust server listening at {}", url);
    paths.log_boot(&format!("HTTP server bound to {}", url));

    let state = AppState {
        paths: Arc::clone(&paths),
        ffmpeg: ffmpeg.clone(),
        recorder: recorder.clone(),
        editor_url: url.clone(),
    };

    if !cli.server {
        open_in_browser(&url);
        kidcut::overlay::show_overlay(
            Arc::clone(&paths),
            ffmpeg.clone(),
            recorder.clone(),
            url.clone(),
        );
    }

    let app = build_router(state);
    let server = axum::serve(listener, app).with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    });

    if let Err(e) = server.await {
        paths.log_error(&format!("Server error: {}", e));
        eprintln!("Server error: {}", e);
    }

    // Graceful cleanup of active jobs
    ffmpeg.cancel();
    recorder.stop();
}

async fn bind_first_available(start_port: u16, end_port: u16) -> (TcpListener, u16) {
    for port in start_port..=end_port {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        if let Ok(listener) = TcpListener::bind(addr).await {
            return (listener, port);
        }
    }
    panic!(
        "No se pudo iniciar el servidor en el rango de puertos {}-{}",
        start_port, end_port
    );
}
