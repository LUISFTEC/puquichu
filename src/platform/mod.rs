//! Integración de escritorio multiplataforma:
//! - Abrir carpetas en el explorador del sistema
//! - Notificaciones de escritorio
//! - Control multimedia del sistema (MPRIS2 D-Bus en Linux, teclas globales Win32 en Windows)

#[cfg(target_os = "linux")]
pub mod mpris;

#[cfg(target_os = "windows")]
pub mod winmedia;

use crate::db::Song;
use crate::genre::display_title;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub enum MediaCommand {
    PlayPause,
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    SeekRelativeMs(i64),
    SetPositionMs(u64),
    Raise,
    Quit,
}

#[derive(Debug, Clone, Default)]
pub struct MediaState {
    pub status: String, // "Playing" | "Paused" | "Stopped"
    pub track_id: String,
    pub title: String,
    pub artist: String,
    pub genre: String,
    pub play_count: i64,
    pub length_us: i64,
    pub position_us: i64,
    pub art_url: String,
    pub file_url: String,
    pub loop_enabled: bool,
    pub shuffle_enabled: bool,
    pub volume: f64,
    pub has_song: bool,
}

impl MediaState {
    pub fn from_song(
        song: Option<&Song>,
        status: &str,
        position_ms: u64,
        duration_ms: u64,
        loop_enabled: bool,
        shuffle_enabled: bool,
        volume: u8,
    ) -> Self {
        let Some(s) = song else {
            return Self {
                status: "Stopped".to_string(),
                track_id: "/org/mpris/MediaPlayer2/TrackList/NoTrack".to_string(),
                loop_enabled,
                shuffle_enabled,
                volume: volume as f64 / 100.0,
                has_song: false,
                ..Default::default()
            };
        };
        let track_id = if s.id > 0 {
            format!("/org/puquichu/track/{}", s.id)
        } else {
            let safe: String = s
                .source_id
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            format!(
                "/org/puquichu/stream/{}",
                if safe.is_empty() { "x" } else { &safe }
            )
        };
        let len_ms = if duration_ms > 0 {
            duration_ms
        } else {
            (s.duration.max(0) as u64) * 1000
        };
        let art_url = if !s.thumbnail_path.is_empty() && Path::new(&s.thumbnail_path).exists() {
            path_to_file_uri(&s.thumbnail_path)
        } else {
            String::new()
        };
        let file_url = if !s.file_path.is_empty() && Path::new(&s.file_path).exists() {
            path_to_file_uri(&s.file_path)
        } else {
            String::new()
        };
        Self {
            status: status.to_string(),
            track_id,
            title: display_title(&s.title, &s.artist),
            artist: if s.artist.is_empty() {
                "Artista desconocido".to_string()
            } else {
                s.artist.clone()
            },
            genre: if s.genre.is_empty() {
                "Otros".to_string()
            } else {
                s.genre.clone()
            },
            play_count: s.play_count,
            length_us: (len_ms as i64) * 1000,
            position_us: (position_ms as i64) * 1000,
            art_url,
            file_url,
            loop_enabled,
            shuffle_enabled,
            volume: volume as f64 / 100.0,
            has_song: true,
        }
    }
}

fn path_to_file_uri(path: &str) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| Path::new(path).to_path_buf());
    let s = abs.to_string_lossy().replace('\\', "/");
    if s.starts_with('/') {
        format!("file://{s}")
    } else {
        format!("file:///{s}")
    }
}

fn media_bus() -> &'static broadcast::Sender<MediaCommand> {
    static BUS: OnceLock<broadcast::Sender<MediaCommand>> = OnceLock::new();
    BUS.get_or_init(|| {
        let (tx, _) = broadcast::channel(32);
        tx
    })
}

/// Stream reactivo (0% CPU en reposo, 0 ms de latencia) para suscripciones de iced.
pub fn media_command_stream() -> impl iced::futures::Stream<Item = MediaCommand> {
    let rx = media_bus().subscribe();
    iced::futures::stream::unfold(rx, |mut rx| async move {
        loop {
            match rx.recv().await {
                Ok(cmd) => return Some((cmd, rx)),
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    })
}

pub struct PlatformMedia {
    state: Arc<Mutex<MediaState>>,
    pub active: bool,
    #[cfg(target_os = "linux")]
    notify_tx: Option<tokio::sync::mpsc::UnboundedSender<()>>,
}

impl PlatformMedia {
    pub fn start() -> Self {
        let state = Arc::new(Mutex::new(MediaState::default()));
        let tx = media_bus().clone();

        #[cfg(target_os = "linux")]
        {
            let (notify_tx, active) = mpris::spawn_mpris(Arc::clone(&state), tx);
            Self {
                state,
                active,
                notify_tx,
            }
        }
        #[cfg(target_os = "windows")]
        {
            let active = winmedia::spawn_win_media_keys(tx);
            Self { state, active }
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            let _ = tx;
            Self {
                state,
                active: false,
            }
        }
    }

    pub fn update_state(&self, new_state: MediaState) {
        if let Ok(mut guard) = self.state.lock() {
            *guard = new_state;
        }
        #[cfg(target_os = "linux")]
        if let Some(ref tx) = self.notify_tx {
            let _ = tx.send(());
        }
    }
}

pub fn open_path(path_str: &str) {
    if path_str.is_empty() || !Path::new(path_str).exists() {
        return;
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer")
            .arg(path_str)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open")
            .arg(path_str)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = Command::new("xdg-open")
            .arg(path_str)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

pub fn desktop_notify(title: &str, body: &str) {
    let t = title.to_string();
    let b = body.to_string();
    std::thread::spawn(move || {
        #[cfg(target_os = "linux")]
        {
            let _ = notify_rust::Notification::new()
                .appname(crate::config::APP_NAME)
                .summary(&t)
                .body(&b)
                .timeout(notify_rust::Timeout::Milliseconds(3500))
                .show();
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (t, b);
        }
    });
}

pub fn init_platform() {
    #[cfg(target_os = "windows")]
    winmedia::set_app_user_model_id();
}
