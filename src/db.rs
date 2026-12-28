//! Puquichu — gestión de SQLite (100% compatible con puquichu.db) y organización de archivos.

use crate::config::{paths, Settings};
use crate::genre::{
    detect_genre, extract_artist_from_title, genre_folder, norm_text, remove_empty_dirs,
    sanitize_filename,
};
use chrono::Local;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Song {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub genre: String,
    pub search_term: String,
    pub file_path: String,
    pub thumbnail_path: String,
    pub duration: i64,
    pub play_count: i64,
    pub last_played: String,
    pub favorite: bool,
    pub source_id: String,
    pub added_at: String,
    /// True cuando suena en línea sin estar guardada todavía en SQLite.
    #[serde(skip)]
    pub is_stream: bool,
}

impl Song {
    fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get("id")?,
            title: r.get::<_, Option<String>>("title")?.unwrap_or_default(),
            artist: r
                .get::<_, Option<String>>("artist")?
                .unwrap_or_else(|| "Artista Desconocido".to_string()),
            genre: r
                .get::<_, Option<String>>("genre")?
                .unwrap_or_else(|| "Otros".to_string()),
            search_term: r.get::<_, Option<String>>("search_term")?.unwrap_or_default(),
            file_path: r.get::<_, Option<String>>("file_path")?.unwrap_or_default(),
            thumbnail_path: r
                .get::<_, Option<String>>("thumbnail_path")?
                .unwrap_or_default(),
            duration: r.get::<_, Option<i64>>("duration")?.unwrap_or(0),
            play_count: r.get::<_, Option<i64>>("play_count")?.unwrap_or(0),
            last_played: r.get::<_, Option<String>>("last_played")?.unwrap_or_default(),
            favorite: r.get::<_, Option<i64>>("favorite")?.unwrap_or(0) != 0,
            source_id: r.get::<_, Option<String>>("source_id")?.unwrap_or_default(),
            added_at: r.get::<_, Option<String>>("added_at")?.unwrap_or_default(),
            is_stream: false,
        })
    }

    pub fn new_stream(
        source_id: String,
        title: String,
        artist: String,
        genre: String,
        thumbnail_path: String,
        duration: i64,
    ) -> Self {
        Self {
            id: 0,
            title,
            artist,
            genre,
            search_term: String::new(),
            file_path: String::new(),
            thumbnail_path,
            duration,
            play_count: 0,
            last_played: String::new(),
            favorite: false,
            source_id,
            added_at: String::new(),
            is_stream: true,
        }
    }
}

pub fn now_sql() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

static SHARED_DB: OnceLock<Mutex<Connection>> = OnceLock::new();

pub fn open_db_at(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let conn = Connection::open(path).map_err(|e| format!("Error abriendo SQLite: {e}"))?;
    let _ = conn.busy_timeout(Duration::from_secs(15));
    let _ = conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         PRAGMA synchronous=NORMAL;
         PRAGMA temp_store=MEMORY;
         PRAGMA cache_size=-1500;",
    );
    Ok(conn)
}

fn with_db<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce(&mut Connection) -> Result<T, String>,
{
    if let Some(m) = SHARED_DB.get() {
        let mut guard = m
            .lock()
            .map_err(|_| "Bloqueo de base de datos envenenado".to_string())?;
        return f(&mut guard);
    }
    let conn = open_db_at(&paths().db_path)?;
    let m = SHARED_DB.get_or_init(|| Mutex::new(conn));
    let mut guard = m
        .lock()
        .map_err(|_| "Bloqueo de base de datos envenenado".to_string())?;
    f(&mut guard)
}

pub fn init_and_migrate_db() -> Result<(), String> {
    with_db(init_and_migrate_conn)
}

#[cfg(test)]
pub fn init_and_migrate_db_at(path: &Path) -> Result<(), String> {
    let mut conn = open_db_at(path)?;
    init_and_migrate_conn(&mut conn)
}

fn init_and_migrate_conn(conn: &mut Connection) -> Result<(), String> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS songs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            artist TEXT DEFAULT 'Artista Desconocido',
            genre TEXT DEFAULT 'Otros',
            search_term TEXT,
            file_path TEXT NOT NULL,
            thumbnail_path TEXT DEFAULT '',
            duration INTEGER DEFAULT 0,
            play_count INTEGER DEFAULT 1,
            last_played DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )
    .map_err(|e| e.to_string())?;

    let existing_cols: HashSet<String> = {
        let mut stmt = conn
            .prepare("PRAGMA table_info(songs)")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(1))
            .map_err(|e| e.to_string())?;
        rows.flatten().collect()
    };

    let migrations = [
        ("artist", "TEXT DEFAULT 'Artista Desconocido'"),
        ("genre", "TEXT DEFAULT 'Otros'"),
        ("thumbnail_path", "TEXT DEFAULT ''"),
        ("duration", "INTEGER DEFAULT 0"),
        ("favorite", "INTEGER DEFAULT 0"),
        ("source_id", "TEXT DEFAULT ''"),
        ("added_at", "DATETIME"),
    ];
    for (col_name, col_def) in migrations {
        if !existing_cols.contains(col_name) {
            let sql = format!("ALTER TABLE songs ADD COLUMN {col_name} {col_def}");
            conn.execute(&sql, []).map_err(|e| e.to_string())?;
        }
    }

    let _ = conn.execute(
        "UPDATE songs SET source_id = REPLACE(REPLACE(thumbnail_path, RTRIM(thumbnail_path, REPLACE(thumbnail_path, '/', '')), ''), '.jpg', '')
         WHERE (source_id IS NULL OR source_id = '') AND thumbnail_path LIKE '%.jpg'",
        [],
    );
    let _ = conn.execute("UPDATE songs SET added_at = last_played WHERE added_at IS NULL", []);

    for idx in [
        "CREATE INDEX IF NOT EXISTS idx_songs_source_id ON songs(source_id)",
        "CREATE INDEX IF NOT EXISTS idx_songs_file_path ON songs(file_path)",
        "CREATE INDEX IF NOT EXISTS idx_songs_last_played ON songs(last_played DESC)",
        "CREATE INDEX IF NOT EXISTS idx_songs_play_count ON songs(play_count DESC, last_played DESC)",
        "CREATE INDEX IF NOT EXISTS idx_songs_genre ON songs(genre)",
        "CREATE INDEX IF NOT EXISTS idx_songs_favorite ON songs(favorite)",
    ] {
        conn.execute(idx, []).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn get_all_songs() -> Result<Vec<Song>, String> {
    with_db(|conn| {
        let mut stmt = conn
            .prepare("SELECT * FROM songs ORDER BY play_count DESC, last_played DESC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], Song::from_row)
            .map_err(|e| e.to_string())?;
        Ok(rows.flatten().collect())
    })
}

pub fn get_song_by_id(id: i64) -> Result<Option<Song>, String> {
    with_db(|conn| {
        conn.query_row(
            "SELECT * FROM songs WHERE id = ?",
            params![id],
            Song::from_row,
        )
        .optional()
        .map_err(|e| e.to_string())
    })
}

pub fn get_song_by_source_id(source_id: &str) -> Result<Option<Song>, String> {
    if source_id.is_empty() {
        return Ok(None);
    }
    with_db(|conn| {
        conn.query_row(
            "SELECT * FROM songs WHERE source_id = ? ORDER BY id LIMIT 1",
            params![source_id],
            Song::from_row,
        )
        .optional()
        .map_err(|e| e.to_string())
    })
}

pub fn get_artist_songs(artist: &str, exclude_id: i64) -> Result<Vec<Song>, String> {
    with_db(|conn| {
        let mut stmt = conn
            .prepare("SELECT * FROM songs WHERE LOWER(artist) = LOWER(?) AND id != ? ORDER BY play_count DESC LIMIT 20")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![artist, exclude_id], Song::from_row)
            .map_err(|e| e.to_string())?;
        Ok(rows.flatten().collect())
    })
}

pub fn search_songs_in_slice(songs: &[Song], query: &str, limit: usize) -> Vec<Song> {
    let needle = norm_text(query.trim());
    if needle.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for s in songs {
        let hay = norm_text(&format!("{} {} {}", s.title, s.artist, s.search_term));
        if hay.contains(&needle) && Path::new(&s.file_path).exists() {
            hits.push(s.clone());
            if hits.len() >= limit {
                break;
            }
        }
    }
    hits
}

pub fn record_play(song_id: i64) -> Result<Option<Song>, String> {
    with_db(|conn| {
        let now = now_sql();
        conn.execute(
            "UPDATE songs SET play_count = play_count + 1, last_played = ? WHERE id = ?",
            params![now, song_id],
        )
        .map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT * FROM songs WHERE id = ?",
            params![song_id],
            Song::from_row,
        )
        .optional()
        .map_err(|e| e.to_string())
    })
}

pub fn toggle_favorite(song_id: i64) -> Result<bool, String> {
    with_db(|conn| {
        let current: i64 = conn
            .query_row(
                "SELECT COALESCE(favorite, 0) FROM songs WHERE id = ?",
                params![song_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        let next = current == 0;
        conn.execute(
            "UPDATE songs SET favorite = ? WHERE id = ?",
            params![if next { 1 } else { 0 }, song_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(next)
    })
}

pub fn update_duration(song_id: i64, duration_sec: i64) -> Result<(), String> {
    if duration_sec <= 0 {
        return Ok(());
    }
    with_db(|conn| {
        conn.execute(
            "UPDATE songs SET duration = ? WHERE id = ? AND (duration IS NULL OR duration <= 0)",
            params![duration_sec, song_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    })
}

pub struct DownloadedSongInput<'a> {
    pub title: &'a str,
    pub artist: &'a str,
    pub genre: &'a str,
    pub search_term: &'a str,
    pub file_path: &'a str,
    pub thumbnail_path: &'a str,
    pub duration: i64,
    pub source_id: &'a str,
    pub favorite: bool,
}

pub fn upsert_downloaded_song(input: &DownloadedSongInput<'_>) -> Result<(Song, bool), String> {
    with_db(|conn| {
        let now = now_sql();
        let existing: Option<i64> = conn
            .query_row(
                "SELECT id FROM songs WHERE file_path = ?",
                params![input.file_path],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        if let Some(id) = existing {
            conn.execute(
                "UPDATE songs
                 SET play_count = play_count + 1, last_played = ?, genre = ?, artist = ?, source_id = ?,
                     favorite = CASE WHEN ? = 1 THEN 1 ELSE favorite END
                 WHERE id = ?",
                params![
                    now,
                    input.genre,
                    input.artist,
                    input.source_id,
                    if input.favorite { 1 } else { 0 },
                    id
                ],
            )
            .map_err(|e| e.to_string())?;
            let song = conn
                .query_row("SELECT * FROM songs WHERE id = ?", params![id], Song::from_row)
                .map_err(|e| e.to_string())?;
            Ok((song, false))
        } else {
            conn.execute(
                "INSERT INTO songs
                 (title, artist, genre, search_term, file_path, thumbnail_path, duration,
                  play_count, last_played, favorite, source_id, added_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, 1, ?, ?, ?, ?)",
                params![
                    input.title,
                    input.artist,
                    input.genre,
                    input.search_term,
                    input.file_path,
                    input.thumbnail_path,
                    input.duration,
                    now,
                    if input.favorite { 1 } else { 0 },
                    input.source_id,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;
            let id = conn.last_insert_rowid();
            let song = conn
                .query_row("SELECT * FROM songs WHERE id = ?", params![id], Song::from_row)
                .map_err(|e| e.to_string())?;
            Ok((song, true))
        }
    })
}

pub fn update_song_info(
    song_id: i64,
    title: &str,
    artist: &str,
    new_genre: &str,
    settings: &Settings,
) -> Result<Song, String> {
    let song = get_song_by_id(song_id)?.ok_or_else(|| "Canción no encontrada".to_string())?;
    let mut new_path = PathBuf::from(&song.file_path);

    if settings.organize_by_genre && new_path.exists() && new_genre != song.genre {
        let target_dir = Path::new(&settings.download_dir).join(genre_folder(new_genre));
        let _ = fs::create_dir_all(&target_dir);
        if let Some(fname) = new_path.file_name() {
            let candidate = target_dir.join(fname);
            if candidate != new_path && !candidate.exists() && move_file(&new_path, &candidate).is_ok() {
                new_path = candidate;
                remove_empty_dirs(Path::new(&settings.download_dir));
            }
        }
    }

    with_db(|conn| {
        conn.execute(
            "UPDATE songs SET title = ?, artist = ?, genre = ?, file_path = ? WHERE id = ?",
            params![
                title,
                artist,
                new_genre,
                new_path.to_string_lossy().to_string(),
                song_id
            ],
        )
        .map_err(|e| e.to_string())?;
        conn.query_row("SELECT * FROM songs WHERE id = ?", params![song_id], Song::from_row)
            .map_err(|e| e.to_string())
    })
}

pub fn delete_song(song_id: i64, delete_file: bool, download_dir: &str) -> Result<(), String> {
    let song = get_song_by_id(song_id)?;
    with_db(|conn| {
        conn.execute("DELETE FROM songs WHERE id = ?", params![song_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })?;
    if delete_file {
        if let Some(s) = song {
            let p = Path::new(&s.file_path);
            if p.exists() {
                let _ = fs::remove_file(p);
                remove_empty_dirs(Path::new(download_dir));
            }
        }
    }
    Ok(())
}

pub fn find_missing_files() -> Result<Vec<(i64, String, String)>, String> {
    let all = get_all_songs()?;
    Ok(all
        .into_iter()
        .filter(|s| !Path::new(&s.file_path).exists())
        .map(|s| (s.id, s.title, s.file_path))
        .collect())
}

pub fn delete_songs_by_ids(ids: &[i64]) -> Result<(), String> {
    with_db(|conn| {
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        for id in ids {
            tx.execute("DELETE FROM songs WHERE id = ?", params![id])
                .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    })
}

pub fn organize_and_classify_all_songs(settings: &Settings) -> Result<usize, String> {
    let base_dl = Path::new(&settings.download_dir);
    let _ = fs::create_dir_all(base_dl);
    let mut moved_count = 0usize;

    let songs = get_all_songs()?;
    let mut updates: Vec<(i64, String, String, String)> = Vec::new();

    for row in songs {
        let mut artist = if row.artist.is_empty() {
            "Artista Desconocido".to_string()
        } else {
            row.artist.clone()
        };
        if artist == "Artista Desconocido" || artist == "YouTube Music" {
            artist = extract_artist_from_title(&row.title, &artist);
        }

        let genre = if row.genre.is_empty() || row.genre == "Otros" {
            detect_genre(&row.title, &artist, &[], &[])
        } else {
            row.genre.clone()
        };

        let current_path = PathBuf::from(&row.file_path);
        let mut new_path = current_path.clone();

        if current_path.exists() {
            let ext = current_path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| format!(".{e}"))
                .unwrap_or_else(|| ".m4a".to_string());
            let target_dir = if settings.organize_by_genre {
                base_dl.join(genre_folder(&genre))
            } else {
                base_dl.to_path_buf()
            };
            let _ = fs::create_dir_all(&target_dir);

            let desired_name = if settings.clean_filenames {
                format!("{}{ext}", sanitize_filename(&row.title))
            } else {
                current_path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| format!("{}{ext}", sanitize_filename(&row.title)))
            };

            let candidate = target_dir.join(desired_name);
            let same_file = fs::canonicalize(&candidate).ok() == fs::canonicalize(&current_path).ok();
            if !same_file && !candidate.exists() && move_file(&current_path, &candidate).is_ok() {
                new_path = candidate;
                moved_count += 1;
            }
        }

        let new_path_s = new_path.to_string_lossy().to_string();
        if artist != row.artist || genre != row.genre || new_path_s != row.file_path {
            updates.push((row.id, artist, genre, new_path_s));
        }
    }

    if !updates.is_empty() {
        with_db(|conn| {
            let tx = conn.transaction().map_err(|e| e.to_string())?;
            for (id, artist, genre, path) in updates {
                tx.execute(
                    "UPDATE songs SET artist = ?, genre = ?, file_path = ? WHERE id = ?",
                    params![artist, genre, path, id],
                )
                .map_err(|e| e.to_string())?;
            }
            tx.commit().map_err(|e| e.to_string())
        })?;
    }

    if moved_count > 0 {
        remove_empty_dirs(base_dl);
    }
    Ok(moved_count)
}

pub fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    // Cross-device fallback (p. ej. disco externo / partición distinta).
    // Si el archivo origen no se puede borrar (p. ej. bloqueado en Windows), limpiar la copia para evitar duplicados.
    fs::copy(from, to).map_err(|e| e.to_string())?;
    if let Err(e) = fs::remove_file(from) {
        let _ = fs::remove_file(to);
        return Err(format!("Archivo en uso, no se pudo mover: {e}"));
    }
    Ok(())
}

pub fn import_folder(folder: &Path, settings: &Settings) -> Result<usize, String> {
    const EXTS: &[&str] = &["mp3", "m4a", "flac", "wav", "ogg", "opus", "webm"];
    let mut files = Vec::new();
    walk_audio_files(folder, EXTS, &mut files);

    let now = now_sql();
    let imported = with_db(|conn| {
        let mut count = 0usize;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        for p in files {
            let p_str = p.to_string_lossy().to_string();
            let exists: Option<i64> = tx
                .query_row(
                    "SELECT id FROM songs WHERE file_path = ?",
                    params![p_str],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if exists.is_some() {
                continue;
            }
            let title = p
                .file_stem()
                .map(|s| s.to_string_lossy().replace('_', " "))
                .unwrap_or_else(|| "Canción".to_string());
            let artist = extract_artist_from_title(&title, "Artista desconocido");
            let genre = detect_genre(&title, &artist, &[], &[]);
            tx.execute(
                "INSERT INTO songs (title, artist, genre, search_term, file_path, play_count, last_played, added_at)
                 VALUES (?, ?, ?, ?, ?, 0, ?, ?)",
                params![title, artist, genre, title, p_str, now, now],
            )
            .map_err(|e| e.to_string())?;
            count += 1;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(count)
    })?;
    let _ = organize_and_classify_all_songs(settings);
    Ok(imported)
}

fn walk_audio_files(dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            walk_audio_files(&p, exts, out);
        } else if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
            if exts.contains(&ext.to_lowercase().as_str()) {
                out.push(p);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_existing_repo_db_without_mutation() {
        let db = Path::new("puquichu.db");
        if db.exists() {
            let conn = open_db_at(db).expect("open existing puquichu.db");
            let mut stmt = conn.prepare("SELECT * FROM songs LIMIT 5").unwrap();
            let songs: Vec<Song> = stmt.query_map([], Song::from_row).unwrap().flatten().collect();
            assert!(!songs.is_empty(), "existing puquichu.db should have songs");
        }
    }

    #[test]
    fn test_init_and_migrate_fresh_db() {
        let tmp = std::env::temp_dir().join(format!(
            "puquichu_test_db_{}.db",
            std::process::id()
        ));
        let _ = fs::remove_file(&tmp);
        init_and_migrate_db_at(&tmp).expect("migrate fresh db");
        let conn = open_db_at(&tmp).expect("reopen fresh db");
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM songs", [], |r| r.get(0))
            .expect("count songs");
        assert_eq!(count, 0);
        drop(conn);
        let _ = fs::remove_file(&tmp);
        let _ = fs::remove_file(tmp.with_extension("db-wal"));
        let _ = fs::remove_file(tmp.with_extension("db-shm"));
    }
}
