//! Rankings públicos de Deezer (Top Perú, Top mundial) y Top real de artistas.

use crate::config::paths;
use crate::genre::{norm_text, safe_id};
use crate::services::{download_file, http_get_json};
use serde::{Deserialize, Serialize};
use std::fs;
use std::thread;
use std::time::{Duration, SystemTime};

pub const CHART_CACHE_HOURS: u64 = 6;
pub const ARTIST_CACHE_HOURS: u64 = 24;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartTrack {
    pub title: String,
    pub artist: String,
    pub duration: i64,
    pub cover: String,
    pub query: String,
}

pub fn chart_source(kind: &str) -> Option<(&'static str, &'static str)> {
    match kind {
        "peru" => Some((
            "Top Perú",
            "https://api.deezer.com/playlist/1362518525/tracks?limit=50",
        )),
        "global" => Some((
            "Top mundial",
            "https://api.deezer.com/chart/0/tracks?limit=50",
        )),
        _ => None,
    }
}

fn fetch_cover(url: &str, key: &str) -> String {
    if url.is_empty() {
        return String::new();
    }
    let dir = &paths().search_cache_dir;
    let _ = fs::create_dir_all(dir);
    let dest = dir.join(format!("dz_{}.jpg", safe_id(key)));
    if !dest.exists() && !download_file(url, &dest, 10, 5 * 1024 * 1024) {
        return String::new();
    }
    dest.to_string_lossy().to_string()
}

fn fetch_covers_parallel(items: &[(String, String)]) -> Vec<String> {
    let mut results = vec![String::new(); items.len()];
    let chunk_size = (items.len() / 6).max(1);
    thread::scope(|s| {
        let mut handles = Vec::new();
        for (chunk_idx, chunk) in items.chunks(chunk_size).enumerate() {
            let start = chunk_idx * chunk_size;
            handles.push((
                start,
                s.spawn(move || {
                    chunk
                        .iter()
                        .map(|(url, key)| fetch_cover(url, key))
                        .collect::<Vec<_>>()
                }),
            ));
        }
        for (start, h) in handles {
            if let Ok(paths) = h.join() {
                for (i, p) in paths.into_iter().enumerate() {
                    if start + i < results.len() {
                        results[start + i] = p;
                    }
                }
            }
        }
    });
    results
}

fn is_fresh(path: &std::path::Path, hours: u64) -> bool {
    let Ok(meta) = path.metadata() else {
        return false;
    };
    let Ok(mtime) = meta.modified() else {
        return false;
    };
    SystemTime::now()
        .duration_since(mtime)
        .map(|d| d < Duration::from_secs(hours * 3600))
        .unwrap_or(false)
}

pub fn fetch_deezer_chart(kind: &str, force: bool) -> Result<Vec<ChartTrack>, String> {
    let (_title, url) = chart_source(kind).ok_or_else(|| format!("Ranking desconocido: {kind}"))?;
    let cache = paths().search_cache_dir.join(format!("chart_{kind}.json"));
    if force {
        let _ = fs::remove_file(&cache);
    } else if is_fresh(&cache, CHART_CACHE_HOURS) {
        if let Ok(text) = fs::read_to_string(&cache) {
            if let Ok(tracks) = serde_json::from_str::<Vec<ChartTrack>>(&text) {
                return Ok(tracks);
            }
        }
    }

    let json = http_get_json(url, 12)?;
    let data = json
        .get("data")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let cover_reqs: Vec<(String, String)> = data
        .iter()
        .map(|t| {
            let album = t.get("album");
            let cover_url = album
                .and_then(|a| a.get("cover_big"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let key = album
                .and_then(|a| a.get("id"))
                .or_else(|| t.get("id"))
                .map(|v| v.to_string())
                .unwrap_or_default();
            (cover_url, key)
        })
        .collect();
    let covers = fetch_covers_parallel(&cover_reqs);

    let mut tracks = Vec::with_capacity(data.len());
    for (t, cover) in data.iter().zip(covers.into_iter()) {
        let artist = t
            .get("artist")
            .and_then(|a| a.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let title = t
            .get("title_short")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .or_else(|| t.get("title").and_then(|v| v.as_str()))
            .unwrap_or("")
            .to_string();
        let duration = t.get("duration").and_then(|v| v.as_i64()).unwrap_or(0);
        let query = format!("{artist} - {title}");
        tracks.push(ChartTrack {
            title,
            artist,
            duration,
            cover,
            query,
        });
    }

    if let Ok(serialized) = serde_json::to_string(&tracks) {
        let _ = fs::write(&cache, serialized);
    }
    Ok(tracks)
}

pub fn fetch_deezer_artist_top(artist: &str, limit: usize) -> Result<Vec<ChartTrack>, String> {
    let norm_artist = norm_text(artist).trim().to_string();
    if norm_artist.is_empty()
        || matches!(
            norm_artist.as_str(),
            "artista desconocido" | "youtube" | "youtube music"
        )
    {
        return Ok(Vec::new());
    }

    let key: String = norm_artist
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let cache = paths()
        .search_cache_dir
        .join(format!("artist_{}.json", safe_id(&key)));
    if is_fresh(&cache, ARTIST_CACHE_HOURS) {
        if let Ok(text) = fs::read_to_string(&cache) {
            if let Ok(tracks) = serde_json::from_str::<Vec<ChartTrack>>(&text) {
                return Ok(tracks);
            }
        }
    }

    let encoded = url_encode(artist);
    let search_url = format!("https://api.deezer.com/search/artist?limit=15&q={encoded}");
    let found = http_get_json(&search_url, 12)?
        .get("data")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let best = found
        .into_iter()
        .filter(|a| {
            let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
            norm_text(name).trim() == norm_artist
        })
        .max_by_key(|a| a.get("nb_fan").and_then(|v| v.as_u64()).unwrap_or(0));

    let mut tracks = Vec::new();
    if let Some(best_artist) = best {
        let best_id = best_artist
            .get("id")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let best_name = best_artist
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(artist)
            .to_string();
        if best_id > 0 {
            let top_url = format!("https://api.deezer.com/artist/{best_id}/top?limit={limit}");
            let data = http_get_json(&top_url, 12)?
                .get("data")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();

            let cover_reqs: Vec<(String, String)> = data
                .iter()
                .map(|t| {
                    let album = t.get("album");
                    let cover_url = album
                        .and_then(|a| a.get("cover_big"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let k = album
                        .and_then(|a| a.get("id"))
                        .or_else(|| t.get("id"))
                        .map(|v| v.to_string())
                        .unwrap_or_default();
                    (cover_url, k)
                })
                .collect();
            let covers = fetch_covers_parallel(&cover_reqs);

            for (t, cover) in data.iter().zip(covers.into_iter()) {
                let title = t
                    .get("title_short")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .or_else(|| t.get("title").and_then(|v| v.as_str()))
                    .unwrap_or("")
                    .to_string();
                let name = t
                    .get("artist")
                    .and_then(|a| a.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or(&best_name)
                    .to_string();
                let duration = t.get("duration").and_then(|v| v.as_i64()).unwrap_or(0);
                let query = format!("{name} - {title}");
                tracks.push(ChartTrack {
                    title,
                    artist: name,
                    duration,
                    cover,
                    query,
                });
            }
        }
    }

    if let Ok(serialized) = serde_json::to_string(&tracks) {
        let _ = fs::write(&cache, serialized);
    }
    Ok(tracks)
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
