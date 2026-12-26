//! Puquichu — clasificador inteligente de géneros, normalización y utilidades de texto/archivos.

use chrono::{Local, NaiveDateTime};
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

pub const GENRES_LIST: &[&str] = &[
    "Reggaeton",
    "Urbano / Trap",
    "Pop",
    "Rock",
    "Electrónica",
    "Salsa / Tropical",
    "Andina / Folklore",
    "Regional / Cumbia",
    "Balada / Romántica",
    "Otros",
];

pub fn genre_colors(genre: &str) -> (&'static str, &'static str) {
    match genre {
        "Reggaeton" => ("#f97316", "#ea580c"),
        "Urbano / Trap" => ("#a855f7", "#7e22ce"),
        "Pop" => ("#ec4899", "#be185d"),
        "Rock" => ("#ef4444", "#b91c1c"),
        "Electrónica" => ("#06b6d4", "#0e7490"),
        "Salsa / Tropical" => ("#eab308", "#a16207"),
        "Andina / Folklore" => ("#c8743f", "#7a3b18"),
        "Regional / Cumbia" => ("#22c55e", "#15803d"),
        "Balada / Romántica" => ("#6366f1", "#4338ca"),
        _ => ("#10b981", "#047857"),
    }
}

const GENRE_KEYWORDS: &[(&str, &[&str])] = &[
    (
        "Andina / Folklore",
        &[
            "huayno", "huaino", "wayno", "huaylas", "huaylash", "sanjuanito", "morenada",
            "caporales", "saya caporal", "tinku", "diablada", "carnaval ayacuchano",
            "carnaval de", "yaravi", "yaraví", "muliza", "pumpin", "tunantada", "chonguinada",
            "andina", "andino", "folklore", "folclore", "zampoña", "charango", "quena",
            "kjarkas", "savia andina", "kalamarka", "bolivia manta", "los jaivas",
            "william luna", "max castro", "dina paucar", "dina páucar", "sonia morales",
            "pastorita huaracina", "flor pucarina", "amanda portales", "hermanos gaitan castro",
            "gaitán castro", "alborada", "manuelcha prado", "raul garcia zarate",
            "ranulfo fuentes", "chimbango", "yarita lizeth", "los hijos del sol",
            "sentimiento andino", "inti illimani", "illapu",
        ],
    ),
    (
        "Reggaeton",
        &[
            "reggaeton", "regeton", "perreo", "dembow", "daddy yankee", "bad bunny",
            "myke towers", "karol g", "feid", "ferxxo", "ozuna", "j balvin", "maluma",
            "rauw alejandro", "nicky jam", "wisin", "yandel", "don omar", "plan b",
            "chencho", "arcangel", "farruko", "sech", "ryan castro", "blessd", "jhayco",
            "jhay cortez", "zion", "lennox", "tegom", "tego calderon", "anuel",
            "young miko", "quevedo", "cris mj", "mora", "dalex", "justin quiles",
        ],
    ),
    (
        "Urbano / Trap",
        &[
            "trap", "hip hop", "rap", "drill", "freestyle", "bizarrap", "bzrp", "duki",
            "eladio carrion", "bryant myers", "almighty", "cazzu", "khea", "trueno", "wos",
            "Paulo Londra", "ele a el dominio", "eminem", "drake", "travis scott",
            "kendrick lamar", "50 cent", "snoop dogg",
        ],
    ),
    (
        "Rock",
        &[
            "rock", "metal", "punk", "grunge", "indie rock", "alternative", "queen",
            "bohemian rhapsody", "nirvana", "metallica", "guns n' roses", "ac/dc",
            "linkin park", "red hot chili", "coldplay", "soda stereo", "cerati", "caifanes",
            "mana", "heroes del silencio", "enanitos verdes", "rolling stones", "beatles",
            "pink floyd", "led zeppelin", "oasis",
        ],
    ),
    (
        "Electrónica",
        &[
            "electronic", "edm", "house", "techno", "trance", "dubstep", "remix", "tiesto",
            "david guetta", "calvin harris", "avicii", "martin garrix", "skrillex",
            "marshmello", "alan walker", "daft punk", "kygo", "alok",
        ],
    ),
    (
        "Salsa / Tropical",
        &[
            "salsa", "bachata", "merengue", "tropical", "romeo santos", "aventura",
            "marc anthony", "hector lavoe", "willie colon", "gilberto santa rosa",
            "grupo niche", "joe arroyo", "juan luis guerra", "prince royce", "eddie santiago",
        ],
    ),
    (
        "Regional / Cumbia",
        &[
            "cumbia", "regional", "banda", "corrido", "norteño", "ranchera", "mariachi",
            "vallenato", "peso pluma", "christian nodal", "grupo frontera", "carin leon",
            "fuerza regida", "natanael cano", "los angeles azules", "carlos vives",
        ],
    ),
    (
        "Balada / Romántica",
        &[
            "balada", "bolero", "romantica", "luis miguel", "ricardo arjona", "chayanne",
            "camila", "sin bandera", "reik", "jesse & joy", "pablo alboran",
            "alejandro sanz", "sebastian yatra", "morat", "adele", "ed sheeran",
        ],
    ),
    (
        "Pop",
        &[
            "pop", "shakira", "michael jackson", "dua lipa", "the weeknd", "bruno mars",
            "taylor swift", "ariana grande", "lady gaga", "justin bieber", "katy perry",
            "rihanna", "rosalia", "aitana", "tini", "camilo", "kali uchis",
        ],
    ),
];

/// Minúsculas sin tildes para búsquedas y clasificación de géneros.
pub fn norm_text(text: &str) -> String {
    text.to_lowercase()
        .nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect()
}

fn genre_patterns() -> &'static Vec<(&'static str, Regex)> {
    static PATTERNS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        GENRE_KEYWORDS
            .iter()
            .map(|(genre, kws)| {
                let parts: Vec<String> = kws
                    .iter()
                    .map(|k| k.trim())
                    .filter(|k| !k.is_empty())
                    .map(|k| regex::escape(&norm_text(k)))
                    .collect();
                let pat = format!(r"\b(?:{})\b", parts.join("|"));
                (*genre, Regex::new(&pat).expect("valid genre regex"))
            })
            .collect()
    })
}

pub fn detect_genre(
    title: &str,
    artist: &str,
    tags: &[String],
    categories: &[String],
) -> String {
    let mut parts = Vec::with_capacity(2 + tags.len() + categories.len());
    parts.push(title);
    parts.push(artist);
    for t in tags {
        parts.push(t.as_str());
    }
    for c in categories {
        parts.push(c.as_str());
    }
    let haystack = norm_text(&parts.join(" "));
    for (genre, re) in genre_patterns() {
        if re.is_match(&haystack) {
            return (*genre).to_string();
        }
    }
    "Otros".to_string()
}

pub fn extract_artist_from_title(title: &str, fallback: &str) -> String {
    for sep in [" - ", " | ", " – "] {
        if let Some((left, _)) = title.split_once(sep) {
            let trimmed = left.trim();
            let char_count = trimmed.chars().count();
            if char_count > 1 && char_count < 40 {
                return title_case(trimmed);
            }
        }
    }
    fallback.to_string()
}

fn title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut new_word = true;
    for c in s.chars() {
        if c.is_alphanumeric() {
            if new_word {
                for u in c.to_uppercase() {
                    out.push(u);
                }
                new_word = false;
            } else {
                for l in c.to_lowercase() {
                    out.push(l);
                }
            }
        } else {
            out.push(c);
            new_word = true;
        }
    }
    out
}

pub fn safe_id(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(80)
        .collect();
    if cleaned.is_empty() {
        "sin_id".to_string()
    } else {
        cleaned
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let filtered: String = name
        .chars()
        .filter(|c| !matches!(c, '\\' | '/' | '*' | '?' | ':' | '"' | '<' | '>' | '|'))
        .collect();
    let collapsed = filtered.split_whitespace().collect::<Vec<_>>().join(" ");
    let truncated: String = collapsed.chars().take(110).collect();
    if truncated.is_empty() {
        "Cancion_Local".to_string()
    } else {
        truncated
    }
}

pub fn genre_folder(genre: &str) -> String {
    let g = if genre.is_empty() { "Otros" } else { genre };
    sanitize_filename(&g.replace('/', "-"))
}

pub fn remove_empty_dirs(base: &Path) {
    let mut dirs = Vec::new();
    collect_dirs(base, base, &mut dirs);
    dirs.sort_by(|a, b| b.components().count().cmp(&a.components().count()));
    for d in dirs {
        let _ = fs::remove_dir(d);
    }
}

fn collect_dirs(base: &Path, current: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(current) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Ok(rel) = p.strip_prefix(base) {
                let is_hidden = rel
                    .components()
                    .any(|c| c.as_os_str().to_string_lossy().starts_with('.'));
                if !is_hidden {
                    collect_dirs(base, &p, out);
                    out.push(p);
                }
            }
        }
    }
}

/// Título limpio solo para mostrar (no modifica la base de datos).
pub fn display_title(title: &str, artist: &str) -> String {
    static NOISE: OnceLock<Regex> = OnceLock::new();
    let re = NOISE.get_or_init(|| {
        Regex::new(r"(?i)\s*[\(\[][^\)\]]*(official|oficial|video|audio|lyric|letra|visualizer|hd|4k|remaster)[^\)\]]*[\)\]]")
            .expect("valid title noise regex")
    });
    let mut t = re.replace_all(title, "").trim().to_string();
    for sep in [" - ", " | ", " – "] {
        if let Some((left, right)) = t.split_once(sep) {
            if !artist.is_empty()
                && left.trim().to_lowercase() == artist.trim().to_lowercase()
                && !right.trim().is_empty()
            {
                t = right.trim().to_string();
            }
            break;
        }
    }
    if t.is_empty() {
        title.to_string()
    } else {
        t
    }
}

pub fn fmt_seconds(sec: i64) -> String {
    if sec <= 0 {
        return "—".to_string();
    }
    let h = sec / 3600;
    let m = (sec % 3600) / 60;
    let s = sec % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn fmt_ms(ms: u64) -> String {
    let s = ms / 1000;
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let rem = s % 60;
    if h > 0 {
        format!("{h}:{m:02}:{rem:02}")
    } else {
        format!("{m}:{rem:02}")
    }
}

pub fn fmt_views(n: u64) -> String {
    if n >= 1_000_000_000 {
        format!("{:.1} mil M vistas", n as f64 / 1e9).replace(".0 ", " ")
    } else if n >= 1_000_000 {
        format!("{:.1} M vistas", n as f64 / 1e6).replace(".0 ", " ")
    } else if n >= 1_000 {
        format!("{} mil vistas", n / 1_000)
    } else if n > 0 {
        format!("{n} vistas")
    } else {
        String::new()
    }
}

pub fn humanize_dt(value: &str) -> String {
    if value.is_empty() {
        return "—".to_string();
    }
    let slice: String = value.chars().take(19).collect();
    let Ok(dt) = NaiveDateTime::parse_from_str(&slice, "%Y-%m-%d %H:%M:%S") else {
        return value.to_string();
    };
    let now = Local::now().naive_local();
    let secs = (now - dt).num_seconds();
    if secs < 90 {
        "Ahora mismo".to_string()
    } else if secs < 3600 {
        format!("Hace {} min", secs / 60)
    } else if secs < 86400 {
        format!("Hace {} h", secs / 3600)
    } else if secs < 172_800 {
        "Ayer".to_string()
    } else if secs < 7 * 86400 {
        format!("Hace {} días", secs / 86400)
    } else {
        dt.format("%d/%m/%Y").to_string()
    }
}

pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_genre_detection_word_boundaries() {
        assert_eq!(detect_genre("Los Kjarkas - Llorando se fue", "", &[], &[]), "Andina / Folklore");
        assert_eq!(detect_genre("Bad Bunny - Amorfoda", "", &[], &[]), "Reggaeton");
        // Evitar falsos positivos: semana != mana, terapia != rap, cosecha != sech
        assert_eq!(detect_genre("La semana de la terapia y cosecha", "Grupo Nuevo", &[], &[]), "Otros");
    }

    #[test]
    fn test_display_title() {
        assert_eq!(
            display_title("Oasis - Stop Crying Your Heart Out (Official Video)", "Oasis"),
            "Stop Crying Your Heart Out"
        );
    }

    #[test]
    fn test_sanitize_and_folder() {
        assert_eq!(genre_folder("Urbano / Trap"), "Urbano - Trap");
        assert_eq!(sanitize_filename("a/b:c*d?"), "abcd");
    }
}
