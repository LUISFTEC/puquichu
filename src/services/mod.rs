//! Servicios externos: HTTP ligero, Deezer (rankings y top de artistas) y yt-dlp bajo demanda.

pub mod deezer;
pub mod ytdlp;

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

/// Descarga atómica (.part -> destino) solo HTTPS, con límite de tiempo y tamaño.
pub fn download_file(url: &str, dest: &Path, timeout_secs: u64, max_bytes: usize) -> bool {
    if !url.starts_with("https://") {
        return false;
    }
    if let Some(parent) = dest.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = dest.with_file_name(format!(
        "{}.part",
        dest.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "dl".to_string())
    ));

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent("Mozilla/5.0")
        .build();

    let Ok(resp) = agent.get(url).call() else {
        return false;
    };

    let mut reader = resp.into_reader();
    let Ok(mut file) = File::create(&tmp) else {
        return false;
    };

    let mut buf = [0u8; 32 * 1024];
    let mut total = 0usize;
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                total += n;
                if total > max_bytes {
                    drop(file);
                    let _ = fs::remove_file(&tmp);
                    return false;
                }
                if file.write_all(&buf[..n]).is_err() {
                    drop(file);
                    let _ = fs::remove_file(&tmp);
                    return false;
                }
            }
            Err(_) => {
                drop(file);
                let _ = fs::remove_file(&tmp);
                return false;
            }
        }
    }
    let _ = file.flush();
    drop(file);
    if fs::rename(&tmp, dest).is_ok() {
        true
    } else {
        let _ = fs::remove_file(&tmp);
        false
    }
}

pub fn http_get_json(url: &str, timeout_secs: u64) -> Result<serde_json::Value, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent("Mozilla/5.0")
        .build();
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("Error de red: {e}"))?;
    resp.into_json::<serde_json::Value>()
        .map_err(|e| format!("JSON inválido: {e}"))
}
