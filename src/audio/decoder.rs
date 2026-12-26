//! Decodificador de audio:
//! 1. Archivos locales -> Symphonia 0.6 + symphonia-opus (100% Rust puro, instantáneo, ~4 MB RAM).
//! 2. Streams HTTP/HTTPS (o formatos exóticos de respaldo) -> ffmpeg a PCM f32le 48 kHz estéreo.

use crate::audio::{OUTPUT_CHANNELS, OUTPUT_SAMPLE_RATE};
use crate::config::ffmpeg_executable;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::codecs::registry::CodecRegistry;
use symphonia::core::common::Tier;
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::{Time, TimeBase};
use symphonia_opus::OpusDecoder;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub enum AudioSource {
    Local(SymphoniaSource),
    Ffmpeg(FfmpegSource),
}

impl AudioSource {
    pub fn open(source: &str, start_ms: u64, known_duration_ms: u64) -> Result<Self, String> {
        let is_remote = source.starts_with("http://") || source.starts_with("https://");
        if !is_remote {
            match SymphoniaSource::open(source, start_ms) {
                Ok(s) => return Ok(Self::Local(s)),
                Err(sym_err) => {
                    // Respaldo con ffmpeg si el contenedor/códec es inusual
                    if let Ok(ff) = FfmpegSource::open(source, start_ms, known_duration_ms) {
                        return Ok(Self::Ffmpeg(ff));
                    }
                    return Err(sym_err);
                }
            }
        }
        Ok(Self::Ffmpeg(FfmpegSource::open(
            source,
            start_ms,
            known_duration_ms,
        )?))
    }

    pub fn duration_ms(&self) -> u64 {
        match self {
            Self::Local(s) => s.duration_ms,
            Self::Ffmpeg(f) => f.duration_ms,
        }
    }

    pub fn position_ms(&self) -> Option<u64> {
        match self {
            Self::Local(s) => Some(s.position_ms),
            Self::Ffmpeg(_) => None,
        }
    }

    pub fn seek_ms(&mut self, target_ms: u64) -> Result<u64, String> {
        match self {
            Self::Local(s) => s.seek_ms(target_ms),
            Self::Ffmpeg(f) => f.seek_ms(target_ms),
        }
    }

    /// Decodifica el siguiente bloque de muestras estéreo f32 a 48 kHz.
    /// Devuelve `Ok(false)` al llegar al final natural de la pista.
    pub fn next_chunk(&mut self, out: &mut Vec<f32>) -> Result<bool, String> {
        match self {
            Self::Local(s) => s.next_chunk(out),
            Self::Ffmpeg(f) => f.next_chunk(out),
        }
    }
}

pub struct SymphoniaSource {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    time_base: Option<TimeBase>,
    duration_ms: u64,
    position_ms: u64,
    scratch: Vec<f32>,
    stereo_tmp: Vec<f32>,
    resample_phase: f64,
    prev_frame: [f32; 2],
}

impl SymphoniaSource {
    pub fn open(path_str: &str, start_ms: u64) -> Result<Self, String> {
        let path = Path::new(path_str);
        let file = File::open(path).map_err(|e| format!("No se pudo abrir el archivo: {e}"))?;
        let mss = MediaSourceStream::new(Box::new(file), Default::default());

        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(ext);
        }

        let format = symphonia::default::get_probe()
            .probe(
                &hint,
                mss,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(|e| format!("Formato de audio no compatible: {e}"))?;

        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| "El archivo no contiene pista de audio.".to_string())?;
        let track_id = track.id;
        let time_base = track.time_base;

        let codec_params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or_else(|| "Sin parámetros de códec de audio.".to_string())?
            .clone();

        let duration_ms = calc_track_duration_ms(
            track.num_frames,
            track.duration.map(|d| d.get()),
            time_base,
            codec_params.sample_rate,
        );

        let mut codecs = CodecRegistry::new();
        symphonia::default::register_enabled_codecs(&mut codecs);
        codecs.register_audio_decoder_at_tier::<OpusDecoder>(Tier::Fallback);

        let decoder = codecs
            .make_audio_decoder(&codec_params, &AudioDecoderOptions::default())
            .map_err(|e| format!("Códec de audio no soportado: {e}"))?;

        let mut me = Self {
            format,
            decoder,
            track_id,
            time_base,
            duration_ms,
            position_ms: 0,
            scratch: Vec::with_capacity(4096),
            stereo_tmp: Vec::with_capacity(4096),
            resample_phase: 0.0,
            prev_frame: [0.0, 0.0],
        };

        if start_ms > 0 {
            let _ = me.seek_ms(start_ms);
        }
        Ok(me)
    }

    pub fn seek_ms(&mut self, target_ms: u64) -> Result<u64, String> {
        let secs = (target_ms / 1000) as i64;
        let nanos = ((target_ms % 1000) * 1_000_000) as u32;
        let time = Time::try_new(secs, nanos).unwrap_or(Time::ZERO);
        let seeked = self
            .format
            .seek(
                SeekMode::Coarse,
                SeekTo::Time {
                    time,
                    track_id: Some(self.track_id),
                },
            )
            .map_err(|e| format!("No se pudo saltar en la canción: {e}"))?;
        self.decoder.reset();
        self.resample_phase = 0.0;
        self.prev_frame = [0.0, 0.0];
        let actual_ms = self
            .time_base
            .and_then(|tb| tb.calc_time(seeked.actual_ts))
            .map(time_to_ms)
            .unwrap_or(target_ms);
        self.position_ms = actual_ms;
        Ok(actual_ms)
    }

    pub fn next_chunk(&mut self, out: &mut Vec<f32>) -> Result<bool, String> {
        loop {
            let packet = match self.format.next_packet() {
                Ok(Some(p)) => p,
                Ok(None) => return Ok(false),
                Err(SymError::IoError(ref e))
                    if e.kind() == std::io::ErrorKind::UnexpectedEof =>
                {
                    return Ok(false);
                }
                Err(SymError::ResetRequired) => {
                    self.decoder.reset();
                    continue;
                }
                Err(e) => return Err(format!("Error leyendo audio: {e}")),
            };

            if packet.track_id != self.track_id {
                continue;
            }

            if let Some(tb) = self.time_base {
                if let Some(t) = tb.calc_time(packet.pts) {
                    self.position_ms = time_to_ms(t);
                }
            }

            let decoded = match self.decoder.decode(&packet) {
                Ok(buf) => buf,
                Err(SymError::DecodeError(_)) => continue, // saltar paquete corrupto aislado
                Err(e) => return Err(format!("Error decodificando audio: {e}")),
            };

            let frames = decoded.frames();
            if frames == 0 {
                continue;
            }
            let spec = decoded.spec();
            let in_rate = spec.rate().max(8000);
            let in_channels = spec.channels().count().max(1);

            let total_samples = frames * in_channels;
            self.scratch.resize(total_samples, 0.0);
            decoded.copy_to_slice_interleaved::<f32, _>(&mut self.scratch);

            // Convertir a estéreo (2 canales)
            self.stereo_tmp.clear();
            self.stereo_tmp.reserve(frames * OUTPUT_CHANNELS);
            match in_channels {
                1 => {
                    for &s in &self.scratch {
                        self.stereo_tmp.push(s);
                        self.stereo_tmp.push(s);
                    }
                }
                2 => {
                    self.stereo_tmp.extend_from_slice(&self.scratch);
                }
                n => {
                    for frame in self.scratch.chunks_exact(n) {
                        self.stereo_tmp.push(frame[0]);
                        self.stereo_tmp.push(frame[1]);
                    }
                }
            }

            // Remuestrear a 48 kHz si el archivo viene a 44.1 kHz, 24 kHz, etc.
            if in_rate == OUTPUT_SAMPLE_RATE {
                out.extend_from_slice(&self.stereo_tmp);
            } else {
                resample_linear_stereo(
                    &self.stereo_tmp,
                    in_rate,
                    OUTPUT_SAMPLE_RATE,
                    &mut self.resample_phase,
                    &mut self.prev_frame,
                    out,
                );
            }
            return Ok(true);
        }
    }
}

fn calc_track_duration_ms(
    num_frames: Option<u64>,
    duration: Option<u64>,
    time_base: Option<TimeBase>,
    sample_rate: Option<u32>,
) -> u64 {
    if let (Some(dur), Some(tb)) = (duration, time_base) {
        if let Some(t) = tb.calc_time(symphonia::core::units::Timestamp::new(dur as i64)) {
            return time_to_ms(t);
        }
    }
    if let (Some(frames), Some(sr)) = (num_frames, sample_rate) {
        if sr > 0 {
            return (frames * 1000) / sr as u64;
        }
    }
    0
}

fn time_to_ms(t: Time) -> u64 {
    let secs = t.as_secs_f64();
    if secs <= 0.0 {
        0
    } else {
        (secs * 1000.0) as u64
    }
}

fn resample_linear_stereo(
    input: &[f32],
    in_rate: u32,
    out_rate: u32,
    phase: &mut f64,
    prev: &mut [f32; 2],
    out: &mut Vec<f32>,
) {
    let in_frames = input.len() / 2;
    if in_frames == 0 {
        return;
    }
    let ratio = in_rate as f64 / out_rate as f64;
    let mut pos = *phase;

    while pos < in_frames as f64 {
        let idx = pos.floor() as isize;
        let frac = (pos - idx as f64) as f32;

        let f0 = if idx < 0 {
            *prev
        } else {
            let i = (idx as usize).min(in_frames - 1) * 2;
            [input[i], input[i + 1]]
        };
        let f1 = {
            let i = ((idx + 1).max(0) as usize).min(in_frames - 1) * 2;
            [input[i], input[i + 1]]
        };

        out.push(f0[0] + (f1[0] - f0[0]) * frac);
        out.push(f0[1] + (f1[1] - f0[1]) * frac);
        pos += ratio;
    }

    *phase = pos - in_frames as f64;
    let last = (in_frames - 1) * 2;
    *prev = [input[last], input[last + 1]];
}

pub struct FfmpegSource {
    source: String,
    duration_ms: u64,
    child: Child,
    reader: BufReader<ChildStdout>,
    byte_buf: Vec<u8>,
}

impl FfmpegSource {
    pub fn open(source: &str, start_ms: u64, known_duration_ms: u64) -> Result<Self, String> {
        let (child, reader) = spawn_ffmpeg(source, start_ms)?;
        Ok(Self {
            source: source.to_string(),
            duration_ms: known_duration_ms,
            child,
            reader,
            byte_buf: vec![0u8; 4096 * 4],
        })
    }

    pub fn seek_ms(&mut self, target_ms: u64) -> Result<u64, String> {
        self.kill_child();
        let (child, reader) = spawn_ffmpeg(&self.source, target_ms)?;
        self.child = child;
        self.reader = reader;
        Ok(target_ms)
    }

    pub fn next_chunk(&mut self, out: &mut Vec<f32>) -> Result<bool, String> {
        let mut filled = 0usize;
        // Leer múltiplo de 8 bytes (1 frame = 2 canales * 4 bytes f32)
        let target = 2048 * 8;
        if self.byte_buf.len() < target {
            self.byte_buf.resize(target, 0);
        }
        while filled < target {
            match self.reader.read(&mut self.byte_buf[filled..target]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(format!("Error leyendo flujo de audio: {e}")),
            }
        }
        let aligned = filled - (filled % 8);
        if aligned == 0 {
            return Ok(false);
        }
        out.reserve(aligned / 4);
        for chunk in self.byte_buf[..aligned].chunks_exact(4) {
            out.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        Ok(true)
    }

    fn kill_child(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for FfmpegSource {
    fn drop(&mut self) {
        self.kill_child();
    }
}

fn spawn_ffmpeg(source: &str, start_ms: u64) -> Result<(Child, BufReader<ChildStdout>), String> {
    let bin = ffmpeg_executable()
        .ok_or_else(|| "Se requiere ffmpeg para reproducir audio en línea.".to_string())?;
    let mut cmd = Command::new(bin);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.args(["-nostdin", "-loglevel", "error"]);
    if source.starts_with("http://") || source.starts_with("https://") {
        cmd.args([
            "-reconnect",
            "1",
            "-reconnect_streamed",
            "1",
            "-reconnect_delay_max",
            "3",
        ]);
    }
    if start_ms > 0 {
        let sec = format!("{:.3}", start_ms as f64 / 1000.0);
        cmd.args(["-ss", &sec]);
    }
    cmd.args([
        "-i",
        source,
        "-vn",
        "-f",
        "f32le",
        "-acodec",
        "pcm_f32le",
        "-ar",
        &OUTPUT_SAMPLE_RATE.to_string(),
        "-ac",
        &OUTPUT_CHANNELS.to_string(),
        "pipe:1",
    ]);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("No se pudo iniciar ffmpeg: {e}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Sin salida de audio desde ffmpeg.".to_string())?;
    Ok((child, BufReader::with_capacity(32 * 1024, stdout)))
}
