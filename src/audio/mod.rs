//! Motor de audio nativo de Puquichu:
//! - Decodificación local 100% Rust puro (Symphonia 0.6 + symphonia-opus: Opus, WebM, M4A/AAC, MP3, FLAC, OGG, WAV)
//! - Streams HTTP/HTTPS y fallback vía ffmpeg bajo demanda
//! - Salida nativa PulseAudio/PipeWire en Linux (limpia con Bluetooth y respetando el mezclador del sistema)
//! - Salida WASAPI/CoreAudio (cpal) en Windows/macOS

pub mod decoder;

#[cfg(target_os = "linux")]
pub mod linux_pulse;

#[cfg(not(target_os = "linux"))]
pub mod cpal_out;

use crate::audio::decoder::AudioSource;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

pub const OUTPUT_SAMPLE_RATE: u32 = 48_000;
pub const OUTPUT_CHANNELS: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct AudioSnapshot {
    pub playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub ended: bool,
    pub error: Option<String>,
}

enum AudioCmd {
    Load {
        source: String,
        start_ms: u64,
        autoplay: bool,
        known_duration_ms: u64,
    },
    Play,
    Pause,
    Stop,
    Seek(u64),
    SetDevice(String),
    Shutdown,
}

struct SharedState {
    playing: AtomicBool,
    has_media: AtomicBool,
    is_remote: AtomicBool,
    position_ms: AtomicU64,
    duration_ms: AtomicU64,
    volume: AtomicU8,
    muted: AtomicBool,
    ended: AtomicBool,
    error: Mutex<Option<String>>,
    preferred_device: Mutex<String>,
}

impl SharedState {
    fn new(preferred_device: String, volume: u8) -> Self {
        Self {
            playing: AtomicBool::new(false),
            has_media: AtomicBool::new(false),
            is_remote: AtomicBool::new(false),
            position_ms: AtomicU64::new(0),
            duration_ms: AtomicU64::new(0),
            volume: AtomicU8::new(volume.min(100)),
            muted: AtomicBool::new(false),
            ended: AtomicBool::new(false),
            error: Mutex::new(None),
            preferred_device: Mutex::new(preferred_device),
        }
    }

    /// Curva de volumen perceptual (logarítmica -> lineal), equivalente a QAudio::convertVolume.
    fn current_gain(&self) -> f32 {
        if self.muted.load(Ordering::Relaxed) {
            return 0.0;
        }
        let vol = self.volume.load(Ordering::Relaxed).min(100) as f32 / 100.0;
        if vol <= 0.0 {
            0.0
        } else {
            // Curva perceptual suave (~40 dB de rango dinámico)
            ((10.0_f32.powf(vol * 2.0) - 1.0) / 99.0).clamp(0.0, 1.0)
        }
    }
}

pub struct AudioEngine {
    tx: mpsc::Sender<AudioCmd>,
    state: Arc<SharedState>,
}

impl AudioEngine {
    pub fn new(preferred_device: String, initial_volume: u8) -> Self {
        let (tx, rx) = mpsc::channel::<AudioCmd>();
        let state = Arc::new(SharedState::new(preferred_device, initial_volume));
        let st_clone = Arc::clone(&state);

        let _ = thread::Builder::new()
            .name("puquichu-audio".to_string())
            .spawn(move || audio_worker(rx, st_clone));

        Self { tx, state }
    }

    pub fn load(&self, source: String, start_ms: u64, autoplay: bool, known_duration_ms: u64) {
        self.state.ended.store(false, Ordering::SeqCst);
        if let Ok(mut e) = self.state.error.lock() {
            *e = None;
        }
        self.state.position_ms.store(start_ms, Ordering::SeqCst);
        if known_duration_ms > 0 {
            self.state
                .duration_ms
                .store(known_duration_ms, Ordering::SeqCst);
        }
        self.state.has_media.store(true, Ordering::SeqCst);
        let remote = source.starts_with("http://") || source.starts_with("https://");
        self.state.is_remote.store(remote, Ordering::SeqCst);
        self.state.playing.store(autoplay, Ordering::SeqCst);
        let _ = self.tx.send(AudioCmd::Load {
            source,
            start_ms,
            autoplay,
            known_duration_ms,
        });
    }

    pub fn play(&self) {
        if self.state.has_media.load(Ordering::Relaxed) {
            self.state.playing.store(true, Ordering::SeqCst);
            let _ = self.tx.send(AudioCmd::Play);
        }
    }

    pub fn pause(&self) {
        self.state.playing.store(false, Ordering::SeqCst);
        let _ = self.tx.send(AudioCmd::Pause);
    }

    pub fn stop(&self) {
        self.state.playing.store(false, Ordering::SeqCst);
        self.state.has_media.store(false, Ordering::SeqCst);
        self.state.is_remote.store(false, Ordering::SeqCst);
        self.state.ended.store(false, Ordering::SeqCst);
        self.state.position_ms.store(0, Ordering::SeqCst);
        self.state.duration_ms.store(0, Ordering::SeqCst);
        let _ = self.tx.send(AudioCmd::Stop);
    }

    pub fn seek_ms(&self, ms: u64) {
        self.state.position_ms.store(ms, Ordering::SeqCst);
        let _ = self.tx.send(AudioCmd::Seek(ms));
    }

    pub fn set_volume(&self, vol: u8) {
        self.state.volume.store(vol.min(100), Ordering::Relaxed);
    }

    pub fn volume(&self) -> u8 {
        self.state.volume.load(Ordering::Relaxed)
    }

    pub fn set_mute(&self, muted: bool) {
        self.state.muted.store(muted, Ordering::Relaxed);
    }

    pub fn is_muted(&self) -> bool {
        self.state.muted.load(Ordering::Relaxed)
    }

    pub fn set_preferred_device(&self, device_id: String) {
        if let Ok(mut d) = self.state.preferred_device.lock() {
            *d = device_id.clone();
        }
        let _ = self.tx.send(AudioCmd::SetDevice(device_id));
    }

    pub fn is_playing(&self) -> bool {
        self.state.playing.load(Ordering::Relaxed)
    }

    pub fn position_ms(&self) -> u64 {
        self.state.position_ms.load(Ordering::Relaxed)
    }

    /// Lee el estado actual y consume las señales de fin de pista o error.
    pub fn poll_snapshot(&self) -> AudioSnapshot {
        let ended = self.state.ended.swap(false, Ordering::SeqCst);
        let error = self
            .state
            .error
            .lock()
            .ok()
            .and_then(|mut e| e.take());
        AudioSnapshot {
            playing: self.state.playing.load(Ordering::Relaxed),
            position_ms: self.state.position_ms.load(Ordering::Relaxed),
            duration_ms: self.state.duration_ms.load(Ordering::Relaxed),
            ended,
            error,
        }
    }

    pub fn list_output_devices() -> Vec<AudioDevice> {
        #[cfg(target_os = "linux")]
        {
            linux_pulse::list_output_devices()
        }
        #[cfg(not(target_os = "linux"))]
        {
            cpal_out::list_output_devices()
        }
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        let _ = self.tx.send(AudioCmd::Shutdown);
    }
}

#[cfg(target_os = "linux")]
type PlatformSink = linux_pulse::PulseSink;

#[cfg(not(target_os = "linux"))]
type PlatformSink = cpal_out::CpalSink;

fn open_sink(device_id: &str) -> Result<PlatformSink, String> {
    let dev = if device_id.is_empty() {
        None
    } else {
        Some(device_id)
    };
    PlatformSink::open(dev)
}

fn audio_worker(rx: mpsc::Receiver<AudioCmd>, state: Arc<SharedState>) {
    let mut source: Option<AudioSource> = None;
    let mut sink: Option<PlatformSink> = None;
    let mut playing = false;
    let mut device_id = state
        .preferred_device
        .lock()
        .map(|d| d.clone())
        .unwrap_or_default();
    let mut chunk_buf: Vec<f32> = Vec::with_capacity(4096);
    let mut last_gain = state.current_gain();
    let mut frames_played: u64 = 0;
    let mut base_pos_ms: u64 = 0;

    loop {
        // Procesar comandos pendientes. En pausa/detenido bloqueamos con rx.recv() -> 0% CPU y 0 wakeups.
        let cmd_opt = if playing && source.is_some() {
            rx.try_recv().ok()
        } else {
            match rx.recv() {
                Ok(c) => Some(c),
                Err(_) => break,
            }
        };

        if let Some(cmd) = cmd_opt {
            match cmd {
                AudioCmd::Shutdown => break,
                AudioCmd::Stop => {
                    playing = false;
                    source = None;
                    if let Some(s) = sink.take() {
                        s.flush();
                    }
                    frames_played = 0;
                    base_pos_ms = 0;
                    continue;
                }
                AudioCmd::Pause => {
                    playing = false;
                    state.playing.store(false, Ordering::SeqCst);
                    if let Some(ref s) = sink {
                        s.pause();
                    }
                    continue;
                }
                AudioCmd::Play => {
                    if source.is_some() {
                        if let Some(ref s) = sink {
                            s.resume();
                        } else {
                            match open_sink(&device_id) {
                                Ok(s) => sink = Some(s),
                                Err(e) => {
                                    // Si falla el dispositivo elegido, probar el predeterminado del sistema
                                    if !device_id.is_empty() {
                                        if let Ok(s) = open_sink("") {
                                            sink = Some(s);
                                        } else {
                                            set_error(&state, e);
                                            playing = false;
                                            state.playing.store(false, Ordering::SeqCst);
                                            continue;
                                        }
                                    } else {
                                        set_error(&state, e);
                                        playing = false;
                                        state.playing.store(false, Ordering::SeqCst);
                                        continue;
                                    }
                                }
                            }
                        }
                        playing = true;
                        state.playing.store(true, Ordering::SeqCst);
                    } else {
                        playing = false;
                        state.playing.store(false, Ordering::SeqCst);
                        state.has_media.store(false, Ordering::SeqCst);
                    }
                    continue;
                }
                AudioCmd::SetDevice(new_dev) => {
                    device_id = new_dev;
                    if sink.is_some() {
                        sink = open_sink(&device_id)
                            .or_else(|_| open_sink(""))
                            .ok();
                    }
                    continue;
                }
                AudioCmd::Seek(target_ms) => {
                    if let Some(ref mut src) = source {
                        if let Some(ref s) = sink {
                            s.flush();
                        }
                        match src.seek_ms(target_ms) {
                            Ok(actual_ms) => {
                                base_pos_ms = actual_ms;
                                frames_played = 0;
                                state.position_ms.store(actual_ms, Ordering::SeqCst);
                            }
                            Err(e) => set_error(&state, e),
                        }
                    }
                    continue;
                }
                AudioCmd::Load {
                    source: src_path,
                    start_ms,
                    autoplay,
                    known_duration_ms,
                } => {
                    // Respetar si el usuario movió Puquichu desde el mezclador del sistema en Linux
                    #[cfg(target_os = "linux")]
                    if sink.is_some() && !device_id.is_empty() {
                        if let Some(ext) = linux_pulse::current_external_sink() {
                            if ext != device_id {
                                device_id = ext;
                                if let Ok(mut pref) = state.preferred_device.lock() {
                                    *pref = device_id.clone();
                                }
                            }
                        }
                    }

                    if let Some(ref s) = sink {
                        s.flush();
                    }
                    source = None;
                    frames_played = 0;
                    base_pos_ms = start_ms;

                    match AudioSource::open(&src_path, start_ms, known_duration_ms) {
                        Ok(src) => {
                            let dur = src.duration_ms().max(known_duration_ms);
                            state.duration_ms.store(dur, Ordering::SeqCst);
                            state.position_ms.store(start_ms, Ordering::SeqCst);
                            source = Some(src);
                            if autoplay {
                                if let Some(ref s) = sink {
                                    s.resume();
                                } else {
                                    sink = open_sink(&device_id)
                                        .or_else(|_| open_sink(""))
                                        .ok();
                                }
                                if sink.is_some() {
                                    playing = true;
                                    state.playing.store(true, Ordering::SeqCst);
                                } else {
                                    playing = false;
                                    state.playing.store(false, Ordering::SeqCst);
                                    // Modo sin dispositivo de salida (p. ej. CI headless):
                                    // permitir decodificación para pruebas si no hay tarjeta de sonido
                                    if std::env::var("PUQUICHU_SMOKE_TEST").is_err() {
                                        set_error(
                                            &state,
                                            "No se encontró ningún dispositivo de salida de audio."
                                                .to_string(),
                                        );
                                    }
                                }
                            } else {
                                playing = false;
                                state.playing.store(false, Ordering::SeqCst);
                            }
                        }
                        Err(e) => {
                            playing = false;
                            state.playing.store(false, Ordering::SeqCst);
                            state.has_media.store(false, Ordering::SeqCst);
                            set_error(&state, e);
                        }
                    }
                    continue;
                }
            }
        }

        if !playing {
            continue;
        }

        let Some(ref mut src) = source else {
            playing = false;
            continue;
        };

        chunk_buf.clear();
        match src.next_chunk(&mut chunk_buf) {
            Ok(true) => {
                if chunk_buf.is_empty() {
                    continue;
                }
                let target_gain = state.current_gain();
                let frames = chunk_buf.len() / OUTPUT_CHANNELS;
                // Rampa suave de volumen en el bloque para evitar clics
                if (target_gain - last_gain).abs() > 0.0005 && frames > 0 {
                    let step = (target_gain - last_gain) / frames as f32;
                    for f in 0..frames {
                        let g = last_gain + step * f as f32;
                        chunk_buf[f * 2] *= g;
                        chunk_buf[f * 2 + 1] *= g;
                    }
                    last_gain = target_gain;
                } else if (target_gain - 1.0).abs() > 0.0005 {
                    for s in &mut chunk_buf {
                        *s *= target_gain;
                    }
                }

                if let Some(ref mut s) = sink {
                    if let Err(e) = s.write(&chunk_buf) {
                        // Intentar reabrir salida por defecto si se desconectó un parlante Bluetooth
                        if let Ok(mut new_s) = open_sink("") {
                            let _ = new_s.write(&chunk_buf);
                            sink = Some(new_s);
                        } else {
                            set_error(&state, e);
                            playing = false;
                            state.playing.store(false, Ordering::SeqCst);
                            continue;
                        }
                    }
                }

                frames_played += frames as u64;
                let pos = src.position_ms().unwrap_or_else(|| {
                    base_pos_ms + (frames_played * 1000) / OUTPUT_SAMPLE_RATE as u64
                });
                state.position_ms.store(pos, Ordering::Relaxed);
                let dur = src.duration_ms();
                if dur > 0 {
                    state.duration_ms.store(dur, Ordering::Relaxed);
                }
            }
            Ok(false) => {
                // Fin natural de la canción
                if let Some(ref s) = sink {
                    s.drain();
                    s.pause();
                }
                playing = false;
                source = None;
                state.playing.store(false, Ordering::SeqCst);
                state.has_media.store(false, Ordering::SeqCst);
                state.ended.store(true, Ordering::SeqCst);
            }
            Err(e) => {
                if let Some(ref s) = sink {
                    s.pause();
                }
                playing = false;
                source = None;
                state.playing.store(false, Ordering::SeqCst);
                state.has_media.store(false, Ordering::SeqCst);
                set_error(&state, e);
            }
        }
    }
}

fn set_error(state: &SharedState, msg: String) {
    if let Ok(mut e) = state.error.lock() {
        *e = Some(msg);
    }
}
