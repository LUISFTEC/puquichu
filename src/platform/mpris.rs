//! Integración MPRIS2 por D-Bus para Linux (KDE Plasma, GNOME, pantalla de bloqueo y teclas multimedia).

use crate::config::{APP_ID, APP_NAME};
use crate::platform::{MediaCommand, MediaState};
use std::collections::HashMap;
use std::sync::{mpsc, Arc, Mutex};
use tokio::sync::broadcast;
use zbus::zvariant::{ObjectPath, OwnedValue, Value};
use zbus::{interface, object_server::SignalEmitter};

const OBJECT_PATH: &str = "/org/mpris/MediaPlayer2";

struct MprisRoot {
    cmd_tx: broadcast::Sender<MediaCommand>,
}

#[interface(name = "org.mpris.MediaPlayer2")]
impl MprisRoot {
    #[zbus(property)]
    fn identity(&self) -> String {
        APP_NAME.to_string()
    }

    #[zbus(property)]
    fn desktop_entry(&self) -> String {
        APP_ID.to_string()
    }

    #[zbus(property)]
    fn can_quit(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_raise(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn has_track_list(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn supported_uri_schemes(&self) -> Vec<String> {
        vec!["file".to_string()]
    }

    #[zbus(property)]
    fn supported_mime_types(&self) -> Vec<String> {
        vec![
            "audio/mpeg".to_string(),
            "audio/mp4".to_string(),
            "audio/ogg".to_string(),
            "audio/flac".to_string(),
            "audio/webm".to_string(),
        ]
    }

    fn raise(&self) {
        let _ = self.cmd_tx.send(MediaCommand::Raise);
    }

    fn quit(&self) {
        let _ = self.cmd_tx.send(MediaCommand::Quit);
    }
}

struct MprisPlayer {
    state: Arc<Mutex<MediaState>>,
    cmd_tx: broadcast::Sender<MediaCommand>,
}

impl MprisPlayer {
    fn snapshot(&self) -> MediaState {
        self.state.lock().map(|g| g.clone()).unwrap_or_default()
    }
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl MprisPlayer {
    fn play_pause(&self) {
        let _ = self.cmd_tx.send(MediaCommand::PlayPause);
    }

    fn play(&self) {
        let _ = self.cmd_tx.send(MediaCommand::Play);
    }

    fn pause(&self) {
        let _ = self.cmd_tx.send(MediaCommand::Pause);
    }

    fn stop(&self) {
        let _ = self.cmd_tx.send(MediaCommand::Stop);
    }

    fn next(&self) {
        let _ = self.cmd_tx.send(MediaCommand::Next);
    }

    fn previous(&self) {
        let _ = self.cmd_tx.send(MediaCommand::Previous);
    }

    fn seek(&self, offset_us: i64) {
        let _ = self.cmd_tx.send(MediaCommand::SeekRelativeMs(offset_us / 1000));
    }

    fn set_position(&self, _track_id: ObjectPath<'_>, position_us: i64) {
        let pos_ms = (position_us.max(0) / 1000) as u64;
        let _ = self.cmd_tx.send(MediaCommand::SetPositionMs(pos_ms));
    }

    fn open_uri(&self, _uri: String) {}

    #[zbus(property)]
    fn playback_status(&self) -> String {
        let s = self.snapshot().status;
        if s.is_empty() {
            "Stopped".to_string()
        } else {
            s
        }
    }

    #[zbus(property)]
    fn loop_status(&self) -> String {
        if self.snapshot().loop_enabled {
            "Track".to_string()
        } else {
            "None".to_string()
        }
    }

    #[zbus(property)]
    fn shuffle(&self) -> bool {
        self.snapshot().shuffle_enabled
    }

    #[zbus(property)]
    fn metadata(&self) -> HashMap<String, OwnedValue> {
        let st = self.snapshot();
        let mut map: HashMap<String, OwnedValue> = HashMap::new();
        let track_path = ObjectPath::try_from(st.track_id.as_str())
            .unwrap_or_else(|_| ObjectPath::from_static_str_unchecked("/org/mpris/MediaPlayer2/TrackList/NoTrack"));
        if let Ok(v) = OwnedValue::try_from(Value::from(track_path)) {
            map.insert("mpris:trackid".to_string(), v);
        }
        if !st.has_song {
            return map;
        }
        if let Ok(v) = OwnedValue::try_from(Value::from(st.title.as_str())) {
            map.insert("xesam:title".to_string(), v);
        }
        if let Ok(v) = OwnedValue::try_from(Value::from(vec![st.artist.clone()])) {
            map.insert("xesam:artist".to_string(), v);
        }
        if let Ok(v) = OwnedValue::try_from(Value::from(st.genre.as_str())) {
            map.insert("xesam:album".to_string(), v);
        }
        if let Ok(v) = OwnedValue::try_from(Value::from(vec![st.genre.clone()])) {
            map.insert("xesam:genre".to_string(), v);
        }
        if let Ok(v) = OwnedValue::try_from(Value::from(st.play_count as i32)) {
            map.insert("xesam:useCount".to_string(), v);
        }
        if st.length_us > 0 {
            if let Ok(v) = OwnedValue::try_from(Value::from(st.length_us)) {
                map.insert("mpris:length".to_string(), v);
            }
        }
        if !st.art_url.is_empty() {
            if let Ok(v) = OwnedValue::try_from(Value::from(st.art_url.as_str())) {
                map.insert("mpris:artUrl".to_string(), v);
            }
        }
        if !st.file_url.is_empty() {
            if let Ok(v) = OwnedValue::try_from(Value::from(st.file_url.as_str())) {
                map.insert("xesam:url".to_string(), v);
            }
        }
        map
    }

    #[zbus(property)]
    fn volume(&self) -> f64 {
        self.snapshot().volume
    }

    #[zbus(property)]
    fn position(&self) -> i64 {
        self.snapshot().position_us
    }

    #[zbus(property)]
    fn rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn minimum_rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn maximum_rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn can_go_next(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_go_previous(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_play(&self) -> bool {
        self.snapshot().has_song
    }

    #[zbus(property)]
    fn can_pause(&self) -> bool {
        self.snapshot().has_song
    }

    #[zbus(property)]
    fn can_seek(&self) -> bool {
        self.snapshot().has_song
    }

    #[zbus(property)]
    fn can_control(&self) -> bool {
        true
    }
}

pub fn spawn_mpris(
    state: Arc<Mutex<MediaState>>,
    cmd_tx: broadcast::Sender<MediaCommand>,
) -> (Option<tokio::sync::mpsc::UnboundedSender<()>>, bool) {
    let (notify_tx, mut notify_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
    let (ready_tx, ready_rx) = mpsc::channel::<bool>();

    std::thread::Builder::new()
        .name("puquichu-mpris".to_string())
        .spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                let _ = ready_tx.send(false);
                return;
            };
            rt.block_on(async move {
                let root = MprisRoot {
                    cmd_tx: cmd_tx.clone(),
                };
                let player = MprisPlayer { state, cmd_tx };
                let service_name = format!("org.mpris.MediaPlayer2.{APP_ID}");
                let conn = match zbus::connection::Builder::session()
                    .and_then(|b| b.name(service_name.as_str()))
                    .and_then(|b| b.serve_at(OBJECT_PATH, root))
                    .and_then(|b| b.serve_at(OBJECT_PATH, player))
                {
                    Ok(builder) => match builder.build().await {
                        Ok(c) => c,
                        Err(_) => {
                            let _ = ready_tx.send(false);
                            return;
                        }
                    },
                    Err(_) => {
                        let _ = ready_tx.send(false);
                        return;
                    }
                };
                let _ = ready_tx.send(true);

                while notify_rx.recv().await.is_some() {
                    // Agrupar notificaciones rápidas
                    while notify_rx.try_recv().is_ok() {}
                    if let Ok(iface) = conn
                        .object_server()
                        .interface::<_, MprisPlayer>(OBJECT_PATH)
                        .await
                    {
                        let emitter = SignalEmitter::new(&conn, OBJECT_PATH).ok();
                        if let Some(em) = emitter {
                            let p = iface.get().await;
                            let _ = p.playback_status_changed(&em).await;
                            let _ = p.metadata_changed(&em).await;
                            let _ = p.loop_status_changed(&em).await;
                            let _ = p.shuffle_changed(&em).await;
                            let _ = p.volume_changed(&em).await;
                            let _ = p.can_play_changed(&em).await;
                            let _ = p.can_pause_changed(&em).await;
                            let _ = p.can_seek_changed(&em).await;
                        }
                    }
                }
            });
        })
        .ok();

    let ok = ready_rx
        .recv_timeout(std::time::Duration::from_millis(600))
        .unwrap_or(false);
    if ok {
        (Some(notify_tx), true)
    } else {
        (None, false)
    }
}
