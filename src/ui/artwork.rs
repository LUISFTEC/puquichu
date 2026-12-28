//! Caché LRU acotada por bytes de carátulas y extracción de color dominante (máxima velocidad y baja RAM).

use crate::genre::genre_colors;
use crate::ui::icons::{icon_svg, Icon};
use crate::ui::theme::{darken, hex};
use iced::border::Radius;
use iced::gradient;
use iced::widget::{container, image as img_widget};
use iced::{Alignment, Background, Border, Color, Element, Length, Radians};
use image::imageops::FilterType;
use image::{ImageReader, RgbaImage};
use lru::LruCache;
use std::num::NonZeroUsize;
use std::sync::{Mutex, OnceLock};

/// Presupuesto estricto de RAM para miniaturas decodificadas (12 MB máx., hasta 320 entradas).
/// Soporta Explorar completo (100+ tarjetas) y cientos de filas de Biblioteca sin thrashing ni fugas de RAM.
const MAX_ART_CACHE_BYTES: usize = 12 * 1024 * 1024;
const MAX_ART_CACHE_ENTRIES: usize = 320;

#[derive(Hash, PartialEq, Eq, Clone)]
struct ArtKey {
    path: String,
    w: u32,
    h: u32,
    radius: u32,
}

struct CachedArt {
    handle: Option<img_widget::Handle>,
    bytes: usize,
}

struct ArtBudgetCache {
    lru: LruCache<ArtKey, CachedArt>,
    total_bytes: usize,
}

impl ArtBudgetCache {
    fn new() -> Self {
        Self {
            lru: LruCache::new(NonZeroUsize::new(MAX_ART_CACHE_ENTRIES).unwrap()),
            total_bytes: 0,
        }
    }

    fn get(&mut self, key: &ArtKey) -> Option<Option<img_widget::Handle>> {
        self.lru.get(key).map(|entry| entry.handle.clone())
    }

    fn put(&mut self, key: ArtKey, handle: Option<img_widget::Handle>, bytes: usize) {
        if let Some(old) = self.lru.put(key, CachedArt { handle, bytes }) {
            self.total_bytes = self.total_bytes.saturating_sub(old.bytes);
        }
        self.total_bytes += bytes;
        while self.total_bytes > MAX_ART_CACHE_BYTES && self.lru.len() > 1 {
            if let Some((_, evicted)) = self.lru.pop_lru() {
                self.total_bytes = self.total_bytes.saturating_sub(evicted.bytes);
            } else {
                break;
            }
        }
    }
}

fn art_cache() -> &'static Mutex<ArtBudgetCache> {
    static CACHE: OnceLock<Mutex<ArtBudgetCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(ArtBudgetCache::new()))
}

fn color_cache() -> &'static Mutex<LruCache<String, Option<Color>>> {
    static CACHE: OnceLock<Mutex<LruCache<String, Option<Color>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(LruCache::new(NonZeroUsize::new(256).unwrap())))
}

/// Abre una imagen detectando su formato real por cabecera (maneja WebP guardado como .jpg).
pub(crate) fn open_image_any_format(path: &str) -> Option<image::DynamicImage> {
    ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()
}

/// Carga, recorta centrado y redondea una carátula al tamaño exacto pedido.
pub fn load_rounded_handle(
    thumb_path: &str,
    w: u32,
    h: u32,
    radius: u32,
) -> Option<img_widget::Handle> {
    if thumb_path.is_empty() {
        return None;
    }
    let key = ArtKey {
        path: thumb_path.to_string(),
        w,
        h,
        radius,
    };
    // Consultar caché ANTES de tocar el disco (0 syscalls stat() en cache hit)
    if let Ok(mut cache) = art_cache().lock() {
        if let Some(cached) = cache.get(&key) {
            return cached;
        }
    }

    let handle = build_rounded_rgba(thumb_path, w, h, radius);
    let bytes = if handle.is_some() {
        (w as usize) * (h as usize) * 4
    } else {
        0
    };
    if let Ok(mut cache) = art_cache().lock() {
        cache.put(key, handle.clone(), bytes);
    }
    handle
}

fn build_rounded_rgba(path: &str, tw: u32, th: u32, radius: u32) -> Option<img_widget::Handle> {
    let img = open_image_any_format(path)?;
    let mut rgba = img
        .resize_to_fill(tw, th, FilterType::Triangle)
        .to_rgba8();

    // Aprovechar la imagen ya decodificada para poblar el caché de color dominante sin abrirla dos veces
    if let Ok(mut cc) = color_cache().lock() {
        if !cc.contains(path) {
            cc.put(path.to_string(), extract_dominant_from_rgba(&rgba));
        }
    }

    if radius > 0 {
        round_corners_fast(&mut rgba, radius);
    }

    Some(img_widget::Handle::from_rgba(tw, th, rgba.into_raw()))
}

/// Redondea únicamente las 4 esquinas (r x r) con simetría en vez de recorrer toda la imagen.
fn round_corners_fast(rgba: &mut RgbaImage, radius: u32) {
    let (tw, th) = rgba.dimensions();
    let r_u32 = radius.min(tw / 2).min(th / 2);
    if r_u32 == 0 {
        return;
    }
    let r = r_u32 as f32;
    let limit = (r_u32 + 1).min(tw / 2).min(th / 2);

    for dy in 0..limit {
        let fy = r - (dy as f32 + 0.5);
        if fy <= 0.0 {
            continue;
        }
        let fy2 = fy * fy;
        for dx in 0..limit {
            let fx = r - (dx as f32 + 0.5);
            if fx <= 0.0 {
                continue;
            }
            let dist = (fx * fx + fy2).sqrt();
            if dist <= r - 0.5 {
                continue;
            }
            let cov = if dist > r + 0.5 {
                0.0
            } else {
                (r + 0.5 - dist).clamp(0.0, 1.0)
            };
            let coords = [
                (dx, dy),
                (tw - 1 - dx, dy),
                (dx, th - 1 - dy),
                (tw - 1 - dx, th - 1 - dy),
            ];
            for (x, y) in coords {
                let p = rgba.get_pixel_mut(x, y);
                p[3] = if cov == 0.0 {
                    0
                } else {
                    ((p[3] as f32) * cov) as u8
                };
            }
        }
    }
}

/// Widget de carátula cuadrada: foto recortada con esquinas redondeadas o degradado del género.
pub fn artwork_box<'a, M: 'a>(
    thumb_path: &str,
    genre: &str,
    size: u32,
    radius: u32,
) -> Element<'a, M> {
    if let Some(handle) = load_rounded_handle(thumb_path, size, size, radius) {
        return img_widget(handle)
            .width(Length::Fixed(size as f32))
            .height(Length::Fixed(size as f32))
            .into();
    }
    let (c1_hex, c2_hex) = genre_colors(genre);
    let c1 = hex(c1_hex);
    let c2 = darken(hex(c2_hex), 0.7);
    let icon_sz = ((size as f32) * 0.34).max(12.0);
    container(icon_svg(Icon::Music, Color::from_rgba(1.0, 1.0, 1.0, 0.9), icon_sz))
        .width(Length::Fixed(size as f32))
        .height(Length::Fixed(size as f32))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| {
            let grad = gradient::Linear::new(Radians(std::f32::consts::FRAC_PI_4 * 3.0))
                .add_stop(0.0, c1)
                .add_stop(1.0, c2);
            container::Style {
                background: Some(Background::Gradient(grad.into())),
                border: Border {
                    radius: Radius::from(radius as f32),
                    ..Default::default()
                },
                ..Default::default()
            }
        })
        .into()
}

/// Miniatura 16:9 redondeada para filas de resultados de YouTube.
pub fn wide_thumb_box<'a, M: 'a>(
    thumb_path: &str,
    w: u32,
    h: u32,
    radius: u32,
    fallback_bg: Color,
) -> Element<'a, M> {
    if let Some(handle) = load_rounded_handle(thumb_path, w, h, radius) {
        return img_widget(handle)
            .width(Length::Fixed(w as f32))
            .height(Length::Fixed(h as f32))
            .into();
    }
    container(icon_svg(Icon::Music, Color::from_rgba(1.0, 1.0, 1.0, 0.45), 22.0))
        .width(Length::Fixed(w as f32))
        .height(Length::Fixed(h as f32))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(fallback_bg)),
            border: Border {
                radius: Radius::from(radius as f32),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

/// Color dominante de la carátula en HSV (reutiliza el caché poblado al cargar la miniatura).
pub fn dominant_color(thumb_path: &str, genre: &str) -> Color {
    let fallback = hex(genre_colors(genre).0);
    if thumb_path.is_empty() {
        return fallback;
    }
    if let Ok(mut cache) = color_cache().lock() {
        if let Some(cached) = cache.get(thumb_path) {
            return cached.unwrap_or(fallback);
        }
    }

    let extracted = open_image_any_format(thumb_path).and_then(|img| {
        let small = img.resize_exact(12, 12, FilterType::Nearest).to_rgba8();
        extract_dominant_from_rgba(&small)
    });

    if let Ok(mut cache) = color_cache().lock() {
        cache.put(thumb_path.to_string(), extracted);
    }
    extracted.unwrap_or(fallback)
}

fn extract_dominant_from_rgba(rgba: &RgbaImage) -> Option<Color> {
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let step_x = (w / 12).max(1);
    let step_y = (h / 12).max(1);
    let (mut rr, mut gg, mut bb, mut ww) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
    let mut y = 0;
    while y < h {
        let mut x = 0;
        while x < w {
            let px = rgba.get_pixel(x, y);
            let r = px[0] as f32 / 255.0;
            let g = px[1] as f32 / 255.0;
            let b = px[2] as f32 / 255.0;
            let (_, s, v) = rgb_to_hsv(r, g, b);
            let weight = 0.05 + (s * v) * (s * v);
            rr += r * weight;
            gg += g * weight;
            bb += b * weight;
            ww += weight;
            x += step_x;
        }
        y += step_y;
    }
    if ww > 0.0 {
        let (h_c, s, v) = rgb_to_hsv(rr / ww, gg / ww, bb / ww);
        let s2 = (s * 1.15 + 0.05).min(1.0);
        let v2 = v.clamp(0.42, 0.72);
        let (r, g, b) = hsv_to_rgb(h_c, s2, v2);
        Some(Color::from_rgb(r, g, b))
    } else {
        None
    }
}

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let s = if max == 0.0 { 0.0 } else { d / max };
    let h = if d == 0.0 {
        0.0
    } else if (max - r).abs() < f32::EPSILON {
        ((g - b) / d).rem_euclid(6.0) / 6.0
    } else if (max - g).abs() < f32::EPSILON {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    (h, s, max)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h6 = (h.rem_euclid(1.0)) * 6.0;
    let i = h6.floor() as i32;
    let f = h6 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_webp_with_jpg_extension_decodes() {
        // Verifica que una imagen WebP guardada con extensión .jpg decodifica correctamente
        let tmp = std::env::temp_dir().join("puquichu_test_webp_as_jpg.jpg");
        let img = image::RgbaImage::from_pixel(32, 32, image::Rgba([40, 180, 90, 255]));
        img.save_with_format(&tmp, image::ImageFormat::WebP)
            .expect("save webp");
        let decoded = open_image_any_format(&tmp.to_string_lossy());
        let _ = std::fs::remove_file(&tmp);
        assert!(decoded.is_some(), "WebP con extensión .jpg debe decodificar");
        assert!(Path::new("").as_os_str().is_empty());
    }

    #[test]
    fn test_art_budget_evicts_over_limit() {
        let mut cache = ArtBudgetCache::new();
        for i in 0..10 {
            cache.put(
                ArtKey {
                    path: format!("img_{i}"),
                    w: 100,
                    h: 100,
                    radius: 8,
                },
                None,
                3 * 1024 * 1024,
            );
        }
        assert!(cache.total_bytes <= MAX_ART_CACHE_BYTES);
    }
}
