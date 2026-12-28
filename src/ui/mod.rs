//! Interfaz principal de Puquichu en iced (Arquitectura Elm).

pub mod artwork;
pub mod icons;
pub mod pages;
pub mod theme;

use crate::audio::{AudioDevice, AudioEngine};
use crate::config::{clean_interrupted_downloads, paths, Settings, APP_NAME};
use crate::db::{self, Song};
use crate::genre::{detect_genre, display_title, norm_text, plural};
use crate::platform::{self, MediaCommand, MediaState, PlatformMedia};
use crate::services::deezer::{self, ChartTrack};
use crate::services::ytdlp::{self, DownloadJob, OnlineItem, YtResult};
use crate::ui::icons::{icon_svg, Icon};
use crate::ui::theme::{app_theme, Palette, Season};
use iced::event;
use iced::keyboard::{self, key::Named, Key, Modifiers};
use iced::widget::{
    button, column, container, mouse_area, row, stack, text, text_input, Space,
};
use iced::{Alignment, Element, Event, Length, Subscription, Task, Theme};
use rand::seq::SliceRandom;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const FAV_FILTER: &str = "__fav__";

pub const EXPLORE_GENRES: &[(&str, &str)] = &[
    ("Huayno", "huaynos más escuchados"),
    ("Folklore andino", "música andina folklore éxitos"),
    ("Cumbia peruana", "cumbia peruana éxitos más escuchados"),
    ("Chicha", "chicha peruana clásicos"),
    ("Salsa", "salsa éxitos más escuchados"),
    ("Reggaetón", "reggaeton más escuchado"),
    ("Rock en español", "rock en español clásicos"),
    ("Baladas", "baladas románticas en español éxitos"),
    ("Trap latino", "trap latino más escuchado"),
    ("Electrónica", "música electrónica éxitos"),
];

pub const SHORTCUTS_HELP: &[(&str, &str)] = &[
    ("Espacio", "Reproducir / pausar"),
    ("Ctrl + F", "Buscar una canción"),
    ("Ctrl + → / ←", "Siguiente / anterior"),
    ("Shift + → / ←", "Adelantar / retroceder 10 s"),
    ("Ctrl + ↑ / ↓", "Subir / bajar volumen"),
    ("Ctrl + M", "Silenciar"),
    ("Ctrl + D", "Me gusta (canción actual)"),
    ("Ctrl + S / R", "Aleatorio / repetir"),
    ("Ctrl + 1 … 5", "Inicio, Explorar, Biblioteca, Favoritas, Ajustes"),
    ("Esc", "Cerrar resultados / menús"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Explore,
    Library,
    Settings,
    SongDetail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    MostPlayed,
    RecentlyPlayed,
    RecentlyAdded,
    ByGenre,
    TitleAZ,
}

impl SortMode {
    pub const ALL: &'static [SortMode] = &[
        SortMode::MostPlayed,
        SortMode::RecentlyPlayed,
        SortMode::RecentlyAdded,
        SortMode::ByGenre,
        SortMode::TitleAZ,
    ];
}

impl std::fmt::Display for SortMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            SortMode::MostPlayed => "Más escuchadas",
            SortMode::RecentlyPlayed => "Escuchadas recientemente",
            SortMode::RecentlyAdded => "Agregadas recientemente",
            SortMode::ByGenre => "Por género",
            SortMode::TitleAZ => "Título (A-Z)",
        };
        f.write_str(s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormatOpt {
    Best,
    M4a,
    Mp3320,
}

impl AudioFormatOpt {
    pub const ALL: &'static [AudioFormatOpt] = &[
        AudioFormatOpt::Best,
        AudioFormatOpt::M4a,
        AudioFormatOpt::Mp3320,
    ];

    pub fn from_code(code: &str) -> Self {
        match code {
            "m4a" => Self::M4a,
            "mp3_320" => Self::Mp3320,
            _ => Self::Best,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Best => "best",
            Self::M4a => "m4a",
            Self::Mp3320 => "mp3_320",
        }
    }
}

impl std::fmt::Display for AudioFormatOpt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Best => "Máxima calidad — Opus original (recomendado)",
            Self::M4a => "Compatible — M4A / AAC 128 kbps",
            Self::Mp3320 => "MP3 320 kbps — para USB o radio del carro",
        };
        f.write_str(s)
    }
}

#[derive(Debug, Clone)]
pub enum PlayEntry {
    Local(i64),
    Online(OnlineItem),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivePopup {
    None,
    Queue,
    AudioOutput,
    SleepTimer,
    SongMenu(i64),
}

#[derive(Debug, Clone)]
pub enum ActiveDialog {
    None,
    Message {
        title: String,
        body: String,
        is_error: bool,
    },
    EditSong {
        song_id: i64,
        title: String,
        artist: String,
        genre: String,
    },
    ConfirmDelete {
        song_id: i64,
        title: String,
    },
    ConfirmMissing {
        missing: Vec<(i64, String, String)>,
    },
}

#[derive(Debug, Clone)]
pub enum Message {
    // Ventana y ciclo
    Noop,
    Tick,
    PlatformMediaCmd(MediaCommand),
    WindowDrag,
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,
    WindowMaximizedChecked(bool),
    KeyPressed(Key, Modifiers, bool),
    WarmupDone(Option<String>),

    // Navegación
    GoPage(Page),
    OpenExplore,
    OpenLibraryGenre(String),
    OpenSongPage(Option<i64>),
    SongPageBack,

    // Búsqueda
    SearchInputChanged(String),
    SubmitSearch,
    CloseResults,
    SearchFinished(String, Result<Vec<YtResult>, String>),

    // Reproducción (por índice -> 0 clones en view())
    PlayLocalSong(i64),
    PlayLibraryIndex(usize),
    PlayTopIndex(usize),
    PlayRecentIndex(usize),
    PlayArtistLocalIndex(usize),
    PlayChartIndex(String, usize),
    PlayFromList(Vec<PlayEntry>, usize),
    PlayYtResult(YtResult),
    OnlineResolved(u64, Result<(OnlineItem, String), String>),
    TogglePlayPause,
    NextSong,
    PrevSong,
    SeekRelativeMs(i64),
    SeekChanged(f32),
    SeekReleased,
    VolumeChanged(f32),
    VolumeReleased,
    ToggleMute,
    ToggleShuffle,
    ToggleLoop,
    SaveCurrentStream(bool),

    // Descargas
    DownloadFinished(DownloadJob, Result<(Song, bool), String>),

    // Biblioteca y acciones de canción
    LibFilterChanged(String),
    LibSortChanged(SortMode),
    PlayCurrentList(bool),
    ToggleFavorite(i64),
    ToggleCurrentFavorite,
    ChangeCurrentGenre(String),
    AddToQueue(i64, bool),
    PlayFromQueue(usize),
    ClearQueue,
    OpenSongMenu(i64),
    OpenEditDialog(i64),
    EditTitleChanged(String),
    EditArtistChanged(String),
    EditGenreChanged(String),
    SaveEditDialog,
    AskDeleteSong(i64),
    ConfirmDeleteSong(i64, bool),
    OpenSongFolder(Option<i64>),
    OpenArtistInLibrary(String),

    // Explorar y Top artista
    LoadChart(String, bool),
    ChartLoaded(String, Result<Vec<ChartTrack>, String>),
    LoadExploreGenre(String),
    ExploreGenreLoaded(String, Result<Vec<YtResult>, String>),
    ArtistTopLoaded(String, Result<Vec<ChartTrack>, String>),
    ArtistYtLoaded(String, Result<Vec<YtResult>, String>),

    // Popups y diálogos
    TogglePopup(ActivePopup),
    AudioDevicesLoaded(Vec<AudioDevice>),
    ClosePopup,
    CloseDialog,
    SelectAudioDevice(String, String),
    SetSleepMinutes(Option<u64>),
    SetSleepEndOfTrack,

    // Ajustes
    SetSeasonTheme(String),
    SetListenMode(String),
    SetAudioFormat(AudioFormatOpt),
    ToggleOrganizeByGenre,
    ToggleCleanFilenames,
    ToggleAutoNext,
    ToggleNotifications,
    ChooseDownloadDir,
    DownloadDirChosen(Option<String>),
    OpenDownloadDir,
    TriggerReorganize,
    ReorganizeFinished(Result<usize, String>),
    ImportMusicFolder,
    ImportFolderChosen(Option<String>),
    ImportFinished(Result<usize, String>),
    UpdateYtDlp,
    YtDlpUpdated(Result<String, String>),
    CheckMissingFiles,
    MissingFilesChecked(Result<Vec<(i64, String, String)>, String>),
    RemoveMissingFiles(Vec<i64>),
}

pub struct PuquichuApp {
    pub settings: Settings,
    pub season: Season,
    pub player: AudioEngine,
    pub platform_media: PlatformMedia,
    pub page: Page,
    pub prev_page: Page,
    pub is_maximized: bool,

    // Datos y vistas cacheadas (evitan reordenar/clonar/stat() en cada frame)
    pub all_songs: Vec<Song>,
    pub cached_library: Vec<Song>,
    pub cached_top_songs: Vec<Song>,
    pub cached_recent_songs: Vec<Song>,
    pub cached_genre_counts: HashMap<String, usize>,
    pub cached_lib_index: Vec<(i64, String, String)>,
    pub current_song: Option<Song>,
    pub current_stream_url: Option<String>,
    pub media_loaded: bool,
    pub resume_ms: u64,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub is_seeking: bool,
    pub seek_preview: f32,
    pub last_status: String,

    // Cola y contexto
    pub context: Vec<PlayEntry>,
    pub context_pos: isize,
    pub up_next: Vec<i64>,
    pub history: Vec<i64>,

    // Temporizador sueño
    pub sleep_deadline: Option<Instant>,
    pub sleep_end_of_track: bool,

    // Búsqueda
    pub search_query: String,
    pub search_input_id: text_input::Id,
    pub searching: bool,
    pub show_results: bool,
    pub last_search_query: String,
    pub search_local: Vec<Song>,
    pub search_yt: Vec<YtResult>,
    pub search_error: Option<String>,

    // Descargas
    pub download_queue: VecDeque<DownloadJob>,
    pub current_download: Option<DownloadJob>,
    pub download_progress: Arc<Mutex<Option<u8>>>,
    pub download_pct: Option<u8>,
    pub saving_ids: HashSet<String>,

    // En línea
    pub play_token: u64,
    pub loading_online: bool,

    // Biblioteca
    pub selected_genre: String,
    pub lib_filter: String,
    pub lib_sort: SortMode,

    // Explorar
    pub charts: HashMap<String, Vec<ChartTrack>>,
    pub chart_loading: HashSet<String>,
    pub chart_errors: HashMap<String, String>,
    pub explore_genre_label: String,
    pub explore_genre_loading: bool,
    pub explore_genre_results: Vec<YtResult>,
    pub explore_genre_error: Option<String>,

    // Página de canción
    pub song_page_song: Option<Song>,
    pub song_page_follow: bool,
    pub song_page_artist_local: Vec<Song>,
    pub artist_top_key: String,
    pub artist_top_loading: bool,
    pub artist_top_tracks: Vec<ChartTrack>,
    pub artist_yt_results: Vec<YtResult>,
    pub artist_top_error: Option<String>,

    // Ajustes y mantenimiento
    pub ytdlp_ver: Option<String>,
    pub updating_ytdlp: bool,
    pub output_devices: Vec<AudioDevice>,

    // Overlays
    pub popup: ActivePopup,
    pub dialog: ActiveDialog,
    pub toast: Option<(String, Instant)>,
}

impl PuquichuApp {
    pub fn boot() -> (Self, Task<Message>) {
        let settings = Settings::load();
        let _ = db::init_and_migrate_db();
        let season = Season::resolve(&settings.season_theme);
        let player = AudioEngine::new(settings.audio_device.clone(), settings.default_volume);
        let platform_media = PlatformMedia::start();
        let all_songs = db::get_all_songs().unwrap_or_default();

        let mut app = Self {
            settings,
            season,
            player,
            platform_media,
            page: Page::Home,
            prev_page: Page::Home,
            is_maximized: false,
            all_songs,
            cached_library: Vec::new(),
            cached_top_songs: Vec::new(),
            cached_recent_songs: Vec::new(),
            cached_genre_counts: HashMap::new(),
            cached_lib_index: Vec::new(),
            current_song: None,
            current_stream_url: None,
            media_loaded: false,
            resume_ms: 0,
            position_ms: 0,
            duration_ms: 0,
            is_seeking: false,
            seek_preview: 0.0,
            last_status: "Stopped".to_string(),
            context: Vec::new(),
            context_pos: -1,
            up_next: Vec::new(),
            history: Vec::new(),
            sleep_deadline: None,
            sleep_end_of_track: false,
            search_query: String::new(),
            search_input_id: text_input::Id::unique(),
            searching: false,
            show_results: false,
            last_search_query: String::new(),
            search_local: Vec::new(),
            search_yt: Vec::new(),
            search_error: None,
            download_queue: VecDeque::new(),
            current_download: None,
            download_progress: Arc::new(Mutex::new(None)),
            download_pct: None,
            saving_ids: HashSet::new(),
            play_token: 0,
            loading_online: false,
            selected_genre: "Todos".to_string(),
            lib_filter: String::new(),
            lib_sort: SortMode::MostPlayed,
            charts: HashMap::new(),
            chart_loading: HashSet::new(),
            chart_errors: HashMap::new(),
            explore_genre_label: EXPLORE_GENRES[0].0.to_string(),
            explore_genre_loading: false,
            explore_genre_results: Vec::new(),
            explore_genre_error: None,
            song_page_song: None,
            song_page_follow: false,
            song_page_artist_local: Vec::new(),
            artist_top_key: String::new(),
            artist_top_loading: false,
            artist_top_tracks: Vec::new(),
            artist_yt_results: Vec::new(),
            artist_top_error: None,
            ytdlp_ver: None,
            updating_ytdlp: false,
            output_devices: Vec::new(),
            popup: ActivePopup::None,
            dialog: ActiveDialog::None,
            toast: None,
        };

        app.rebuild_song_caches();
        app.restore_session();

        let dl_dir = app.settings.download_dir.clone();
        let warmup = Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    clean_interrupted_downloads(&dl_dir, 6);
                    ytdlp::ytdlp_version()
                })
                .await
                .ok()
                .flatten()
            },
            Message::WarmupDone,
        );

        (app, warmup)
    }

    pub fn title(&self) -> String {
        if let Some(ref s) = self.current_song {
            let t = display_title(&s.title, &s.artist);
            format!("{t} · {APP_NAME}")
        } else {
            APP_NAME.to_string()
        }
    }

    pub fn theme(&self) -> Theme {
        app_theme(self.season.palette())
    }

    pub fn palette(&self) -> Palette {
        self.season.palette()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            iced::window::close_requests().map(|_| Message::WindowClose),
            Subscription::run(platform::media_command_stream).map(Message::PlatformMediaCmd),
            event::listen_with(|ev, status, _| {
                if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = ev {
                    let captured = status == event::Status::Captured;
                    // Siempre dejar pasar atajos con Ctrl/Shift o Escape; las teclas simples solo si ningún input las capturó
                    if !captured
                        || modifiers.control()
                        || modifiers.shift()
                        || matches!(key, Key::Named(Named::Escape))
                    {
                        return Some(Message::KeyPressed(key, modifiers, captured));
                    }
                }
                None
            }),
        ];

        // Activar el temporizador de 250 ms SOLO cuando hay actividad (0% CPU en reposo)
        let needs_tick = self.player.is_playing()
            || self.last_status == "Playing"
            || self.toast.is_some()
            || self.current_download.is_some()
            || self.sleep_deadline.is_some();
        if needs_tick {
            subs.push(iced::time::every(Duration::from_millis(250)).map(|_| Message::Tick));
        }

        Subscription::batch(subs)
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now() + Duration::from_millis(2600)));
    }

    fn refresh_songs(&mut self) {
        self.all_songs = db::get_all_songs().unwrap_or_default();
        if let Some(ref cur) = self.current_song {
            if cur.id > 0 {
                if let Some(fresh) = self.all_songs.iter().find(|s| s.id == cur.id).cloned() {
                    self.current_song = Some(fresh);
                }
            }
        }
        if let Some(ref sp) = self.song_page_song {
            if sp.id > 0 {
                if let Some(fresh) = self.all_songs.iter().find(|s| s.id == sp.id).cloned() {
                    self.song_page_song = Some(fresh);
                }
            }
        }
        self.rebuild_song_caches();
    }

    fn rebuild_song_caches(&mut self) {
        // Top 10 más escuchadas (sidebar)
        let mut top = self.all_songs.clone();
        top.sort_by(|a, b| {
            b.play_count
                .cmp(&a.play_count)
                .then(b.last_played.cmp(&a.last_played))
        });
        top.truncate(10);
        self.cached_top_songs = top;

        // Top 14 escuchadas recientemente (home)
        let mut recent = self.all_songs.clone();
        recent.sort_by(|a, b| b.last_played.cmp(&a.last_played));
        recent.truncate(14);
        self.cached_recent_songs = recent;

        // Conteo por género e índice en memoria de canciones locales existentes (evita stat() en view())
        let mut counts: HashMap<String, usize> = HashMap::new();
        let mut index = Vec::with_capacity(self.all_songs.len());
        for s in &self.all_songs {
            *counts.entry(s.genre.clone()).or_insert(0) += 1;
            if !s.file_path.is_empty() && Path::new(&s.file_path).exists() {
                index.push((s.id, s.title.to_lowercase(), s.artist.to_lowercase()));
            }
        }
        self.cached_genre_counts = counts;
        self.cached_lib_index = index;

        self.rebuild_library_cache();
    }

    fn rebuild_library_cache(&mut self) {
        let needle = norm_text(self.lib_filter.trim());
        let mut list: Vec<Song> = self
            .all_songs
            .iter()
            .filter(|s| {
                if self.selected_genre == FAV_FILTER {
                    if !s.favorite {
                        return false;
                    }
                } else if self.selected_genre != "Todos" && s.genre != self.selected_genre {
                    return false;
                }
                if !needle.is_empty() {
                    let hay = norm_text(&format!("{} {} {}", s.title, s.artist, s.genre));
                    if !hay.contains(&needle) {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();

        match self.lib_sort {
            SortMode::MostPlayed => {
                list.sort_by(|a, b| {
                    b.play_count
                        .cmp(&a.play_count)
                        .then(b.last_played.cmp(&a.last_played))
                });
            }
            SortMode::RecentlyPlayed => {
                list.sort_by(|a, b| b.last_played.cmp(&a.last_played));
            }
            SortMode::RecentlyAdded => {
                list.sort_by(|a, b| b.added_at.cmp(&a.added_at).then(b.id.cmp(&a.id)));
            }
            SortMode::ByGenre => {
                list.sort_by(|a, b| {
                    a.genre
                        .cmp(&b.genre)
                        .then(a.title.to_lowercase().cmp(&b.title.to_lowercase()))
                });
            }
            SortMode::TitleAZ => {
                list.sort_by_key(|a| a.title.to_lowercase());
            }
        }
        self.cached_library = list;
    }

    fn restore_session(&mut self) {
        let Some(last_id) = self.settings.last_song_id else {
            return;
        };
        if let Some(song) = self.all_songs.iter().find(|s| s.id == last_id).cloned() {
            if Path::new(&song.file_path).exists() {
                let dur_ms = (song.duration.max(0) as u64) * 1000;
                let mut pos = self.settings.last_position_ms;
                if dur_ms > 5000 && pos + 3000 >= dur_ms {
                    pos = 0;
                }
                self.current_song = Some(song);
                self.media_loaded = false;
                self.resume_ms = pos;
                self.position_ms = pos;
                self.duration_ms = dur_ms;
                self.sync_platform_media("Paused");
            }
        }
    }

    fn persist_session(&mut self) {
        if let Some(ref s) = self.current_song {
            if s.id > 0 {
                self.settings.last_song_id = Some(s.id);
                let pos = if self.media_loaded {
                    self.player.position_ms()
                } else {
                    self.resume_ms
                };
                self.settings.last_position_ms = pos;
            }
        }
        self.settings.default_volume = self.player.volume();
        let _ = self.settings.save();
    }

    fn sync_platform_media(&self, status: &str) {
        let st = MediaState::from_song(
            self.current_song.as_ref(),
            status,
            self.position_ms,
            self.duration_ms,
            self.settings.loop_enabled,
            self.settings.shuffle,
            self.player.volume(),
        );
        self.platform_media.update_state(st);
    }

    /// Comprueba en memoria (0 syscalls, 0 clones) si una pista de ranking ya está en la biblioteca.
    pub fn match_in_library_id(&self, track: &ChartTrack) -> Option<i64> {
        let t = track
            .title
            .to_lowercase()
            .split(" (")
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        let a = track
            .artist
            .to_lowercase()
            .split(',')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if t.len() < 2 {
            return None;
        }
        self.cached_lib_index
            .iter()
            .find(|(_, st, sa)| st.contains(&t) && (a.is_empty() || sa.contains(&a) || st.contains(&a)))
            .map(|(id, _, _)| *id)
    }

    fn update_song_with_safe_move(
        &mut self,
        song_id: i64,
        title: &str,
        artist: &str,
        new_genre: &str,
    ) -> Result<Song, String> {
        // Si es la canción en reproducción y va a moverse de carpeta, liberar primero el handle (crucial en Windows)
        let is_current_moving = self.current_song.as_ref().is_some_and(|cur| {
            cur.id == song_id
                && !cur.is_stream
                && self.media_loaded
                && self.settings.organize_by_genre
                && cur.genre != new_genre
        });

        let restore = if is_current_moving {
            let was_playing = self.player.is_playing();
            let pos = self.player.position_ms();
            let dur = self.duration_ms;
            self.player.stop();
            Some((was_playing, pos, dur))
        } else {
            None
        };

        let res = db::update_song_info(song_id, title, artist, new_genre, &self.settings);

        if let Some((was_playing, pos, dur)) = restore {
            if let Ok(ref updated) = res {
                self.player
                    .load(updated.file_path.clone(), pos, was_playing, dur);
                self.media_loaded = true;
                self.position_ms = pos;
                self.last_status = if was_playing { "Playing" } else { "Paused" }.to_string();
            } else if let Some(ref cur) = self.current_song {
                self.player
                    .load(cur.file_path.clone(), pos, was_playing, dur);
                self.media_loaded = true;
            }
        }
        res
    }

    fn play_local_song(&mut self, song_id: i64, record_history: bool) -> Task<Message> {
        let Some(song) = db::get_song_by_id(song_id).ok().flatten() else {
            self.show_toast("Canción no encontrada en la biblioteca");
            return Task::none();
        };
        if !Path::new(&song.file_path).exists() {
            self.show_toast("El archivo ya no existe en el disco");
            return Task::none();
        }
        if record_history {
            if let Some(ref prev) = self.current_song {
                if prev.id > 0 && prev.id != song.id {
                    self.history.push(prev.id);
                    if self.history.len() > 80 {
                        self.history.remove(0);
                    }
                }
            }
        }
        let updated = db::record_play(song.id).ok().flatten().unwrap_or(song);
        self.start_local_playback(updated, 0)
    }

    fn start_local_playback(&mut self, song: Song, start_ms: u64) -> Task<Message> {
        self.play_token += 1;
        self.loading_online = false;
        self.current_stream_url = None;
        let dur_ms = (song.duration.max(0) as u64) * 1000;
        self.player
            .load(song.file_path.clone(), start_ms, true, dur_ms);
        self.media_loaded = true;
        self.resume_ms = 0;
        self.position_ms = start_ms;
        self.duration_ms = dur_ms;
        self.current_song = Some(song.clone());
        self.last_status = "Playing".to_string();
        self.refresh_songs();
        if self.page == Page::SongDetail && self.song_page_follow {
            let task = self.load_song_page_data(song.clone());
            self.sync_platform_media("Playing");
            return task;
        }
        if self.settings.notifications {
            let t = display_title(&song.title, &song.artist);
            platform::desktop_notify(&t, &song.artist);
        }
        self.sync_platform_media("Playing");
        Task::none()
    }

    fn start_online_playback(&mut self, item: OnlineItem) -> Task<Message> {
        if !item.id.is_empty() {
            if let Ok(Some(local)) = db::get_song_by_source_id(&item.id) {
                if Path::new(&local.file_path).exists() {
                    return self.play_local_song(local.id, true);
                }
            }
        }
        self.play_token += 1;
        let token = self.play_token;
        self.loading_online = true;
        let label = if !item.title.is_empty() {
            item.title.clone()
        } else {
            item.query.clone()
        };
        self.show_toast(format!("Cargando «{}»…", truncate_str(&label, 44)));
        let audio_fmt = self.settings.audio_format.clone();
        Task::perform(
            async move {
                let res = tokio::task::spawn_blocking(move || ytdlp::resolve_stream_url(item, &audio_fmt))
                    .await
                    .unwrap_or_else(|e| Err(e.to_string()));
                (token, res)
            },
            |(t, r)| Message::OnlineResolved(t, r),
        )
    }

    fn enqueue_download(&mut self, job: DownloadJob) -> Task<Message> {
        if !job.id.is_empty() && self.saving_ids.contains(&job.id) {
            return Task::none();
        }
        if !job.id.is_empty() {
            self.saving_ids.insert(job.id.clone());
        }
        self.download_queue.push_back(job);
        if self.current_download.is_none() {
            self.start_next_download()
        } else {
            Task::none()
        }
    }

    fn start_next_download(&mut self) -> Task<Message> {
        let Some(job) = self.download_queue.pop_front() else {
            self.current_download = None;
            self.download_pct = None;
            return Task::none();
        };
        self.current_download = Some(job.clone());
        self.download_pct = None;
        if let Ok(mut p) = self.download_progress.lock() {
            *p = None;
        }
        let progress_arc = Arc::clone(&self.download_progress);
        let settings = self.settings.clone();
        let job_clone = job.clone();
        Task::perform(
            async move {
                let res = tokio::task::spawn_blocking(move || {
                    ytdlp::download_song(&job_clone, &settings, |pct| {
                        if let Ok(mut p) = progress_arc.lock() {
                            *p = pct;
                        }
                    })
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
                (job, res)
            },
            |(j, r)| Message::DownloadFinished(j, r),
        )
    }

    fn ensure_context(&mut self) {
        if !self.context.is_empty() {
            return;
        }
        self.context = self
            .cached_library
            .iter()
            .map(|s| PlayEntry::Local(s.id))
            .collect();
        if let Some(ref cur) = self.current_song {
            if let Some(idx) = self.cached_library.iter().position(|s| s.id == cur.id) {
                self.context_pos = idx as isize;
            }
        }
    }

    fn play_next(&mut self, auto: bool) -> Task<Message> {
        if let Some(next_id) = self.up_next.first().copied() {
            self.up_next.remove(0);
            return self.play_local_song(next_id, true);
        }
        self.ensure_context();
        if self.context.is_empty() {
            if !auto {
                self.show_toast("No hay canciones en la lista");
            }
            return Task::none();
        }
        let next_idx = if self.settings.shuffle && self.context.len() > 1 {
            let mut rng = rand::thread_rng();
            let mut indices: Vec<usize> = (0..self.context.len())
                .filter(|&i| i as isize != self.context_pos)
                .collect();
            indices.shuffle(&mut rng);
            indices[0]
        } else {
            ((self.context_pos + 1).max(0) as usize) % self.context.len()
        };
        self.context_pos = next_idx as isize;
        let entry = self.context[next_idx].clone();
        self.play_entry(entry)
    }

    fn play_prev(&mut self) -> Task<Message> {
        if self.media_loaded && self.position_ms > 3000 {
            self.player.seek_ms(0);
            self.position_ms = 0;
            return Task::none();
        }
        if let Some(prev_id) = self.history.pop() {
            return self.play_local_song(prev_id, false);
        }
        self.ensure_context();
        if self.context.is_empty() {
            return Task::none();
        }
        let len = self.context.len() as isize;
        let idx = ((self.context_pos - 1).rem_euclid(len)) as usize;
        self.context_pos = idx as isize;
        let entry = self.context[idx].clone();
        self.play_entry(entry)
    }

    fn play_entry(&mut self, entry: PlayEntry) -> Task<Message> {
        match entry {
            PlayEntry::Local(id) => self.play_local_song(id, true),
            PlayEntry::Online(item) => self.start_online_playback(item),
        }
    }

    fn load_song_page_data(&mut self, song: Song) -> Task<Message> {
        let artist = song.artist.clone();
        let sid = song.id;
        self.song_page_artist_local = db::get_artist_songs(&artist, sid).unwrap_or_default();
        self.song_page_song = Some(song.clone());

        let unknown = matches!(
            artist.to_lowercase().as_str(),
            "artista desconocido" | "youtube" | "youtube music" | ""
        );
        let key = if unknown {
            format!("yt:{} {}", display_title(&song.title, &artist), song.genre)
        } else {
            format!("artist:{artist}")
        };
        if key == self.artist_top_key {
            return Task::none();
        }
        self.artist_top_key = key.clone();
        self.artist_top_loading = true;
        self.artist_top_tracks.clear();
        self.artist_yt_results.clear();
        self.artist_top_error = None;

        if unknown {
            let query = format!("{} {}", display_title(&song.title, &artist), song.genre);
            Task::perform(
                async move {
                    let res = tokio::task::spawn_blocking(move || ytdlp::search_youtube(&query, 8))
                        .await
                        .unwrap_or_else(|e| Err(e.to_string()));
                    (key, res)
                },
                |(k, r)| Message::ArtistYtLoaded(k, r),
            )
        } else {
            let artist_q = artist.clone();
            Task::perform(
                async move {
                    let res =
                        tokio::task::spawn_blocking(move || deezer::fetch_deezer_artist_top(&artist_q, 15))
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()));
                    (key, res)
                },
                |(k, r)| Message::ArtistTopLoaded(k, r),
            )
        }
    }

    fn handle_media_command(&mut self, cmd: MediaCommand) -> Task<Message> {
        match cmd {
            MediaCommand::PlayPause => self.update(Message::TogglePlayPause),
            MediaCommand::Play => {
                if !self.player.is_playing() {
                    self.update(Message::TogglePlayPause)
                } else {
                    Task::none()
                }
            }
            MediaCommand::Pause | MediaCommand::Stop => {
                if self.player.is_playing() {
                    self.update(Message::TogglePlayPause)
                } else {
                    Task::none()
                }
            }
            MediaCommand::Next => self.update(Message::NextSong),
            MediaCommand::Previous => self.update(Message::PrevSong),
            MediaCommand::SeekRelativeMs(delta) => self.update(Message::SeekRelativeMs(delta)),
            MediaCommand::SetPositionMs(ms) => {
                if self.media_loaded {
                    self.player.seek_ms(ms);
                    self.position_ms = ms;
                } else {
                    self.resume_ms = ms;
                    return self.update(Message::TogglePlayPause);
                }
                Task::none()
            }
            MediaCommand::Raise => iced::window::get_latest().and_then(iced::window::gain_focus),
            MediaCommand::Quit => self.update(Message::WindowClose),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Noop => Task::none(),
            Message::PlatformMediaCmd(cmd) => self.handle_media_command(cmd),
            Message::Tick => {
                // Expirar toast
                if let Some((_, until)) = &self.toast {
                    if Instant::now() >= *until {
                        self.toast = None;
                    }
                }
                // Actualizar progreso de descarga
                if self.current_download.is_some() {
                    if let Ok(p) = self.download_progress.lock() {
                        self.download_pct = *p;
                    }
                }
                let mut tasks = Vec::new();

                // Estado de audio
                let snap = self.player.poll_snapshot();
                if self.media_loaded {
                    if !self.is_seeking {
                        self.position_ms = snap.position_ms;
                    }
                    if snap.duration_ms > 0 {
                        self.duration_ms = snap.duration_ms;
                        if let Some(ref mut cur) = self.current_song {
                            if cur.id > 0 && cur.duration <= 0 {
                                let sec = (snap.duration_ms / 1000) as i64;
                                cur.duration = sec;
                                let _ = db::update_duration(cur.id, sec);
                            }
                        }
                    }
                }

                // Temporizador de sueño
                if let Some(deadline) = self.sleep_deadline {
                    if Instant::now() >= deadline {
                        self.sleep_deadline = None;
                        if self.player.is_playing() {
                            self.player.pause();
                            self.show_toast("Temporizador: reproducción en pausa");
                        }
                    }
                }

                // Error del motor de audio
                if let Some(err) = snap.error {
                    self.media_loaded = false;
                    self.show_toast(format!("Audio: {}", truncate_str(&err, 72)));
                }

                // Fin de pista
                if snap.ended {
                    if self.sleep_end_of_track {
                        self.sleep_end_of_track = false;
                        self.media_loaded = false;
                        self.resume_ms = 0;
                        self.position_ms = 0;
                        self.show_toast("Temporizador: pausa al terminar la canción");
                    } else if self.settings.loop_enabled {
                        let dur = self.duration_ms;
                        if let Some(ref cur) = self.current_song {
                            if !cur.file_path.is_empty() && Path::new(&cur.file_path).exists() {
                                self.player.load(cur.file_path.clone(), 0, true, dur);
                                self.position_ms = 0;
                            } else if let Some(ref url) = self.current_stream_url {
                                self.player.load(url.clone(), 0, true, dur);
                                self.position_ms = 0;
                            } else {
                                self.media_loaded = false;
                                self.resume_ms = 0;
                                self.position_ms = 0;
                            }
                        }
                    } else if self.settings.auto_next {
                        self.media_loaded = false;
                        tasks.push(self.play_next(true));
                    } else {
                        // Permitir volver a reproducir desde 0:00 al pulsar Play
                        self.media_loaded = false;
                        self.resume_ms = 0;
                        self.position_ms = 0;
                    }
                }

                let cur_status = if snap.playing || self.player.is_playing() {
                    "Playing"
                } else if self.current_song.is_some() {
                    "Paused"
                } else {
                    "Stopped"
                };
                if cur_status != self.last_status {
                    self.last_status = cur_status.to_string();
                    self.sync_platform_media(cur_status);
                }

                if tasks.is_empty() {
                    Task::none()
                } else {
                    Task::batch(tasks)
                }
            }

            Message::WarmupDone(ver) => {
                self.ytdlp_ver = ver;
                Task::none()
            }

            Message::WindowDrag => iced::window::get_latest().and_then(iced::window::drag),
            Message::WindowMinimize => {
                iced::window::get_latest().and_then(|id| iced::window::minimize(id, true))
            }
            Message::WindowToggleMaximize => {
                iced::window::get_latest().and_then(|id| {
                    iced::window::toggle_maximize(id).chain(
                        iced::window::get_maximized(id).map(Message::WindowMaximizedChecked),
                    )
                })
            }
            Message::WindowMaximizedChecked(m) => {
                self.is_maximized = m;
                Task::none()
            }
            Message::WindowClose => {
                self.persist_session();
                self.player.stop();
                iced::window::get_latest().and_then(iced::window::close)
            }

            Message::KeyPressed(key, mods, captured) => {
                if self.dialog_open() {
                    if matches!(key, Key::Named(Named::Escape)) {
                        self.dialog = ActiveDialog::None;
                    }
                    return Task::none();
                }
                if mods.control() {
                    match key.as_ref() {
                        Key::Character("f") | Key::Character("F") => {
                            self.page = Page::Home;
                            return text_input::focus(self.search_input_id.clone());
                        }
                        Key::Named(Named::ArrowRight) => return self.update(Message::NextSong),
                        Key::Named(Named::ArrowLeft) => return self.update(Message::PrevSong),
                        Key::Named(Named::ArrowUp) => {
                            let v = (self.player.volume() as i16 + 5).clamp(0, 100) as f32;
                            let _ = self.update(Message::VolumeChanged(v));
                            return self.update(Message::VolumeReleased);
                        }
                        Key::Named(Named::ArrowDown) => {
                            let v = (self.player.volume() as i16 - 5).clamp(0, 100) as f32;
                            let _ = self.update(Message::VolumeChanged(v));
                            return self.update(Message::VolumeReleased);
                        }
                        Key::Character("m") | Key::Character("M") => {
                            return self.update(Message::ToggleMute);
                        }
                        Key::Character("d") | Key::Character("D") => {
                            return self.update(Message::ToggleCurrentFavorite);
                        }
                        Key::Character("s") | Key::Character("S") => {
                            return self.update(Message::ToggleShuffle);
                        }
                        Key::Character("r") | Key::Character("R") => {
                            return self.update(Message::ToggleLoop);
                        }
                        Key::Character("1") => return self.update(Message::GoPage(Page::Home)),
                        Key::Character("2") => return self.update(Message::OpenExplore),
                        Key::Character("3") => {
                            return self.update(Message::OpenLibraryGenre("Todos".to_string()));
                        }
                        Key::Character("4") => {
                            return self.update(Message::OpenLibraryGenre(FAV_FILTER.to_string()));
                        }
                        Key::Character("5") => return self.update(Message::GoPage(Page::Settings)),
                        _ => {}
                    }
                } else if mods.shift() && !captured {
                    match key.as_ref() {
                        Key::Named(Named::ArrowRight) => {
                            return self.update(Message::SeekRelativeMs(10_000));
                        }
                        Key::Named(Named::ArrowLeft) => {
                            return self.update(Message::SeekRelativeMs(-10_000));
                        }
                        _ => {}
                    }
                } else {
                    match key.as_ref() {
                        Key::Named(Named::Escape) => {
                            if self.popup != ActivePopup::None {
                                self.popup = ActivePopup::None;
                            } else if self.show_results {
                                self.show_results = false;
                            }
                        }
                        Key::Named(Named::Space) if !captured => {
                            return self.update(Message::TogglePlayPause);
                        }
                        _ => {}
                    }
                }
                Task::none()
            }

            // Navegación
            Message::GoPage(p) => {
                self.popup = ActivePopup::None;
                self.page = p;
                Task::none()
            }
            Message::OpenExplore => {
                self.popup = ActivePopup::None;
                self.page = Page::Explore;
                let mut tasks = Vec::new();
                for kind in ["peru", "global"] {
                    if !self.charts.contains_key(kind) && !self.chart_loading.contains(kind) {
                        tasks.push(self.update(Message::LoadChart(kind.to_string(), false)));
                    }
                }
                if self.explore_genre_results.is_empty() && !self.explore_genre_loading {
                    let first = self.explore_genre_label.clone();
                    tasks.push(self.update(Message::LoadExploreGenre(first)));
                }
                Task::batch(tasks)
            }
            Message::OpenLibraryGenre(g) => {
                self.popup = ActivePopup::None;
                if self.selected_genre != g {
                    self.selected_genre = g;
                    self.rebuild_library_cache();
                }
                self.page = Page::Library;
                Task::none()
            }
            Message::OpenSongPage(opt_id) => {
                self.popup = ActivePopup::None;
                let (song_opt, follow) = match opt_id {
                    Some(id) => {
                        let s = self.all_songs.iter().find(|x| x.id == id).cloned();
                        let fol = self
                            .current_song
                            .as_ref()
                            .map(|c| c.id == id)
                            .unwrap_or(false);
                        (s, fol)
                    }
                    None => (self.current_song.clone(), true),
                };
                let Some(song) = song_opt else {
                    self.show_toast("Elige una canción para ver sus detalles");
                    return Task::none();
                };
                if self.page != Page::SongDetail {
                    self.prev_page = self.page;
                }
                self.song_page_follow = follow;
                self.page = Page::SongDetail;
                self.load_song_page_data(song)
            }
            Message::SongPageBack => {
                self.page = self.prev_page;
                Task::none()
            }

            // Búsqueda
            Message::SearchInputChanged(s) => {
                self.search_query = s;
                Task::none()
            }
            Message::SubmitSearch => {
                let q = self.search_query.trim().to_string();
                if q.is_empty() {
                    return Task::none();
                }
                self.searching = true;
                self.show_results = true;
                self.last_search_query = q.clone();
                self.search_error = None;
                self.search_local = db::search_songs_in_slice(&self.all_songs, &q, 4);
                self.search_yt.clear();
                let q_clone = q.clone();
                Task::perform(
                    async move {
                        let yt = tokio::task::spawn_blocking(move || ytdlp::search_youtube(&q_clone, 8))
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()));
                        (q, yt)
                    },
                    |(q, yt)| Message::SearchFinished(q, yt),
                )
            }
            Message::CloseResults => {
                self.show_results = false;
                Task::none()
            }
            Message::SearchFinished(q, yt_res) => {
                if q != self.last_search_query {
                    return Task::none();
                }
                self.searching = false;
                match yt_res {
                    Ok(list) => {
                        self.search_yt = list;
                        self.search_error = None;
                    }
                    Err(e) => {
                        self.search_error = Some(e);
                    }
                }
                Task::none()
            }

            // Reproducción
            Message::PlayLocalSong(id) => {
                self.popup = ActivePopup::None;
                self.play_local_song(id, true)
            }
            Message::PlayLibraryIndex(idx) => {
                let entries: Vec<PlayEntry> = self
                    .cached_library
                    .iter()
                    .map(|s| PlayEntry::Local(s.id))
                    .collect();
                self.update(Message::PlayFromList(entries, idx))
            }
            Message::PlayTopIndex(idx) => {
                let entries: Vec<PlayEntry> = self
                    .cached_top_songs
                    .iter()
                    .map(|s| PlayEntry::Local(s.id))
                    .collect();
                self.update(Message::PlayFromList(entries, idx))
            }
            Message::PlayRecentIndex(idx) => {
                let entries: Vec<PlayEntry> = self
                    .cached_recent_songs
                    .iter()
                    .map(|s| PlayEntry::Local(s.id))
                    .collect();
                self.update(Message::PlayFromList(entries, idx))
            }
            Message::PlayArtistLocalIndex(idx) => {
                let entries: Vec<PlayEntry> = self
                    .song_page_artist_local
                    .iter()
                    .map(|s| PlayEntry::Local(s.id))
                    .collect();
                self.update(Message::PlayFromList(entries, idx))
            }
            Message::PlayChartIndex(kind, idx) => {
                let list_opt = if kind == "artist_top" {
                    Some(self.artist_top_tracks.clone())
                } else {
                    self.charts.get(&kind).cloned()
                };
                let Some(list) = list_opt else {
                    return Task::none();
                };
                let Some(track) = list.get(idx).cloned() else {
                    return Task::none();
                };
                let entries: Vec<PlayEntry> = list
                    .iter()
                    .map(|t| {
                        if let Some(local_id) = self.match_in_library_id(t) {
                            PlayEntry::Local(local_id)
                        } else {
                            PlayEntry::Online(OnlineItem {
                                id: String::new(),
                                title: t.title.clone(),
                                artist: t.artist.clone(),
                                channel: String::new(),
                                duration: t.duration,
                                url: String::new(),
                                thumb: String::new(),
                                cover: t.cover.clone(),
                                query: t.query.clone(),
                            })
                        }
                    })
                    .collect();
                self.context = entries;
                self.context_pos = idx as isize;
                if let Some(local_id) = self.match_in_library_id(&track) {
                    self.play_local_song(local_id, true)
                } else {
                    let item = OnlineItem {
                        id: String::new(),
                        title: track.title,
                        artist: track.artist,
                        channel: String::new(),
                        duration: track.duration,
                        url: String::new(),
                        thumb: String::new(),
                        cover: track.cover,
                        query: track.query,
                    };
                    self.start_online_playback(item)
                }
            }
            Message::PlayFromList(entries, pos) => {
                self.popup = ActivePopup::None;
                if pos >= entries.len() {
                    return Task::none();
                }
                self.context = entries;
                self.context_pos = pos as isize;
                let entry = self.context[pos].clone();
                self.play_entry(entry)
            }
            Message::PlayYtResult(res) => {
                if let Some(ref local) = res.local_song {
                    if Path::new(&local.file_path).exists() {
                        return self.play_local_song(local.id, true);
                    }
                }
                let item = OnlineItem {
                    id: res.id,
                    title: res.title.clone(),
                    artist: res.channel.clone(),
                    channel: res.channel,
                    duration: res.duration,
                    url: res.url,
                    thumb: res.thumb,
                    cover: String::new(),
                    query: res.title,
                };
                self.start_online_playback(item)
            }
            Message::OnlineResolved(token, res) => {
                if token != self.play_token {
                    return Task::none();
                }
                self.loading_online = false;
                match res {
                    Ok((item, stream_url)) => {
                        let title = if !item.title.is_empty() {
                            item.title.clone()
                        } else {
                            item.query.clone()
                        };
                        let artist = if !item.artist.is_empty() {
                            item.artist.clone()
                        } else if !item.channel.is_empty() {
                            item.channel.clone()
                        } else {
                            "YouTube Music".to_string()
                        };
                        let genre = detect_genre(&title, &artist, &[], &[]);
                        let thumb = if !item.cover.is_empty() {
                            item.cover.clone()
                        } else {
                            item.thumb.clone()
                        };
                        let song = Song::new_stream(
                            item.id.clone(),
                            title.clone(),
                            artist.clone(),
                            genre,
                            thumb,
                            item.duration,
                        );
                        let dur_ms = (item.duration.max(0) as u64) * 1000;
                        self.current_stream_url = Some(stream_url.clone());
                        self.player.load(stream_url, 0, true, dur_ms);
                        self.media_loaded = true;
                        self.resume_ms = 0;
                        self.position_ms = 0;
                        self.duration_ms = dur_ms;
                        self.current_song = Some(song.clone());
                        self.last_status = "Playing".to_string();
                        self.sync_platform_media("Playing");

                        let mut tasks = Vec::new();
                        if self.page == Page::SongDetail && self.song_page_follow {
                            tasks.push(self.load_song_page_data(song));
                        }
                        if self.settings.listen_mode == "save" && !item.id.is_empty() {
                            tasks.push(self.enqueue_download(DownloadJob {
                                id: item.id,
                                title: title.clone(),
                                query: item.query,
                                url: item.url,
                                favorite: false,
                            }));
                        }
                        Task::batch(tasks)
                    }
                    Err(e) => {
                        self.show_toast(format!("No se pudo reproducir: {}", truncate_str(&e, 70)));
                        Task::none()
                    }
                }
            }
            Message::TogglePlayPause => {
                if !self.media_loaded {
                    if let Some(ref cur) = self.current_song {
                        if !cur.file_path.is_empty() && Path::new(&cur.file_path).exists() {
                            let s = cur.clone();
                            let resume = self.resume_ms;
                            return self.start_local_playback(s, resume);
                        }
                        if let Some(ref url) = self.current_stream_url {
                            let dur = self.duration_ms;
                            let resume = self.resume_ms;
                            self.player.load(url.clone(), resume, true, dur);
                            self.media_loaded = true;
                            self.resume_ms = 0;
                            self.position_ms = resume;
                            self.last_status = "Playing".to_string();
                            self.sync_platform_media("Playing");
                            return Task::none();
                        }
                    }
                    return Task::none();
                }
                if self.player.is_playing() {
                    self.player.pause();
                    self.last_status = "Paused".to_string();
                    self.sync_platform_media("Paused");
                } else {
                    self.player.play();
                    self.last_status = "Playing".to_string();
                    self.sync_platform_media("Playing");
                }
                Task::none()
            }
            Message::NextSong => self.play_next(false),
            Message::PrevSong => self.play_prev(),
            Message::SeekRelativeMs(delta) => {
                if !self.media_loaded {
                    return Task::none();
                }
                let next = (self.position_ms as i64 + delta).max(0) as u64;
                let clamped = if self.duration_ms > 0 {
                    next.min(self.duration_ms)
                } else {
                    next
                };
                self.player.seek_ms(clamped);
                self.position_ms = clamped;
                Task::none()
            }
            Message::SeekChanged(val) => {
                self.is_seeking = true;
                self.seek_preview = val;
                if self.duration_ms > 0 {
                    self.position_ms = ((val / 1000.0) * self.duration_ms as f32) as u64;
                }
                Task::none()
            }
            Message::SeekReleased => {
                self.is_seeking = false;
                if self.duration_ms > 0 {
                    let target = ((self.seek_preview / 1000.0) * self.duration_ms as f32) as u64;
                    if self.media_loaded {
                        self.player.seek_ms(target);
                        self.position_ms = target;
                    } else {
                        self.resume_ms = target;
                        self.position_ms = target;
                    }
                }
                Task::none()
            }
            Message::VolumeChanged(val) => {
                let v = val.round().clamp(0.0, 100.0) as u8;
                self.player.set_volume(v);
                if v > 0 && self.player.is_muted() {
                    self.player.set_mute(false);
                }
                self.settings.default_volume = v;
                Task::none()
            }
            Message::VolumeReleased => {
                let _ = self.settings.save();
                self.sync_platform_media(&self.last_status);
                Task::none()
            }
            Message::ToggleMute => {
                let next = !self.player.is_muted();
                self.player.set_mute(next);
                Task::none()
            }
            Message::ToggleShuffle => {
                self.settings.shuffle = !self.settings.shuffle;
                let _ = self.settings.save();
                self.show_toast(if self.settings.shuffle {
                    "Modo aleatorio activado"
                } else {
                    "Modo aleatorio desactivado"
                });
                self.sync_platform_media(&self.last_status);
                Task::none()
            }
            Message::ToggleLoop => {
                self.settings.loop_enabled = !self.settings.loop_enabled;
                let _ = self.settings.save();
                self.show_toast(if self.settings.loop_enabled {
                    "Repetir canción activado"
                } else {
                    "Repetir canción desactivado"
                });
                self.sync_platform_media(&self.last_status);
                Task::none()
            }
            Message::SaveCurrentStream(fav) => {
                let Some(ref cur) = self.current_song else {
                    return Task::none();
                };
                if !cur.is_stream || cur.source_id.is_empty() {
                    return Task::none();
                }
                let job = DownloadJob {
                    id: cur.source_id.clone(),
                    title: cur.title.clone(),
                    query: cur.title.clone(),
                    url: format!("https://www.youtube.com/watch?v={}", cur.source_id),
                    favorite: fav,
                };
                self.show_toast("Guardando en tu biblioteca…");
                self.enqueue_download(job)
            }

            // Descarga completada
            Message::DownloadFinished(job, res) => {
                if !job.id.is_empty() {
                    self.saving_ids.remove(&job.id);
                }
                match res {
                    Ok((song, was_downloaded)) => {
                        self.refresh_songs();
                        // Actualizar resultados de búsqueda/explorar si coinciden con este video
                        for r in &mut self.search_yt {
                            if r.id == song.source_id {
                                r.local_song = Some(song.clone());
                            }
                        }
                        for r in &mut self.explore_genre_results {
                            if r.id == song.source_id {
                                r.local_song = Some(song.clone());
                            }
                        }
                        // Si la canción actual es este mismo stream, promocionarla a local sin cortar audio
                        if let Some(ref mut cur) = self.current_song {
                            if cur.is_stream && !song.source_id.is_empty() && cur.source_id == song.source_id {
                                *cur = song.clone();
                                if self.page == Page::SongDetail && self.song_page_follow {
                                    self.song_page_song = Some(song.clone());
                                }
                            }
                        }
                        if was_downloaded {
                            let t = display_title(&song.title, &song.artist);
                            self.show_toast(format!("Guardada: {} [{}]", truncate_str(&t, 36), song.genre));
                            if self.settings.notifications {
                                platform::desktop_notify("Descarga completada", &t);
                            }
                        }
                    }
                    Err(e) => {
                        self.show_toast(format!("Error guardando: {}", truncate_str(&e, 64)));
                    }
                }
                self.start_next_download()
            }

            // Biblioteca
            Message::LibFilterChanged(s) => {
                self.lib_filter = s;
                self.rebuild_library_cache();
                Task::none()
            }
            Message::LibSortChanged(m) => {
                self.lib_sort = m;
                self.rebuild_library_cache();
                Task::none()
            }
            Message::PlayCurrentList(shuffle) => {
                if self.cached_library.is_empty() {
                    return Task::none();
                }
                self.settings.shuffle = shuffle;
                let _ = self.settings.save();
                let entries: Vec<PlayEntry> = self
                    .cached_library
                    .iter()
                    .map(|s| PlayEntry::Local(s.id))
                    .collect();
                let start = if shuffle {
                    use rand::Rng;
                    rand::thread_rng().gen_range(0..entries.len())
                } else {
                    0
                };
                self.update(Message::PlayFromList(entries, start))
            }
            Message::ToggleFavorite(id) => {
                if let Ok(now_fav) = db::toggle_favorite(id) {
                    self.refresh_songs();
                    self.show_toast(if now_fav {
                        "Añadida a Favoritas"
                    } else {
                        "Quitada de Favoritas"
                    });
                }
                Task::none()
            }
            Message::ToggleCurrentFavorite => {
                let Some(ref cur) = self.current_song else {
                    return Task::none();
                };
                if cur.id > 0 {
                    let id = cur.id;
                    return self.update(Message::ToggleFavorite(id));
                }
                if cur.is_stream {
                    self.show_toast("Guardando en Favoritas…");
                    return self.update(Message::SaveCurrentStream(true));
                }
                Task::none()
            }
            Message::ChangeCurrentGenre(new_genre) => {
                let Some(ref cur) = self.current_song else {
                    return Task::none();
                };
                if cur.id <= 0 {
                    return Task::none();
                }
                let id = cur.id;
                let title = cur.title.clone();
                let artist = cur.artist.clone();
                match self.update_song_with_safe_move(id, &title, &artist, &new_genre) {
                    Ok(updated) => {
                        self.current_song = Some(updated);
                        self.refresh_songs();
                        self.show_toast(format!("Género actualizado a {new_genre}"));
                    }
                    Err(e) => self.show_toast(format!("Error: {e}")),
                }
                Task::none()
            }
            Message::AddToQueue(id, next_up) => {
                self.popup = ActivePopup::None;
                if next_up {
                    self.up_next.insert(0, id);
                    self.show_toast("Sonará a continuación");
                } else {
                    self.up_next.push(id);
                    self.show_toast("Añadida a la cola");
                }
                Task::none()
            }
            Message::PlayFromQueue(idx) => {
                self.popup = ActivePopup::None;
                if idx < self.up_next.len() {
                    let id = self.up_next.remove(idx);
                    return self.play_local_song(id, true);
                }
                Task::none()
            }
            Message::ClearQueue => {
                self.up_next.clear();
                self.popup = ActivePopup::None;
                self.show_toast("Cola vaciada");
                Task::none()
            }
            Message::OpenSongMenu(id) => {
                self.popup = if self.popup == ActivePopup::SongMenu(id) {
                    ActivePopup::None
                } else {
                    ActivePopup::SongMenu(id)
                };
                Task::none()
            }
            Message::OpenEditDialog(id) => {
                self.popup = ActivePopup::None;
                if let Some(s) = self.all_songs.iter().find(|x| x.id == id) {
                    self.dialog = ActiveDialog::EditSong {
                        song_id: id,
                        title: s.title.clone(),
                        artist: s.artist.clone(),
                        genre: s.genre.clone(),
                    };
                }
                Task::none()
            }
            Message::EditTitleChanged(v) => {
                if let ActiveDialog::EditSong { ref mut title, .. } = self.dialog {
                    *title = v;
                }
                Task::none()
            }
            Message::EditArtistChanged(v) => {
                if let ActiveDialog::EditSong { ref mut artist, .. } = self.dialog {
                    *artist = v;
                }
                Task::none()
            }
            Message::EditGenreChanged(v) => {
                if let ActiveDialog::EditSong { ref mut genre, .. } = self.dialog {
                    *genre = v;
                }
                Task::none()
            }
            Message::SaveEditDialog => {
                if let ActiveDialog::EditSong {
                    song_id,
                    title,
                    artist,
                    genre,
                } = self.dialog.clone()
                {
                    let t = title.trim();
                    let a = artist.trim();
                    if !t.is_empty() {
                        let artist_clean = if a.is_empty() {
                            "Artista desconocido"
                        } else {
                            a
                        };
                        match self.update_song_with_safe_move(song_id, t, artist_clean, &genre) {
                            Ok(_) => {
                                self.refresh_songs();
                                self.show_toast("Información guardada");
                            }
                            Err(e) => self.show_toast(format!("Error: {e}")),
                        }
                    }
                    self.dialog = ActiveDialog::None;
                }
                Task::none()
            }
            Message::AskDeleteSong(id) => {
                self.popup = ActivePopup::None;
                if let Some(s) = self.all_songs.iter().find(|x| x.id == id) {
                    self.dialog = ActiveDialog::ConfirmDelete {
                        song_id: id,
                        title: display_title(&s.title, &s.artist),
                    };
                }
                Task::none()
            }
            Message::ConfirmDeleteSong(id, delete_file) => {
                self.dialog = ActiveDialog::None;
                if self.current_song.as_ref().map(|s| s.id == id).unwrap_or(false) {
                    self.player.stop();
                    self.current_song = None;
                    self.media_loaded = false;
                    self.position_ms = 0;
                    self.duration_ms = 0;
                }
                match db::delete_song(id, delete_file, &self.settings.download_dir) {
                    Ok(()) => {
                        self.up_next.retain(|&x| x != id);
                        self.refresh_songs();
                        if self.song_page_song.as_ref().map(|s| s.id == id).unwrap_or(false) {
                            self.page = Page::Library;
                            self.song_page_song = None;
                        }
                        self.show_toast(if delete_file {
                            "Canción eliminada del disco"
                        } else {
                            "Quitada de la biblioteca"
                        });
                    }
                    Err(e) => self.show_toast(format!("Error al eliminar: {e}")),
                }
                Task::none()
            }
            Message::OpenSongFolder(opt_id) => {
                self.popup = ActivePopup::None;
                let target = opt_id
                    .and_then(|id| self.all_songs.iter().find(|s| s.id == id))
                    .or(self.current_song.as_ref())
                    .and_then(|s| Path::new(&s.file_path).parent())
                    .filter(|p| p.exists())
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|| self.settings.download_dir.clone());
                platform::open_path(&target);
                Task::none()
            }
            Message::OpenArtistInLibrary(artist) => {
                self.lib_filter = artist;
                self.selected_genre = "Todos".to_string();
                self.rebuild_library_cache();
                self.page = Page::Library;
                Task::none()
            }

            // Explorar
            Message::LoadChart(kind, force) => {
                self.chart_loading.insert(kind.clone());
                self.chart_errors.remove(&kind);
                let k = kind.clone();
                Task::perform(
                    async move {
                        let res = tokio::task::spawn_blocking(move || deezer::fetch_deezer_chart(&k, force))
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()));
                        (kind, res)
                    },
                    |(k, r)| Message::ChartLoaded(k, r),
                )
            }
            Message::ChartLoaded(kind, res) => {
                self.chart_loading.remove(&kind);
                match res {
                    Ok(tracks) => {
                        self.charts.insert(kind, tracks);
                    }
                    Err(e) => {
                        self.chart_errors.insert(kind, e);
                    }
                }
                Task::none()
            }
            Message::LoadExploreGenre(label) => {
                self.explore_genre_label = label.clone();
                self.explore_genre_loading = true;
                self.explore_genre_error = None;
                let query = EXPLORE_GENRES
                    .iter()
                    .find(|(l, _)| *l == label)
                    .map(|(_, q)| (*q).to_string())
                    .unwrap_or_else(|| format!("{label} éxitos"));
                Task::perform(
                    async move {
                        let res = tokio::task::spawn_blocking(move || ytdlp::search_youtube(&query, 10))
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()));
                        (label, res)
                    },
                    |(l, r)| Message::ExploreGenreLoaded(l, r),
                )
            }
            Message::ExploreGenreLoaded(label, res) => {
                if label != self.explore_genre_label {
                    return Task::none();
                }
                self.explore_genre_loading = false;
                match res {
                    Ok(list) => self.explore_genre_results = list,
                    Err(e) => self.explore_genre_error = Some(e),
                }
                Task::none()
            }
            Message::ArtistTopLoaded(key, res) => {
                if key != self.artist_top_key {
                    return Task::none();
                }
                match res {
                    Ok(tracks) if !tracks.is_empty() => {
                        self.artist_top_loading = false;
                        self.artist_top_tracks = tracks;
                        Task::none()
                    }
                    _ => {
                        // Respaldo YouTube si Deezer no tiene este artista
                        let artist_name = key.strip_prefix("artist:").unwrap_or(&key).to_string();
                        let q = format!("{artist_name} canciones");
                        Task::perform(
                            async move {
                                let r = tokio::task::spawn_blocking(move || ytdlp::search_youtube(&q, 8))
                                    .await
                                    .unwrap_or_else(|e| Err(e.to_string()));
                                (key, r)
                            },
                            |(k, r)| Message::ArtistYtLoaded(k, r),
                        )
                    }
                }
            }
            Message::ArtistYtLoaded(key, res) => {
                if key != self.artist_top_key {
                    return Task::none();
                }
                self.artist_top_loading = false;
                match res {
                    Ok(list) => self.artist_yt_results = list,
                    Err(e) => self.artist_top_error = Some(e),
                }
                Task::none()
            }

            // Popups y diálogos
            Message::TogglePopup(p) => {
                if self.popup == p {
                    self.popup = ActivePopup::None;
                    Task::none()
                } else {
                    let load_devices = p == ActivePopup::AudioOutput;
                    self.popup = p;
                    if load_devices {
                        Task::perform(
                            async {
                                tokio::task::spawn_blocking(AudioEngine::list_output_devices)
                                    .await
                                    .unwrap_or_default()
                            },
                            Message::AudioDevicesLoaded,
                        )
                    } else {
                        Task::none()
                    }
                }
            }
            Message::AudioDevicesLoaded(devs) => {
                self.output_devices = devs;
                Task::none()
            }
            Message::ClosePopup => {
                self.popup = ActivePopup::None;
                Task::none()
            }
            Message::CloseDialog => {
                self.dialog = ActiveDialog::None;
                Task::none()
            }
            Message::SelectAudioDevice(id, name) => {
                self.popup = ActivePopup::None;
                self.settings.audio_device = id.clone();
                let _ = self.settings.save();
                self.player.set_preferred_device(id);
                self.show_toast(if name.is_empty() {
                    "Salida de audio: predeterminada del sistema".to_string()
                } else {
                    format!("Salida de audio: {}", truncate_str(&name, 40))
                });
                Task::none()
            }
            Message::SetSleepMinutes(opt) => {
                self.popup = ActivePopup::None;
                self.sleep_end_of_track = false;
                match opt {
                    Some(mins) => {
                        self.sleep_deadline = Some(Instant::now() + Duration::from_secs(mins * 60));
                        self.show_toast(format!("Pausa automática en {mins} min"));
                    }
                    None => {
                        self.sleep_deadline = None;
                        self.show_toast("Temporizador desactivado");
                    }
                }
                Task::none()
            }
            Message::SetSleepEndOfTrack => {
                self.popup = ActivePopup::None;
                self.sleep_deadline = None;
                self.sleep_end_of_track = true;
                self.show_toast("Se pausará al terminar esta canción");
                Task::none()
            }

            // Ajustes
            Message::SetSeasonTheme(key) => {
                self.settings.season_theme = key.clone();
                let _ = self.settings.save();
                self.season = Season::resolve(&key);
                self.show_toast(format!("Estación: {}", self.season.label()));
                Task::none()
            }
            Message::SetListenMode(mode) => {
                self.settings.listen_mode = mode.clone();
                let _ = self.settings.save();
                self.show_toast(if mode == "save" {
                    "Escuchar y guardar activado"
                } else {
                    "Modo solo en línea activado"
                });
                Task::none()
            }
            Message::SetAudioFormat(opt) => {
                self.settings.audio_format = opt.code().to_string();
                let _ = self.settings.save();
                Task::none()
            }
            Message::ToggleOrganizeByGenre => {
                self.settings.organize_by_genre = !self.settings.organize_by_genre;
                let _ = self.settings.save();
                Task::none()
            }
            Message::ToggleCleanFilenames => {
                self.settings.clean_filenames = !self.settings.clean_filenames;
                let _ = self.settings.save();
                Task::none()
            }
            Message::ToggleAutoNext => {
                self.settings.auto_next = !self.settings.auto_next;
                let _ = self.settings.save();
                Task::none()
            }
            Message::ToggleNotifications => {
                self.settings.notifications = !self.settings.notifications;
                let _ = self.settings.save();
                Task::none()
            }
            Message::ChooseDownloadDir => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Elegir carpeta de música")
                        .pick_folder()
                        .await
                        .map(|h| h.path().to_string_lossy().to_string())
                },
                Message::DownloadDirChosen,
            ),
            Message::DownloadDirChosen(opt) => {
                if let Some(dir) = opt {
                    self.settings.download_dir = dir;
                    let _ = self.settings.save();
                    self.show_toast("Carpeta de música actualizada");
                }
                Task::none()
            }
            Message::OpenDownloadDir => {
                platform::open_path(&self.settings.download_dir);
                Task::none()
            }
            Message::TriggerReorganize => {
                let settings = self.settings.clone();
                self.show_toast("Ordenando biblioteca…");
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            db::organize_and_classify_all_songs(&settings)
                        })
                        .await
                        .unwrap_or_else(|e| Err(e.to_string()))
                    },
                    Message::ReorganizeFinished,
                )
            }
            Message::ReorganizeFinished(res) => {
                match res {
                    Ok(moved) => {
                        self.refresh_songs();
                        self.dialog = ActiveDialog::Message {
                            title: "Biblioteca ordenada".to_string(),
                            body: format!(
                                "Se clasificaron tus canciones por género.\nArchivos movidos a su carpeta: {moved}"
                            ),
                            is_error: false,
                        };
                    }
                    Err(e) => {
                        self.dialog = ActiveDialog::Message {
                            title: "No se pudo ordenar".to_string(),
                            body: e,
                            is_error: true,
                        };
                    }
                }
                Task::none()
            }
            Message::ImportMusicFolder => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Elegir una carpeta con música para importar")
                        .pick_folder()
                        .await
                        .map(|h| h.path().to_string_lossy().to_string())
                },
                Message::ImportFolderChosen,
            ),
            Message::ImportFolderChosen(opt) => {
                if let Some(folder) = opt {
                    let settings = self.settings.clone();
                    self.show_toast("Importando música…");
                    return Task::perform(
                        async move {
                            tokio::task::spawn_blocking(move || {
                                db::import_folder(Path::new(&folder), &settings)
                            })
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()))
                        },
                        Message::ImportFinished,
                    );
                }
                Task::none()
            }
            Message::ImportFinished(res) => {
                match res {
                    Ok(imported) => {
                        self.refresh_songs();
                        self.dialog = ActiveDialog::Message {
                            title: "Importación completada".to_string(),
                            body: format!(
                                "Se importaron y clasificaron {}.",
                                plural(imported, "canción nueva", "canciones nuevas")
                            ),
                            is_error: false,
                        };
                    }
                    Err(e) => {
                        self.dialog = ActiveDialog::Message {
                            title: "Error al importar".to_string(),
                            body: e,
                            is_error: true,
                        };
                    }
                }
                Task::none()
            }
            Message::UpdateYtDlp => {
                self.updating_ytdlp = true;
                Task::perform(
                    async {
                        tokio::task::spawn_blocking(ytdlp::download_latest_ytdlp)
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()))
                    },
                    Message::YtDlpUpdated,
                )
            }
            Message::YtDlpUpdated(res) => {
                self.updating_ytdlp = false;
                match res {
                    Ok(ver) => {
                        let same = self.ytdlp_ver.as_deref() == Some(ver.as_str());
                        self.ytdlp_ver = Some(ver.clone());
                        self.dialog = ActiveDialog::Message {
                            title: if same {
                                "Ya estás al día".to_string()
                            } else {
                                "Motor actualizado".to_string()
                            },
                            body: if same {
                                format!("yt-dlp {ver} es la versión más reciente.")
                            } else {
                                format!("Se descargó yt-dlp {ver}. Ya está listo para usarse.")
                            },
                            is_error: false,
                        };
                    }
                    Err(e) => {
                        self.dialog = ActiveDialog::Message {
                            title: "No se pudo actualizar".to_string(),
                            body: format!("{e}\n\nRevisa tu conexión a internet."),
                            is_error: true,
                        };
                    }
                }
                Task::none()
            }
            Message::CheckMissingFiles => Task::perform(
                async {
                    tokio::task::spawn_blocking(db::find_missing_files)
                        .await
                        .unwrap_or_else(|e| Err(e.to_string()))
                },
                Message::MissingFilesChecked,
            ),
            Message::MissingFilesChecked(res) => {
                match res {
                    Ok(missing) if missing.is_empty() => {
                        self.dialog = ActiveDialog::Message {
                            title: "Todo en orden".to_string(),
                            body: "Todas las canciones de tu biblioteca tienen su archivo en el disco."
                                .to_string(),
                            is_error: false,
                        };
                    }
                    Ok(missing) => {
                        self.dialog = ActiveDialog::ConfirmMissing { missing };
                    }
                    Err(e) => self.show_toast(e),
                }
                Task::none()
            }
            Message::RemoveMissingFiles(ids) => {
                self.dialog = ActiveDialog::None;
                let count = ids.len();
                if db::delete_songs_by_ids(&ids).is_ok() {
                    self.refresh_songs();
                    self.show_toast(format!(
                        "Se quitaron {}",
                        plural(count, "canción", "canciones")
                    ));
                }
                Task::none()
            }
        }
    }

    fn dialog_open(&self) -> bool {
        !matches!(self.dialog, ActiveDialog::None)
    }

    pub fn view(&self) -> Element<'_, Message> {
        let p = self.palette();

        // Barra superior integrada dentro del panel principal (arrastrable + controles de ventana)
        let mut titlebar_row = row![].align_y(Alignment::Center).spacing(6);
        if self.page == Page::SongDetail {
            titlebar_row = titlebar_row.push(
                button(
                    row![
                        icon_svg(Icon::Prev, p.text, 14.0),
                        text("Volver").size(12).color(p.text)
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([5, 12])
                .style(theme::secondary_btn(p))
                .on_press(Message::SongPageBack),
            );
        }
        let drag_zone = mouse_area(
            container(Space::with_width(Length::Fill))
                .width(Length::Fill)
                .height(Length::Fixed(32.0)),
        )
        .on_press(Message::WindowDrag);

        titlebar_row = titlebar_row
            .push(drag_zone)
            .push(
                button(icon_svg(Icon::WinMin, p.muted, 16.0))
                    .width(Length::Fixed(34.0))
                    .height(Length::Fixed(28.0))
                    .style(theme::win_btn(p, false))
                    .on_press(Message::WindowMinimize),
            )
            .push(
                button(icon_svg(
                    if self.is_maximized {
                        Icon::WinRestore
                    } else {
                        Icon::WinMax
                    },
                    p.muted,
                    16.0,
                ))
                .width(Length::Fixed(34.0))
                .height(Length::Fixed(28.0))
                .style(theme::win_btn(p, false))
                .on_press(Message::WindowToggleMaximize),
            )
            .push(
                button(icon_svg(Icon::WinClose, p.muted, 16.0))
                    .width(Length::Fixed(34.0))
                    .height(Length::Fixed(28.0))
                    .style(theme::win_btn(p, true))
                    .on_press(Message::WindowClose),
            );

        let titlebar = container(titlebar_row)
            .padding([8, 14])
            .width(Length::Fill);

        let page_content: Element<'_, Message> = match self.page {
            Page::Home => pages::home::view(self),
            Page::Explore => pages::explore::view(self),
            Page::Library => pages::library::view(self),
            Page::Settings => pages::settings::view(self),
            Page::SongDetail => pages::song::view(self),
        };

        let main_panel = container(
            column![titlebar, container(page_content).height(Length::Fill).width(Length::Fill)]
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::panel_box(p));

        let top_area = row![pages::sidebar::view(self), main_panel]
            .spacing(10)
            .height(Length::Fill)
            .width(Length::Fill);

        let base_layout = container(
            column![top_area, pages::playerbar::view(self)]
                .spacing(6)
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .padding([10, 10])
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::root_bg(p));

        let mut layers: Vec<Element<'_, Message>> = vec![base_layout.into()];

        if let Some(popup_el) = pages::overlays::view_popup(self) {
            layers.push(popup_el);
        }
        if let Some(dialog_el) = pages::overlays::view_dialog(self) {
            layers.push(dialog_el);
        }
        if let Some((ref msg, _)) = self.toast {
            let toast_pill = container(
                container(text(msg.as_str()).size(13).color(p.bg))
                    .padding([10, 18])
                    .style(theme::toast_box(p)),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::End)
            .padding([0, 0]);
            layers.push(
                container(toast_pill)
                    .padding(iced::Padding {
                        top: 0.0,
                        right: 20.0,
                        bottom: 108.0,
                        left: 20.0,
                    })
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into(),
            );
        }

        stack(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

pub fn truncate_str(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let taken: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{taken}…")
    } else {
        taken
    }
}

pub fn data_dir_display() -> String {
    crate::config::format_display_path(&paths().data_dir.to_string_lossy())
}

pub fn toggle_switch<'a>(p: Palette, checked: bool, on_toggle: Message) -> Element<'a, Message> {
    let knob_color = if checked { p.on_accent } else { p.text };
    let knob = container(Space::new(18, 18)).style(move |_| container::Style {
        background: Some(iced::Background::Color(knob_color)),
        border: iced::Border {
            radius: iced::border::Radius::from(9.0),
            ..Default::default()
        },
        ..Default::default()
    });
    let track_inner = if checked {
        row![Space::with_width(Length::Fill), knob]
    } else {
        row![knob, Space::with_width(Length::Fill)]
    }
    .align_y(Alignment::Center);

    button(
        container(track_inner)
            .width(Length::Fixed(46.0))
            .height(Length::Fixed(26.0))
            .padding(4)
            .align_y(Alignment::Center),
    )
    .padding(0)
    .style(theme::toggle_btn(p, checked))
    .on_press(on_toggle)
    .into()
}

pub fn divider<'a>(p: Palette) -> Element<'a, Message> {
    container(Space::new(Length::Fill, 1))
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(theme::divider_box(p))
        .into()
}

pub fn section_header<'a>(
    p: Palette,
    title: &'a str,
    action: Option<(&'a str, Message)>,
) -> Element<'a, Message> {
    let mut r = row![text(title).size(19).color(p.text)].align_y(Alignment::Center);
    r = r.push(Space::with_width(Length::Fill));
    if let Some((label, msg)) = action {
        r = r.push(
            button(text(label).size(13))
                .padding([4, 6])
                .style(theme::ghost_btn(p))
                .on_press(msg),
        );
    }
    r.into()
}
