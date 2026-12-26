//! Caché LRU acotada de carátulas y extracción de color dominante (bajo consumo de RAM).

use crate::genre::genre_colors;
use crate::ui::icons::{icon_svg, Icon};
use crate::ui::theme::{darken, hex};
use iced::border::Radius;
use iced::gradient;
use iced::widget::{container, image as img_widget};
use iced::{Alignment, Background, Border, Color, Element, Length, Radians};
use image::imageops::FilterType;
use lru::LruCache;
use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

#[derive(Hash, PartialEq, Eq, Clone)]
struct ArtKey {
    path: String,
    w: u32,
    h: u32,
    radius: u32,
}

fn art_cache() -> &'static Mutex<LruCache<ArtKey, Option<img_widget::Handle>>> {
    static CACHE: OnceLock<Mutex<LruCache<ArtKey, Option<img_widget::Handle>>>> = OnceLock::new();
    // Límite estricto de 64 miniaturas redimensionadas al tamaño real -> ~3-6 MB máximo
    CACHE.get_or_init(|| Mutex::new(LruCache::new(NonZeroUsize::new(64).unwrap())))
}

fn color_cache() -> &'static Mutex<LruCache<(String, String), Color>> {
    static CACHE: OnceLock<Mutex<LruCache<(String, String), Color>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(LruCache::new(NonZeroUsize::new(128).unwrap())))
}

/// Carga, recorta centrado y redondea una carátula al tamaño exacto pedido.
pub fn load_rounded_handle(
    thumb_path: &str,
    w: u32,
    h: u32,
    radius: u32,
) -> Option<img_widget::Handle> {
    if thumb_path.is_empty() || !Path::new(thumb_path).exists() {
        return None;
    }
    let key = ArtKey {
        path: thumb_path.to_string(),
        w,
        h,
        radius,
    };
    if let Ok(mut cache) = art_cache().lock() {
        if let Some(cached) = cache.get(&key) {
            return cached.clone();
        }
    }

    let handle = build_rounded_rgba(thumb_path, w, h, radius);
    if let Ok(mut cache) = art_cache().lock() {
        cache.put(key, handle.clone());
    }
    handle
}

fn build_rounded_rgba(path: &str, tw: u32, th: u32, radius: u32) -> Option<img_widget::Handle> {
    let img = image::open(path).ok()?;
    let mut rgba = img
        .resize_to_fill(tw, th, FilterType::Triangle)
        .to_rgba8();

    if radius > 0 {
        let r = radius.min(tw / 2).min(th / 2) as f32;
        let wf = tw as f32;
        let hf = th as f32;
        for y in 0..th {
            for x in 0..tw {
                let fx = x as f32 + 0.5;
                let fy = y as f32 + 0.5;
                let dx = if fx < r {
                    r - fx
                } else if fx > wf - r {
                    fx - (wf - r)
                } else {
                    0.0
                };
                let dy = if fy < r {
                    r - fy
                } else if fy > hf - r {
                    fy - (hf - r)
                } else {
                    0.0
                };
                if dx > 0.0 && dy > 0.0 {
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist > r + 0.5 {
                        rgba.get_pixel_mut(x, y)[3] = 0;
                    } else if dist > r - 0.5 {
                        let cov = (r + 0.5 - dist).clamp(0.0, 1.0);
                        let p = rgba.get_pixel_mut(x, y);
                        p[3] = ((p[3] as f32) * cov) as u8;
                    }
                }
            }
        }
    }

    Some(img_widget::Handle::from_rgba(tw, th, rgba.into_raw()))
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

/// Color dominante de la carátula en HSV (mismo algoritmo ponderado que theme.py).
pub fn dominant_color(thumb_path: &str, genre: &str) -> Color {
    let key = (thumb_path.to_string(), genre.to_string());
    if let Ok(mut cache) = color_cache().lock() {
        if let Some(c) = cache.get(&key) {
            return *c;
        }
    }

    let fallback = hex(genre_colors(genre).0);
    let mut color = fallback;

    if !thumb_path.is_empty() && Path::new(thumb_path).exists() {
        if let Ok(img) = image::open(thumb_path) {
            let small = img.resize_exact(12, 12, FilterType::Nearest).to_rgb8();
            let (mut rr, mut gg, mut bb, mut ww) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
            for px in small.pixels() {
                let r = px[0] as f32 / 255.0;
                let g = px[1] as f32 / 255.0;
                let b = px[2] as f32 / 255.0;
                let (_, s, v) = rgb_to_hsv(r, g, b);
                let weight = 0.05 + (s * v) * (s * v);
                rr += r * weight;
                gg += g * weight;
                bb += b * weight;
                ww += weight;
            }
            if ww > 0.0 {
                let (h, s, v) = rgb_to_hsv(rr / ww, gg / ww, bb / ww);
                let s2 = (s * 1.15 + 0.05).min(1.0);
                let v2 = v.clamp(0.42, 0.72);
                let (r, g, b) = hsv_to_rgb(h, s2, v2);
                color = Color::from_rgb(r, g, b);
            }
        }
    }

    if let Ok(mut cache) = color_cache().lock() {
        cache.put(key, color);
    }
    color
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
