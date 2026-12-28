//! Salida de audio nativa para Linux vía PulseAudio / PipeWire (pipewire-pulse).
//! Evita el problema de Qt/PipeWire (node.dont-reconnect=true) y funciona limpio con Bluetooth.

use crate::audio::{AudioDevice, OUTPUT_CHANNELS, OUTPUT_SAMPLE_RATE};
use crate::config::APP_NAME;
use libpulse_binding::sample::{Format, Spec};
use libpulse_binding::stream::Direction;
use libpulse_simple_binding::Simple;
use std::process::{Command, Stdio};

pub struct PulseSink {
    simple: Simple,
}

impl PulseSink {
    pub fn open(device: Option<&str>) -> Result<Self, String> {
        let spec = Spec {
            format: Format::F32le,
            channels: OUTPUT_CHANNELS as u8,
            rate: OUTPUT_SAMPLE_RATE,
        };
        if !spec.is_valid() {
            return Err("Especificación de audio inválida.".to_string());
        }
        let simple = Simple::new(
            None,
            APP_NAME,
            Direction::Playback,
            device,
            "Música",
            &spec,
            None,
            None,
        )
        .map_err(|e| format!("No se pudo abrir la salida de audio (PulseAudio): {e}"))?;
        Ok(Self { simple })
    }

    pub fn write(&mut self, samples: &[f32]) -> Result<(), String> {
        if samples.is_empty() {
            return Ok(());
        }
        let bytes: &[u8] = unsafe {
            std::slice::from_raw_parts(
                samples.as_ptr() as *const u8,
                std::mem::size_of_val(samples),
            )
        };
        self.simple
            .write(bytes)
            .map_err(|e| format!("Error escribiendo audio: {e}"))
    }

    pub fn flush(&self) {
        let _ = self.simple.flush();
    }

    pub fn pause(&self) {
        self.flush();
    }

    pub fn resume(&self) {}

    pub fn drain(&self) {
        let _ = self.simple.drain();
    }
}

pub fn list_output_devices() -> Vec<AudioDevice> {
    let Ok(out) = Command::new("pactl")
        .args(["list", "sinks"])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut devices = Vec::new();
    for block in text.split("Sink #").skip(1) {
        let mut id = String::new();
        let mut desc = String::new();
        for line in block.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("Name:") {
                id = rest.trim().to_string();
            } else if let Some(rest) = trimmed.strip_prefix("Description:") {
                desc = rest.trim().to_string();
            }
        }
        if !id.is_empty() {
            devices.push(AudioDevice {
                name: if desc.is_empty() { id.clone() } else { desc },
                id,
            });
        }
    }
    devices
}

/// Si el usuario movió Puquichu de parlante desde el mezclador del sistema, devuelve ese sink.
pub fn current_external_sink() -> Option<String> {
    let pid_line = format!("application.process.id = \"{}\"", std::process::id());
    let si = Command::new("pactl")
        .args(["list", "sink-inputs"])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !si.status.success() {
        return None;
    }
    let si_text = String::from_utf8_lossy(&si.stdout);
    let mut sink_idx = None;
    for block in si_text.split("Sink Input #").skip(1) {
        if block.contains(&pid_line) {
            for line in block.lines() {
                let t = line.trim();
                if let Some(rest) = t.strip_prefix("Sink:") {
                    sink_idx = Some(rest.trim().to_string());
                    break;
                }
            }
        }
    }
    let sink_idx = sink_idx?;
    let sinks = Command::new("pactl")
        .args(["list", "sinks", "short"])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let sinks_text = String::from_utf8_lossy(&sinks.stdout);
    for line in sinks_text.lines() {
        let mut parts = line.split('\t');
        if parts.next().map(|s| s.trim()) == Some(sink_idx.as_str()) {
            if let Some(name) = parts.next() {
                return Some(name.trim().to_string());
            }
        }
    }
    None
}
