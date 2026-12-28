//! Motor yt-dlp bajo demanda (0 MB en RAM cuando no se busca ni descarga).

use crate::config::{ffmpeg_executable, paths, ytdlp_executable, Settings};
use crate::db::{self, Song};
use crate::genre::{detect_genre, extract_artist_from_title, genre_folder, safe_id, sanitize_filename};
use crate::services::download_file;
use lru::LruCache;
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone)]
pub struct YtResult {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub duration: i64,
    pub views: u64,
    pub url: String,
    pub thumb: String,
    pub local_song: Option<Song>,
}

#[derive(Debug, Clone)]
pub struct OnlineItem {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub channel: String,
    pub duration: i64,
    pub url: String,
    pub thumb: String,
    pub cover: String,
    pub query: String,
}

#[derive(Debug, Clone)]
pub struct DownloadJob {
    pub id: String,
    pub title: String,
    pub query: String,
    pub url: String,
    pub favorite: bool,
}

fn configure_cmd(cmd: &mut Command) {
    cmd.stdin(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

fn require_ytdlp() -> Result<PathBuf, String> {
    ytdlp_executable().ok_or_else(|| {
        "No se encontró yt-dlp. Instálalo o pulsa «Actualizar» en Ajustes → Mantenimiento."
            .to_string()
    })
}

pub fn ytdlp_version() -> Option<String> {
    let bin = ytdlp_executable()?;
    let mut cmd = Command::new(bin);
    configure_cmd(&mut cmd);
    let out = cmd.arg("--version").output().ok()?;
    if out.status.success() {
        let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !v.is_empty() {
            return Some(v);
        }
    }
    None
}

pub fn download_latest_ytdlp() -> Result<String, String> {
    let url = if cfg!(target_os = "windows") {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe"
    } else if cfg!(target_os = "macos") {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_macos"
    } else {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux"
    };
    let dest = &paths().ytdlp_override;
    if !download_file(url, dest, 90, 60 * 1024 * 1024) {
        return Err("No se pudo descargar la última versión de yt-dlp.".to_string());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dest, fs::Permissions::from_mode(0o755));
    }
    let mut cmd = Command::new(dest);
    configure_cmd(&mut cmd);
    let out = cmd
        .arg("--version")
        .output()
        .map_err(|e| format!("El binario descargado no pudo ejecutarse: {e}"))?;
    if !out.status.success() {
        let _ = fs::remove_file(dest);
        return Err("El archivo descargado no parece una versión válida de yt-dlp.".to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn fetch_search_thumb(video_id: &str, timeout_secs: u64) -> String {
    let dir = &paths().search_cache_dir;
    let _ = fs::create_dir_all(dir);
    let vid = safe_id(video_id);
    let dest = dir.join(format!("{vid}.jpg"));
    if !dest.exists()
        && !download_file(
            &format!("https://i.ytimg.com/vi/{vid}/mqdefault.jpg"),
            &dest,
            timeout_secs,
            2 * 1024 * 1024,
        )
    {
        return String::new();
    }
    dest.to_string_lossy().to_string()
}

pub fn search_youtube(query: &str, max_results: usize) -> Result<Vec<YtResult>, String> {
    let bin = require_ytdlp()?;
    let mut cmd = Command::new(bin);
    configure_cmd(&mut cmd);
    let out = cmd
        .args([
            "--flat-playlist",
            "--dump-json",
            "--no-warnings",
            "--quiet",
            "--socket-timeout",
            "20",
            &format!("ytsearch{max_results}:{query}"),
        ])
        .output()
        .map_err(|e| format!("No se pudo ejecutar yt-dlp: {e}"))?;

    if !out.status.success() && out.stdout.is_empty() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Error al buscar en YouTube.".to_string()
        } else {
            err
        });
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut entries: Vec<Value> = Vec::new();
    for line in stdout.lines() {
        if let Ok(v) = serde_json::from_str::<Value>(line) {
            if v.get("id").and_then(|i| i.as_str()).is_some() {
                entries.push(v);
            }
        }
    }

    let known: HashMap<String, Song> = db::get_all_songs()
        .unwrap_or_default()
        .into_iter()
        .filter(|s| !s.source_id.is_empty() && Path::new(&s.file_path).exists())
        .map(|s| (s.source_id.clone(), s))
        .collect();

    let ids: Vec<String> = entries
        .iter()
        .filter_map(|e| e.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()))
        .collect();

    let thumbs: Vec<String> = thread::scope(|s| {
        let handles: Vec<_> = ids
            .iter()
            .map(|vid| s.spawn(move || fetch_search_thumb(vid, 6)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_default())
            .collect()
    });

    let mut results = Vec::with_capacity(entries.len());
    for (entry, thumb) in entries.into_iter().zip(thumbs) {
        let vid = entry
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let title = entry
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Sin título")
            .to_string();
        let channel = entry
            .get("channel")
            .or_else(|| entry.get("uploader"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let duration = entry
            .get("duration")
            .and_then(|v| v.as_f64())
            .map(|d| d as i64)
            .unwrap_or(0);
        let views = entry
            .get("view_count")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let url = entry
            .get("url")
            .and_then(|v| v.as_str())
            .filter(|u| u.starts_with("http"))
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={vid}"));
        let local_song = known.get(&vid).cloned();
        results.push(YtResult {
            id: vid,
            title,
            channel,
            duration,
            views,
            url,
            thumb,
            local_song,
        });
    }
    Ok(results)
}

const UNWANTED_VERSIONS: &[&str] = &[
    "live",
    "en vivo",
    "karaoke",
    "cover",
    "remix",
    "slowed",
    "sped up",
    "8d",
    "instrumental",
    "reaction",
];

fn pick_best_video(entries: &[Value], query: &str, target_duration: i64) -> Option<Value> {
    let q = query.to_lowercase();
    let mut best: Option<(f64, Value)> = None;
    for (rank, e) in entries.iter().enumerate() {
        if e.get("id").and_then(|v| v.as_str()).is_none() {
            continue;
        }
        let title = e
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_lowercase();
        let mut score = (rank as f64) * 2.0;
        for w in UNWANTED_VERSIONS {
            if title.contains(w) && !q.contains(w) {
                score += 8.0;
            }
        }
        let dur = e
            .get("duration")
            .and_then(|v| v.as_f64())
            .map(|d| d as i64)
            .unwrap_or(0);
        if target_duration > 0 && dur > 0 {
            score += ((dur - target_duration).abs() as f64 / 6.0).min(20.0);
        } else if dur > 900 {
            score += 10.0;
        }
        if best.as_ref().map(|(bs, _)| score < *bs).unwrap_or(true) {
            best = Some((score, e.clone()));
        }
    }
    best.map(|(_, v)| v)
}

fn format_selector(audio_fmt: &str) -> &'static str {
    match audio_fmt {
        "m4a" => "bestaudio[ext=m4a]/bestaudio/best",
        "mp3_320" => "bestaudio/best",
        _ => "bestaudio[acodec=opus]/bestaudio/best",
    }
}

struct CachedStream {
    at: Instant,
    item: OnlineItem,
    stream_url: String,
}

fn stream_cache() -> &'static Mutex<LruCache<(String, String), CachedStream>> {
    static CACHE: OnceLock<Mutex<LruCache<(String, String), CachedStream>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(LruCache::new(NonZeroUsize::new(64).unwrap())))
}

const STREAM_CACHE_TTL: Duration = Duration::from_secs(20 * 60);

pub fn resolve_stream_url(
    mut item: OnlineItem,
    audio_fmt: &str,
) -> Result<(OnlineItem, String), String> {
    let bin = require_ytdlp()?;

    if item.id.is_empty() {
        let mut cmd = Command::new(&bin);
        configure_cmd(&mut cmd);
        let out = cmd
            .args([
                "--flat-playlist",
                "--dump-json",
                "--no-warnings",
                "--quiet",
                "--socket-timeout",
                "20",
                &format!("ytsearch6:{}", item.query),
            ])
            .output()
            .map_err(|e| format!("No se pudo ejecutar yt-dlp: {e}"))?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        let entries: Vec<Value> = stdout
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .collect();
        let chosen = pick_best_video(&entries, &item.query, item.duration)
            .ok_or_else(|| "No se encontró esa canción en YouTube.".to_string())?;
        let vid = chosen
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        item.id = vid.clone();
        item.url = format!("https://www.youtube.com/watch?v={vid}");
        if item.channel.is_empty() {
            item.channel = chosen
                .get("channel")
                .or_else(|| chosen.get("uploader"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
        }
        if item.duration <= 0 {
            item.duration = chosen
                .get("duration")
                .and_then(|v| v.as_f64())
                .map(|d| d as i64)
                .unwrap_or(0);
        }
        if item.title.is_empty() {
            item.title = chosen
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or(&item.query)
                .to_string();
        }
    }

    let cache_key = (item.id.clone(), audio_fmt.to_string());
    if let Ok(mut guard) = stream_cache().lock() {
        if let Some(entry) = guard.get(&cache_key) {
            if entry.at.elapsed() < STREAM_CACHE_TTL {
                let mut merged = entry.item.clone();
                if !item.title.is_empty() {
                    merged.title = item.title;
                }
                if !item.artist.is_empty() {
                    merged.artist = item.artist;
                }
                if !item.cover.is_empty() {
                    merged.cover = item.cover;
                }
                return Ok((merged, entry.stream_url.clone()));
            }
        }
    }

    let mut cmd = Command::new(&bin);
    configure_cmd(&mut cmd);
    let out = cmd
        .args([
            "--dump-single-json",
            "--no-warnings",
            "--quiet",
            "--no-playlist",
            "--socket-timeout",
            "20",
            "-f",
            format_selector(audio_fmt),
            &item.url,
        ])
        .output()
        .map_err(|e| format!("Error al obtener audio: {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "YouTube no entregó el audio.".to_string()
        } else {
            err
        });
    }

    let info: Value = serde_json::from_slice(&out.stdout)
        .map_err(|_| "Respuesta inesperada de yt-dlp.".to_string())?;
    let stream_url = info
        .get("url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if stream_url.is_empty() {
        return Err("YouTube no entregó el enlace de audio.".to_string());
    }
    if item.title.is_empty() {
        item.title = info
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
    }
    let dur = info
        .get("duration")
        .and_then(|v| v.as_f64())
        .map(|d| d as i64)
        .unwrap_or(0);
    if dur > 0 {
        item.duration = dur;
    }
    if item.thumb.is_empty() && item.cover.is_empty() {
        item.thumb = fetch_search_thumb(&item.id, 3);
    }

    if let Ok(mut guard) = stream_cache().lock() {
        guard.put(
            cache_key,
            CachedStream {
                at: Instant::now(),
                item: item.clone(),
                stream_url: stream_url.clone(),
            },
        );
    }
    Ok((item, stream_url))
}

pub fn download_song<F>(
    job: &DownloadJob,
    settings: &Settings,
    mut on_progress: F,
) -> Result<(Song, bool), String>
where
    F: FnMut(Option<u8>),
{
    if !job.id.is_empty() {
        if let Ok(Some(existing)) = db::get_song_by_source_id(&job.id) {
            if Path::new(&existing.file_path).exists() {
                return Ok((existing, false));
            }
        }
    }

    let bin = require_ytdlp()?;
    let base_dl = PathBuf::from(&settings.download_dir);
    let _ = fs::create_dir_all(&base_dl);
    let temp_dir = base_dl.join(".tmp");
    let _ = fs::create_dir_all(&temp_dir);

    let target = if !job.url.is_empty() {
        job.url.clone()
    } else {
        format!("ytsearch1:{}", job.query)
    };

    let mut cmd = Command::new(&bin);
    configure_cmd(&mut cmd);
    cmd.args([
        "--no-playlist",
        "--no-warnings",
        "--newline",
        "--socket-timeout",
        "20",
        "--write-info-json",
        "-o",
        &temp_dir.join("%(id)s.%(ext)s").to_string_lossy(),
        "-f",
        format_selector(&settings.audio_format),
    ]);

    if let Some(ff) = ffmpeg_executable() {
        if let Some(parent) = ff.parent() {
            cmd.args(["--ffmpeg-location", &parent.to_string_lossy()]);
        }
        match settings.audio_format.as_str() {
            "mp3_320" => {
                cmd.args(["-x", "--audio-format", "mp3", "--audio-quality", "320K"]);
            }
            "m4a" => {}
            _ => {
                cmd.args(["-x", "--audio-format", "opus"]);
            }
        }
    }
    cmd.arg(&target);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("No se pudo iniciar yt-dlp: {e}"))?;

    let pct_re = Regex::new(r"\[download\]\s+(\d+(?:\.\d+)?)%").unwrap();
    let mut info_json_path: Option<PathBuf> = None;

    // Leer stderr en paralelo para evitar deadlocks si el buffer del pipe se llena
    let stderr_pipe = child.stderr.take();
    let stderr_handle = thread::spawn(move || {
        let mut s = String::new();
        if let Some(mut err) = stderr_pipe {
            use std::io::Read;
            let _ = err.read_to_string(&mut s);
        }
        s
    });

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if let Some(cap) = pct_re.captures(&line) {
                if let Ok(f) = cap[1].parse::<f32>() {
                    on_progress(Some(f.clamp(0.0, 100.0) as u8));
                }
            } else if line.contains("[ExtractAudio]") || line.contains("100%") {
                on_progress(None);
            }
            if let Some(idx) = line.find("Writing video metadata as JSON to: ") {
                let p = line[idx + "Writing video metadata as JSON to: ".len()..].trim();
                info_json_path = Some(PathBuf::from(p));
            }
        }
    }

    let status = child.wait().map_err(|e| e.to_string())?;
    let err_msg = stderr_handle.join().unwrap_or_default();
    if !status.success() {
        return Err(if err_msg.trim().is_empty() {
            "Error al descargar la canción.".to_string()
        } else {
            err_msg.trim().chars().take(280).collect()
        });
    }

    // Leer info.json generado por yt-dlp
    if info_json_path.is_none() {
        if !job.id.is_empty() {
            let guess = temp_dir.join(format!("{}.info.json", safe_id(&job.id)));
            if guess.exists() {
                info_json_path = Some(guess);
            }
        }
        if info_json_path.is_none() {
            if let Ok(rd) = fs::read_dir(&temp_dir) {
                info_json_path = rd
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.to_string_lossy().ends_with(".info.json"))
                    .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
            }
        }
    }

    let info: Value = info_json_path
        .as_ref()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null);

    if let Some(p) = &info_json_path {
        let _ = fs::remove_file(p);
    }

    let vid_id = info
        .get("id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(if job.id.is_empty() { "audio" } else { &job.id })
        .to_string();
    let title = info
        .get("title")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(if job.title.is_empty() { &job.query } else { &job.title })
        .to_string();
    let uploader = info
        .get("artist")
        .or_else(|| info.get("creator"))
        .or_else(|| info.get("uploader"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let artist = extract_artist_from_title(
        &title,
        if uploader.is_empty() {
            "YouTube Music"
        } else {
            uploader
        },
    );
    let tags: Vec<String> = info
        .get("tags")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let categories: Vec<String> = info
        .get("categories")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let duration = info
        .get("duration")
        .and_then(|v| v.as_f64())
        .map(|d| d as i64)
        .unwrap_or(0);
    let thumb_url = info
        .get("thumbnail")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    // Encontrar archivo de audio descargado
    let safe_vid = safe_id(&vid_id);
    let downloaded_file = fs::read_dir(&temp_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
            name.starts_with(&format!("{safe_vid}."))
                && !matches!(ext, "part" | "ytdl" | "jpg" | "webp" | "json")
        })
        .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
        .ok_or_else(|| "Error al guardar el archivo de audio descargado.".to_string())?;

    let genre = detect_genre(&title, &artist, &tags, &categories);
    let target_folder = if settings.organize_by_genre {
        base_dl.join(genre_folder(&genre))
    } else {
        base_dl.clone()
    };
    let _ = fs::create_dir_all(&target_folder);

    let ext = downloaded_file
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_else(|| ".opus".to_string());
    let base_name = if settings.clean_filenames {
        format!("{}{ext}", sanitize_filename(&title))
    } else {
        downloaded_file
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{safe_vid}{ext}"))
    };

    let mut final_path = target_folder.join(&base_name);
    if final_path.exists() {
        let stem = Path::new(&base_name)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| safe_vid.clone());
        final_path = target_folder.join(format!("{stem} [{safe_vid}]{ext}"));
    }
    db::move_file(&downloaded_file, &final_path)?;

    let mut thumb_local = String::new();
    if !thumb_url.is_empty() {
        let thumb_dest = paths().thumb_dir.join(format!("{safe_vid}.jpg"));
        if download_file(&thumb_url, &thumb_dest, 15, 10 * 1024 * 1024) {
            thumb_local = thumb_dest.to_string_lossy().to_string();
        }
    }

    db::upsert_downloaded_song(&db::DownloadedSongInput {
        title: &title,
        artist: &artist,
        genre: &genre,
        search_term: &job.query,
        file_path: &final_path.to_string_lossy(),
        thumbnail_path: &thumb_local,
        duration,
        source_id: &vid_id,
        favorite: job.favorite,
    })
}
