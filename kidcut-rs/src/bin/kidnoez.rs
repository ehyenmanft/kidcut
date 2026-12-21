use std::path::PathBuf;

use clap::Parser;

use kidcut::config::AppPaths;
use kidcut::kidnoez::{self, KidNoezConfig};
use kidcut::voice_dsp;

#[derive(Parser, Debug)]
#[command(name = "kidnoez", about = "KidNoez - Asistente de Voz y EQ 5 Bandas (Rust)")]
struct Cli {
    /// Muestra la configuración actual de KidNoez.ini
    #[arg(long)]
    status: bool,

    /// Lista los presets de ecualizador de 5 bandas disponibles
    #[arg(long)]
    show_presets: bool,

    /// Aplica un preset de EQ (flat, voice, podcast, bass, bright, music, phone) a KidNoez.ini
    #[arg(long)]
    preset: Option<String>,

    /// Analiza un archivo WAV con FFT y muestra el filtro de voz FFmpeg recomendado
    #[arg(long)]
    analyze: Option<PathBuf>,
}

fn main() {
    let cli = Cli::parse();
    let paths = AppPaths::resolve(None);

    if cli.show_presets {
        for p in kidnoez::eq_presets() {
            println!("{:<10} {:<20} {:?}", p.id, p.label, p.gains);
        }
        return;
    }

    if let Some(wav_path) = cli.analyze {
        match voice_dsp::analyze_mic_wav(&wav_path) {
            Some(a) => {
                println!("Archivo: {}", wav_path.display());
                println!("Ruido (p20): {:.1} dB", a.noise_db);
                println!("Voz   (p95): {:.1} dB", a.voice_db);
                println!("Pitidos Hz : {:?}", a.whine_tones_hz);
                println!("Filtro FFmpeg:\n{}", voice_dsp::build_voice_filter_from_analysis(&a));
            }
            None => {
                eprintln!("No se pudo analizar el WAV (se requieren >= 2 s PCM 16-bit o float 32-bit).");
                std::process::exit(1);
            }
        }
        return;
    }

    if let Some(preset_id) = cli.preset {
        let presets = kidnoez::eq_presets();
        let Some(p) = presets.iter().find(|p| p.id.eq_ignore_ascii_case(&preset_id)) else {
            eprintln!("Preset desconocido: {}. Usa --show-presets.", preset_id);
            std::process::exit(1);
        };
        let mut cfg = KidNoezConfig::load_from(&paths.kidnoez_ini).unwrap_or_default();
        cfg.eq = p.gains;
        if let Err(e) = cfg.save_to(&paths.kidnoez_ini) {
            eprintln!("Error guardando {}: {}", paths.kidnoez_ini.display(), e);
            std::process::exit(1);
        }
        println!("Preset '{}' ({}) aplicado en {}", p.id, p.label, paths.kidnoez_ini.display());
        println!("EQ: {:?}", cfg.eq);
        return;
    }

    // Default / --status
    let cfg = KidNoezConfig::load_from(&paths.kidnoez_ini).unwrap_or_default();
    println!("KidNoez Config ({})", paths.kidnoez_ini.display());
    println!("{}", serde_json::to_string_pretty(&cfg).unwrap());
    let eq_filter = voice_dsp::build_ffmpeg_eq_filter(&cfg.eq);
    if !eq_filter.is_empty() {
        println!("Filtro EQ FFmpeg: {}", eq_filter);
    }
}
