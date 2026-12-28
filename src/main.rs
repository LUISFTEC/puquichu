#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod config;
mod db;
mod genre;
mod platform;
mod services;
mod ui;

use crate::audio::AudioEngine;
use crate::config::{ffmpeg_executable, paths, APP_NAME, APP_VERSION};
use crate::platform::PlatformMedia;
use crate::services::ytdlp;
use crate::ui::PuquichuApp;
use iced::{window, Size};
use std::env;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn main() {
    // Forzar renderer 2D ligero (CPU tiny-skia): evita cargar Mesa/Vulkan/LLVM en RAM (~80-150 MB ahorrados)
    if env::var_os("ICED_BACKEND").is_none() {
        env::set_var("ICED_BACKEND", "tiny-skia");
    }

    platform::init_platform();

    if let Ok(mode) = env::var("PUQUICHU_SMOKE_TEST") {
        if !mode.is_empty() {
            run_smoke_test(&mode);
            return;
        }
    }

    let icon = load_window_icon();
    let window_settings = window::Settings {
        size: Size::new(1320.0, 820.0),
        min_size: Some(Size::new(1020.0, 660.0)),
        decorations: false,
        resizable: true,
        exit_on_close_request: false,
        icon,
        ..Default::default()
    };

    if let Err(e) = iced::application(PuquichuApp::title, PuquichuApp::update, PuquichuApp::view)
        .subscription(PuquichuApp::subscription)
        .theme(PuquichuApp::theme)
        .window(window_settings)
        .run_with(PuquichuApp::boot)
    {
        eprintln!("Error iniciando {APP_NAME}: {e}");
    }
}

fn load_window_icon() -> Option<window::Icon> {
    let png = paths().assets_dir.join("puquichu.png");
    let img = image::ImageReader::open(png)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?
        .to_rgba8();
    let (w, h) = img.dimensions();
    window::icon::from_rgba(img.into_raw(), w, h).ok()
}

fn smoke_log(line: &str) {
    println!("{line}");
    if let Ok(log_path) = env::var("PUQUICHU_SMOKE_LOG") {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log_path) {
            let _ = writeln!(f, "{line}");
        }
    }
}

fn run_smoke_test(mode: &str) {
    let ff = ffmpeg_executable();
    smoke_log(&format!(
        "PUQUICHU_FFMPEG_{} {}",
        if ff.is_some() { "OK" } else { "FALLO" },
        ff.as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "no encontrado".to_string())
    ));

    match db::init_and_migrate_db().and_then(|_| db::get_all_songs()) {
        Ok(songs) => smoke_log(&format!(
            "PUQUICHU_DB_OK {} ({} canciones)",
            paths().data_dir.display(),
            songs.len()
        )),
        Err(e) => smoke_log(&format!("PUQUICHU_DB_FALLO {e}")),
    }

    // Generar tono WebM/Opus de 3 s y verificar decodificación + reproducción
    let tone: PathBuf = env::temp_dir().join("puquichu_tono_prueba.webm");
    let ff_bin = ff.unwrap_or_else(|| PathBuf::from("ffmpeg"));
    let gen_ok = Command::new(&ff_bin)
        .args([
            "-nostdin",
            "-y",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=3",
            "-c:a",
            "libopus",
            &tone.to_string_lossy(),
        ])
        .stdin(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if gen_ok && tone.exists() {
        // Primero verificar decodificación pura en Rust (funciona incluso sin tarjeta de sonido en CI)
        match crate::audio::decoder::SymphoniaSource::open(&tone.to_string_lossy(), 0) {
            Ok(mut src) => {
                let mut pcm = Vec::new();
                let decoded_ok = src.next_chunk(&mut pcm).unwrap_or(false) && !pcm.is_empty();
                let outputs = AudioEngine::list_output_devices();
                if !outputs.is_empty() {
                    let engine = AudioEngine::new(String::new(), 0);
                    engine.set_mute(true);
                    engine.load(tone.to_string_lossy().to_string(), 0, true, 3000);
                    let start = Instant::now();
                    while start.elapsed() < Duration::from_secs(4) && engine.position_ms() < 600 {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    let pos = engine.position_ms();
                    engine.stop();
                    if pos >= 600 {
                        smoke_log(&format!(
                            "PUQUICHU_AUDIO_LOCAL_OK {pos} ms outputs={}",
                            outputs.len()
                        ));
                    } else if decoded_ok {
                        smoke_log(&format!(
                            "PUQUICHU_AUDIO_LOCAL_OK decode_only samples={} outputs={}",
                            pcm.len(),
                            outputs.len()
                        ));
                    } else {
                        smoke_log(&format!("PUQUICHU_AUDIO_LOCAL_FALLO {pos} ms"));
                    }
                } else if decoded_ok {
                    smoke_log(&format!(
                        "PUQUICHU_AUDIO_LOCAL_OK decode_only samples={} outputs=0",
                        pcm.len()
                    ));
                } else {
                    smoke_log("PUQUICHU_AUDIO_LOCAL_FALLO decode_empty");
                }
            }
            Err(e) => smoke_log(&format!("PUQUICHU_AUDIO_LOCAL_FALLO {e}")),
        }
    } else {
        smoke_log("PUQUICHU_AUDIO_LOCAL_FALLO no se pudo generar tono de prueba");
    }

    if mode == "red" {
        match ytdlp::search_youtube("los kjarkas llorando se fue", 1) {
            Ok(list) if !list.is_empty() => {
                let hit = &list[0];
                smoke_log(&format!("PUQUICHU_RED_OK {}", hit.title));
                let item = ytdlp::OnlineItem {
                    id: hit.id.clone(),
                    title: hit.title.clone(),
                    artist: hit.channel.clone(),
                    channel: hit.channel.clone(),
                    duration: hit.duration,
                    url: hit.url.clone(),
                    thumb: String::new(),
                    cover: String::new(),
                    query: hit.title.clone(),
                };
                match ytdlp::resolve_stream_url(item, "best") {
                    Ok((_, url)) if !url.is_empty() => smoke_log("PUQUICHU_AUDIO_OK stream_url"),
                    Ok(_) => smoke_log("PUQUICHU_AUDIO_FALLO empty_url"),
                    Err(e) => smoke_log(&format!("PUQUICHU_AUDIO_FALLO {e}")),
                }
            }
            Ok(_) => smoke_log("PUQUICHU_RED_FALLO sin resultados"),
            Err(e) => smoke_log(&format!("PUQUICHU_RED_FALLO {e}")),
        }
    }

    let media = PlatformMedia::start();
    let media_info = if cfg!(target_os = "windows") {
        format!("winmedia={}", if media.active { "si" } else { "no" })
    } else {
        format!("mpris={}", if media.active { "si" } else { "no" })
    };
    let ytdlp_v = ytdlp::ytdlp_version().unwrap_or_else(|| "no-instalado".to_string());
    smoke_log(&format!(
        "PUQUICHU_OK {APP_VERSION} yt-dlp {ytdlp_v} {media_info}"
    ));
}

#[cfg(test)]
mod audio_tests {
    use crate::audio::decoder::SymphoniaSource;
    use std::path::Path;

    #[test]
    fn test_decode_real_opus_and_m4a() {
        let opus_path = "musicplay/Rock/AIRBAG - NUNCA LO OLVIDES.opus";
        if Path::new(opus_path).exists() {
            let mut src = SymphoniaSource::open(opus_path, 0).expect("open opus");
            let mut pcm = Vec::new();
            assert!(src.next_chunk(&mut pcm).expect("decode opus chunk"));
            assert!(!pcm.is_empty());
        }
        let m4a_path = "musicplay/Pop/Greatest Of Michael Jackson.m4a";
        if Path::new(m4a_path).exists() {
            let mut src = SymphoniaSource::open(m4a_path, 0).expect("open m4a");
            let mut pcm = Vec::new();
            assert!(src.next_chunk(&mut pcm).expect("decode m4a chunk"));
            assert!(!pcm.is_empty());
            assert!(src.seek_ms(10_000).is_ok());
        }
    }
}
