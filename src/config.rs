//! Puquichu — configuración, rutas (modo portable vs instalado) y herramientas externas.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};

pub const APP_NAME: &str = "Puquichu";
pub const APP_ID: &str = "puquichu";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub default_music_dir: PathBuf,
    pub config_path: PathBuf,
    pub db_path: PathBuf,
    pub thumb_dir: PathBuf,
    pub search_cache_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub ytdlp_override: PathBuf,
}

static PATHS: OnceLock<AppPaths> = OnceLock::new();

pub fn paths() -> &'static AppPaths {
    PATHS.get_or_init(init_paths)
}

fn find_portable_root() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd);
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.to_path_buf());
            // Si corre desde target/debug o target/release dentro del repo
            if let Some(p2) = parent.parent().and_then(|p| p.parent()) {
                candidates.push(p2.to_path_buf());
            }
        }
    }
    candidates.into_iter().find(|dir| {
        dir.join("puquichu.db").exists()
            || dir.join("spotify_local.db").exists()
            || dir.join("settings.json").exists()
    })
}

fn find_assets_dir(portable_root: Option<&Path>) -> PathBuf {
    let mut candidates = Vec::new();
    if let Some(root) = portable_root {
        candidates.push(root.join("assets"));
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("assets"));
            candidates.push(parent.join("../share/puquichu/assets"));
            if let Some(p2) = parent.parent().and_then(|p| p.parent()) {
                candidates.push(p2.join("assets"));
            }
        }
    }
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd.join("assets"));
    }
    for c in candidates {
        if c.is_dir() {
            return c;
        }
    }
    PathBuf::from("assets")
}

fn user_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(base) = dirs::config_dir() {
            return base.join(APP_NAME);
        }
        return dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("AppData")
            .join("Roaming")
            .join(APP_NAME);
    }
    #[cfg(target_os = "macos")]
    {
        return dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(APP_NAME);
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Ok(xdg) = env::var("XDG_DATA_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join(APP_ID);
            }
        }
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".local")
            .join("share")
            .join(APP_ID)
    }
}

fn user_cache_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(base) = dirs::cache_dir() {
            return base.join(APP_NAME).join("cache");
        }
        return dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("AppData")
            .join("Local")
            .join(APP_NAME)
            .join("cache");
    }
    #[cfg(target_os = "macos")]
    {
        return dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(APP_NAME);
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Ok(xdg) = env::var("XDG_CACHE_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join(APP_ID);
            }
        }
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".cache")
            .join(APP_ID)
    }
}

fn user_music_dir() -> PathBuf {
    if let Some(audio) = dirs::audio_dir() {
        if dirs::home_dir().as_ref() != Some(&audio) {
            return audio.join(APP_NAME);
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = Command::new("xdg-user-dir")
            .arg("MUSIC")
            .stdin(Stdio::null())
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let p = PathBuf::from(&s);
                if !s.is_empty() && dirs::home_dir().as_ref() != Some(&p) {
                    return p.join(APP_NAME);
                }
            }
        }
    }
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    for name in ["Música", "Music"] {
        let candidate = home.join(name);
        if candidate.is_dir() {
            return candidate.join(APP_NAME);
        }
    }
    home.join("Music").join(APP_NAME)
}

fn init_paths() -> AppPaths {
    let portable_root = find_portable_root();
    let data_dir = portable_root.clone().unwrap_or_else(user_data_dir);
    let _ = fs::create_dir_all(&data_dir);

    let default_music_dir = if let Some(ref root) = portable_root {
        root.join("musicplay")
    } else {
        user_music_dir()
    };

    let config_path = data_dir.join("settings.json");
    let db_path = data_dir.join("puquichu.db");
    let legacy_db = data_dir.join("spotify_local.db");
    if legacy_db.exists() && !db_path.exists() {
        let _ = fs::rename(&legacy_db, &db_path);
    }

    let thumb_dir = if let Some(ref root) = portable_root {
        root.join("musicplay").join(".thumbnails")
    } else {
        data_dir.join("thumbnails")
    };
    let _ = fs::create_dir_all(&thumb_dir);

    let cache_dir = user_cache_dir();
    let _ = fs::create_dir_all(&cache_dir);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&cache_dir, fs::Permissions::from_mode(0o700));
    }
    let search_cache_dir = cache_dir.join("busquedas");
    let _ = fs::create_dir_all(&search_cache_dir);

    let assets_dir = find_assets_dir(portable_root.as_deref());
    let ytdlp_name = if cfg!(target_os = "windows") {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    };
    let ytdlp_override = data_dir.join(ytdlp_name);

    AppPaths {
        data_dir,
        default_music_dir,
        config_path,
        db_path,
        thumb_dir,
        search_cache_dir,
        assets_dir,
        ytdlp_override,
    }
}

fn default_download_dir() -> String {
    paths().default_music_dir.to_string_lossy().to_string()
}
fn default_true() -> bool {
    true
}
fn default_audio_format() -> String {
    "best".to_string()
}
fn default_listen_mode() -> String {
    "save".to_string()
}
fn default_volume() -> u8 {
    85
}
fn default_season_theme() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_download_dir")]
    pub download_dir: String,
    #[serde(default = "default_true")]
    pub organize_by_genre: bool,
    #[serde(default = "default_true")]
    pub clean_filenames: bool,
    #[serde(default = "default_audio_format")]
    pub audio_format: String, // "best" | "m4a" | "mp3_320"
    #[serde(default = "default_listen_mode")]
    pub listen_mode: String, // "save" | "stream"
    #[serde(default)]
    pub audio_device: String,
    #[serde(default = "default_true")]
    pub auto_next: bool,
    #[serde(default = "default_volume")]
    pub default_volume: u8,
    #[serde(default = "default_season_theme")]
    pub season_theme: String, // "auto" | "puquy" | "ichu"
    #[serde(default = "default_true")]
    pub notifications: bool,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default)]
    pub loop_enabled: bool,
    #[serde(default)]
    pub last_song_id: Option<i64>,
    #[serde(default)]
    pub last_position_ms: u64,
    /// Conserva campos adicionales de settings.json (ej. "loop" o "equalizer") sin perderlos.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            download_dir: default_download_dir(),
            organize_by_genre: true,
            clean_filenames: true,
            audio_format: default_audio_format(),
            listen_mode: default_listen_mode(),
            audio_device: String::new(),
            auto_next: true,
            default_volume: default_volume(),
            season_theme: default_season_theme(),
            notifications: true,
            shuffle: false,
            loop_enabled: false,
            last_song_id: None,
            last_position_ms: 0,
            extra: Map::new(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let p = &paths().config_path;
        if p.exists() {
            if let Ok(text) = fs::read_to_string(p) {
                if let Ok(mut val) = serde_json::from_str::<Value>(&text) {
                    // Compatibilidad con la clave "loop" de la versión Python
                    if let Some(obj) = val.as_object_mut() {
                        if let Some(loop_val) = obj.remove("loop") {
                            obj.entry("loop_enabled").or_insert(loop_val);
                        }
                    }
                    if let Ok(mut cfg) = serde_json::from_value::<Settings>(val) {
                        if cfg.download_dir.trim().is_empty() {
                            cfg.download_dir = default_download_dir();
                        }
                        cfg.default_volume = cfg.default_volume.min(100);
                        let _ = fs::create_dir_all(&cfg.download_dir);
                        return cfg;
                    }
                }
            }
        }
        let def = Self::default();
        let _ = fs::create_dir_all(&def.download_dir);
        let _ = def.save();
        def
    }

    pub fn save(&self) -> Result<(), String> {
        let mut val = serde_json::to_value(self).map_err(|e| e.to_string())?;
        if let Some(obj) = val.as_object_mut() {
            // Mantener compatibilidad bidireccional con Python usando la clave "loop"
            if let Some(loop_val) = obj.remove("loop_enabled") {
                obj.insert("loop".to_string(), loop_val);
            }
        }
        let json = serde_json::to_string_pretty(&val).map_err(|e| e.to_string())?;
        let p = &paths().config_path;
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        // Escritura atómica (.tmp -> rename) para evitar corrupción si el equipo se apaga
        let tmp = p.with_extension("json.tmp");
        fs::write(&tmp, &json).map_err(|e| e.to_string())?;
        if fs::rename(&tmp, p).is_err() {
            // Respaldo en Windows si el destino no pudo reemplazarse directamente
            let _ = fs::remove_file(&tmp);
            fs::write(p, json).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

pub fn format_display_path(path_str: &str) -> String {
    if path_str.is_empty() {
        return String::new();
    }
    #[cfg(target_os = "windows")]
    {
        path_str.to_string()
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(home) = dirs::home_dir() {
            let home_s = home.to_string_lossy();
            if path_str.starts_with(home_s.as_ref()) {
                return format!("~{}", &path_str[home_s.len()..]);
            }
        }
        path_str.to_string()
    }
}

pub fn which_in_path(bin: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let full = dir.join(bin);
        if full.is_file() {
            return Some(full);
        }
    }
    None
}

pub fn ffmpeg_executable() -> Option<PathBuf> {
    let exe_name = if cfg!(target_os = "windows") {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    let mut candidates = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("ffmpeg").join(exe_name));
            candidates.push(parent.join(exe_name));
        }
    }
    candidates.push(paths().data_dir.join("ffmpeg").join(exe_name));
    for c in candidates {
        if c.is_file() {
            return Some(c);
        }
    }
    which_in_path(exe_name)
}

pub fn ytdlp_executable() -> Option<PathBuf> {
    let exe_name = if cfg!(target_os = "windows") {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    };
    let mut candidates = Vec::new();
    let override_path = &paths().ytdlp_override;
    if override_path.is_file() {
        candidates.push(override_path.clone());
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join(exe_name));
            candidates.push(parent.join("bin").join(exe_name));
        }
    }
    if let Some(sys_bin) = which_in_path(exe_name) {
        candidates.push(sys_bin);
    }
    candidates.push(paths().data_dir.join("build-venv").join("bin").join(exe_name));
    candidates.push(paths().data_dir.join("venv").join("bin").join(exe_name));

    for c in candidates {
        if !c.is_file() {
            continue;
        }
        // Verificar que realmente se puede ejecutar (evita shebangs rotos de venvs antiguos)
        let mut cmd = Command::new(&c);
        cmd.arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let ok = cmd.status().map(|s| s.success()).unwrap_or(false);
        if ok {
            return Some(c);
        }
    }
    None
}

/// Borra restos de descargas interrumpidas mayores a `max_age_hours`.
pub fn clean_interrupted_downloads(download_dir: &str, max_age_hours: u64) {
    let tmp = Path::new(download_dir).join(".tmp");
    if !tmp.is_dir() {
        return;
    }
    let Ok(cutoff) = SystemTime::now().checked_sub(Duration::from_secs(max_age_hours * 3600))
        .ok_or(())
    else {
        return;
    };
    if let Ok(entries) = fs::read_dir(&tmp) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if let Ok(meta) = p.metadata() {
                    if let Ok(mtime) = meta.modified() {
                        if mtime < cutoff {
                            let _ = fs::remove_file(&p);
                        }
                    }
                }
            }
        }
    }
}
