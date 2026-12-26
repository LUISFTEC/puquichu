//! Salida de audio nativa para Windows (WASAPI) y macOS (CoreAudio) vía cpal.

use crate::audio::{AudioDevice, OUTPUT_CHANNELS, OUTPUT_SAMPLE_RATE};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

const MAX_BUFFER_SAMPLES: usize = OUTPUT_SAMPLE_RATE as usize * OUTPUT_CHANNELS / 4; // ~250 ms

pub struct CpalSink {
    _stream: Stream,
    queue: Arc<(Mutex<VecDeque<f32>>, Condvar)>,
}

impl CpalSink {
    pub fn open(device_id: Option<&str>) -> Result<Self, String> {
        let host = cpal::default_host();
        let device = if let Some(wanted) = device_id {
            host.output_devices()
                .ok()
                .and_then(|mut iter| {
                    iter.find(|d| d.name().map(|n| n == wanted).unwrap_or(false))
                })
                .or_else(|| host.default_output_device())
        } else {
            host.default_output_device()
        }
        .ok_or_else(|| "No se encontró dispositivo de salida de audio.".to_string())?;

        let default_cfg = device
            .default_output_config()
            .map_err(|e| format!("Error leyendo configuración de audio: {e}"))?;

        let channels = default_cfg.channels().max(1);
        let sample_rate = default_cfg.sample_rate().0;
        let config = StreamConfig {
            channels,
            sample_rate: cpal::SampleRate(sample_rate),
            buffer_size: cpal::BufferSize::Default,
        };

        let queue = Arc::new((
            Mutex::new(VecDeque::<f32>::with_capacity(MAX_BUFFER_SAMPLES)),
            Condvar::new(),
        ));
        let q_cb = Arc::clone(&queue);
        let ratio = OUTPUT_SAMPLE_RATE as f64 / sample_rate as f64;
        let mut resampler = StreamResampler::new(ratio);

        let err_fn = |err| {
            eprintln!("Error en flujo cpal: {err}");
        };

        let stream = match default_cfg.sample_format() {
            SampleFormat::F32 => device
                .build_output_stream(
                    &config,
                    move |data: &mut [f32], _| {
                        fill_output_f32(&q_cb, data, channels as usize, &mut resampler);
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| format!("No se pudo abrir flujo de audio: {e}"))?,
            SampleFormat::I16 => device
                .build_output_stream(
                    &config,
                    move |data: &mut [i16], _| {
                        let mut tmp = vec![0.0_f32; data.len()];
                        fill_output_f32(&q_cb, &mut tmp, channels as usize, &mut resampler);
                        for (o, &s) in data.iter_mut().zip(tmp.iter()) {
                            *o = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                        }
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| format!("No se pudo abrir flujo de audio: {e}"))?,
            _ => {
                return Err("Formato de dispositivo de audio no soportado.".to_string());
            }
        };

        stream
            .play()
            .map_err(|e| format!("No se pudo iniciar reproducción: {e}"))?;

        Ok(Self {
            _stream: stream,
            queue,
        })
    }

    pub fn write(&mut self, samples: &[f32]) -> Result<(), String> {
        let (lock, cvar) = &*self.queue;
        let mut guard = lock.lock().map_err(|_| "Audio lock poisoned".to_string())?;
        while guard.len() > MAX_BUFFER_SAMPLES {
            let (g, _) = cvar
                .wait_timeout(guard, Duration::from_millis(20))
                .map_err(|_| "Audio condvar error".to_string())?;
            guard = g;
        }
        guard.extend(samples.iter().copied());
        Ok(())
    }

    pub fn flush(&self) {
        let (lock, cvar) = &*self.queue;
        if let Ok(mut guard) = lock.lock() {
            guard.clear();
            cvar.notify_all();
        }
    }

    pub fn drain(&self) {
        let (lock, _) = &*self.queue;
        for _ in 0..40 {
            let empty = lock.lock().map(|g| g.is_empty()).unwrap_or(true);
            if empty {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

struct StreamResampler {
    ratio: f64,
    phase: f64,
    cur: [f32; 2],
    next: [f32; 2],
    initialized: bool,
}

impl StreamResampler {
    fn new(ratio: f64) -> Self {
        Self {
            ratio,
            phase: 0.0,
            cur: [0.0, 0.0],
            next: [0.0, 0.0],
            initialized: false,
        }
    }

    fn next_frame(&mut self, guard: &mut VecDeque<f32>) -> [f32; 2] {
        if (self.ratio - 1.0).abs() < 1e-4 {
            let l = guard.pop_front().unwrap_or(0.0);
            let r = guard.pop_front().unwrap_or(0.0);
            return [l, r];
        }
        if !self.initialized {
            if guard.len() >= 4 {
                self.cur = [
                    guard.pop_front().unwrap_or(0.0),
                    guard.pop_front().unwrap_or(0.0),
                ];
                self.next = [
                    guard.pop_front().unwrap_or(0.0),
                    guard.pop_front().unwrap_or(0.0),
                ];
                self.initialized = true;
            } else {
                return [0.0, 0.0];
            }
        }
        while self.phase >= 1.0 {
            self.phase -= 1.0;
            self.cur = self.next;
            let l = guard.pop_front().unwrap_or(0.0);
            let r = guard.pop_front().unwrap_or(0.0);
            self.next = [l, r];
        }
        let frac = self.phase as f32;
        let out = [
            self.cur[0] + (self.next[0] - self.cur[0]) * frac,
            self.cur[1] + (self.next[1] - self.cur[1]) * frac,
        ];
        self.phase += self.ratio;
        out
    }
}

fn fill_output_f32(
    queue: &Arc<(Mutex<VecDeque<f32>>, Condvar)>,
    out: &mut [f32],
    out_channels: usize,
    resampler: &mut StreamResampler,
) {
    let (lock, cvar) = &**queue;
    let Ok(mut guard) = lock.lock() else {
        out.fill(0.0);
        return;
    };
    for frame in out.chunks_mut(out_channels) {
        let [l, r] = resampler.next_frame(&mut guard);
        if out_channels == 1 {
            frame[0] = (l + r) * 0.5;
        } else {
            frame[0] = l;
            frame[1] = r;
            for ch in frame.iter_mut().skip(2) {
                *ch = 0.0;
            }
        }
    }
    if guard.len() < MAX_BUFFER_SAMPLES / 2 {
        cvar.notify_one();
    }
}

pub fn list_output_devices() -> Vec<AudioDevice> {
    let host = cpal::default_host();
    let Ok(devs) = host.output_devices() else {
        return Vec::new();
    };
    devs.filter_map(|d| {
        let name = d.name().ok()?;
        Some(AudioDevice {
            id: name.clone(),
            name,
        })
    })
    .collect()
}
