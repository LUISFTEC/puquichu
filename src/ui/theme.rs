//! Puquichu — sistema de diseño: paletas Puquy (lluvias/verde) e Ichu (seca/dorado) y estilos iced.

use chrono::{Datelike, Local};
use iced::border::Radius;
use iced::gradient;
use iced::widget::{button, container, pick_list, scrollable, slider, text_input};
use iced::{Background, Border, Color, Radians, Shadow, Theme, Vector};

pub const GREEN_PUQUY: Color = Color::from_rgb(0x86 as f32 / 255.0, 0xcf as f32 / 255.0, 0x4a as f32 / 255.0);
pub const GOLD_ICHU: Color = Color::from_rgb(0xd8 as f32 / 255.0, 0xad as f32 / 255.0, 0x55 as f32 / 255.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    Puquy,
    Ichu,
}

impl Season {
    pub fn from_month(month: u32) -> Self {
        if matches!(month, 12 | 1 | 2 | 3 | 4) {
            Self::Puquy
        } else {
            Self::Ichu
        }
    }

    pub fn resolve(setting: &str) -> Self {
        match setting {
            "puquy" => Self::Puquy,
            "ichu" => Self::Ichu,
            _ => Self::from_month(Local::now().month()),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Puquy => "Puquy · temporada de lluvias",
            Self::Ichu => "Ichu · temporada seca",
        }
    }

    pub fn palette(self) -> Palette {
        let base = Palette {
            bg: hex("#080907"),
            panel: hex("#10120e"),
            panel_alt: hex("#151812"),
            elev: hex("#1c2018"),
            hover: hex("#252a20"),
            border: hex("#272c22"),
            border_hover: hex("#3a4032"),
            text: hex("#f2f1e9"),
            muted: hex("#a8a999"),
            dim: hex("#727464"),
            danger: hex("#e5534b"),
            green: GREEN_PUQUY,
            gold: GOLD_ICHU,
            accent: GREEN_PUQUY,
            accent_hover: hex("#9cdc66"),
            accent_press: hex("#6fb236"),
            accent_hi: hex("#b8ec85"),
            accent_mid: hex("#3c6524"),
            accent_lo: hex("#1c3011"),
            on_accent: hex("#0b1706"),
        };
        match self {
            Self::Puquy => base,
            Self::Ichu => Palette {
                accent: GOLD_ICHU,
                accent_hover: hex("#e5c075"),
                accent_press: hex("#bf963f"),
                accent_hi: hex("#f2d796"),
                accent_mid: hex("#6b5326"),
                accent_lo: hex("#33270f"),
                on_accent: hex("#1c1406"),
                ..base
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub panel: Color,
    pub panel_alt: Color,
    pub elev: Color,
    pub hover: Color,
    pub border: Color,
    pub border_hover: Color,
    pub text: Color,
    pub muted: Color,
    pub dim: Color,
    pub danger: Color,
    pub green: Color,
    pub gold: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_press: Color,
    pub accent_hi: Color,
    pub accent_mid: Color,
    pub accent_lo: Color,
    pub on_accent: Color,
}

pub const fn hex(s: &str) -> Color {
    let bytes = s.as_bytes();
    let off = if bytes.len() > 0 && bytes[0] == b'#' { 1 } else { 0 };
    let r = parse_hex_byte(bytes[off], bytes[off + 1]);
    let g = parse_hex_byte(bytes[off + 2], bytes[off + 3]);
    let b = parse_hex_byte(bytes[off + 4], bytes[off + 5]);
    Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

const fn hex_nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0,
    }
}

const fn parse_hex_byte(hi: u8, lo: u8) -> u8 {
    (hex_nibble(hi) << 4) | hex_nibble(lo)
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

pub fn lighten(c: Color, factor: f32) -> Color {
    Color {
        r: (c.r * factor).min(1.0),
        g: (c.g * factor).min(1.0),
        b: (c.b * factor).min(1.0),
        a: c.a,
    }
}

pub fn darken(c: Color, factor: f32) -> Color {
    Color {
        r: (c.r * factor).clamp(0.0, 1.0),
        g: (c.g * factor).clamp(0.0, 1.0),
        b: (c.b * factor).clamp(0.0, 1.0),
        a: c.a,
    }
}

pub fn app_theme(p: Palette) -> Theme {
    Theme::custom(
        "Puquichu".to_string(),
        iced::theme::Palette {
            background: p.bg,
            text: p.text,
            primary: p.accent,
            success: p.green,
            danger: p.danger,
        },
    )
}

// =========================================================================
// CONTENEDORES
// =========================================================================

pub fn root_bg(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.bg)),
        text_color: Some(p.text),
        ..Default::default()
    }
}

pub fn panel_box(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel)),
        border: Border {
            radius: Radius::from(16.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn card_box(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel_alt)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: Radius::from(16.0),
        },
        ..Default::default()
    }
}

pub fn results_panel_box(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel_alt)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: Radius::from(18.0),
        },
        ..Default::default()
    }
}

pub fn status_banner_box(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.accent_lo)),
        border: Border {
            color: p.accent_mid,
            width: 1.0,
            radius: Radius::from(14.0),
        },
        ..Default::default()
    }
}

pub fn icon_tile_box(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.accent_lo)),
        border: Border {
            radius: Radius::from(10.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn divider_box(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.border)),
        ..Default::default()
    }
}

pub fn glass_badge_box() -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.14))),
        text_color: Some(Color::WHITE),
        border: Border {
            radius: Radius::from(11.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn genre_pill_box(genre_hex: &'static str) -> impl Fn(&Theme) -> container::Style {
    let base = hex(genre_hex);
    move |_| container::Style {
        background: Some(Background::Color(with_alpha(base, 0.18))),
        text_color: Some(lighten(base, 1.35)),
        border: Border {
            radius: Radius::from(12.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn kbd_box(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.elev)),
        text_color: Some(p.text),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: Radius::from(6.0),
        },
        ..Default::default()
    }
}

pub fn hero_card_box(p: Palette, dominant: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let base = p.panel_alt;
        let mid = Color::from_rgb(
            (dominant.r + base.r * 2.0) / 3.0,
            (dominant.g + base.g * 2.0) / 3.0,
            (dominant.b + base.b * 2.0) / 3.0,
        );
        let grad = gradient::Linear::new(Radians(std::f32::consts::FRAC_PI_4 * 3.0))
            .add_stop(0.0, dominant)
            .add_stop(0.55, mid)
            .add_stop(1.0, base);
        container::Style {
            background: Some(Background::Gradient(grad.into())),
            border: Border {
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.09),
                width: 1.0,
                radius: Radius::from(20.0),
            },
            ..Default::default()
        }
    }
}

pub fn toast_box(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.text)),
        text_color: Some(p.bg),
        border: Border {
            radius: Radius::from(18.0),
            ..Default::default()
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 18.0,
        },
        ..Default::default()
    }
}

pub fn dialog_backdrop() -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.62))),
        ..Default::default()
    }
}

pub fn dialog_card(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel_alt)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: Radius::from(16.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.65),
            offset: Vector::new(0.0, 12.0),
            blur_radius: 32.0,
        },
        ..Default::default()
    }
}

pub fn popup_card(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.elev)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: Radius::from(12.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.55),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        ..Default::default()
    }
}

pub fn progress_track() -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.12))),
        border: Border {
            radius: Radius::from(2.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn progress_fill(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.accent)),
        border: Border {
            radius: Radius::from(2.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

// =========================================================================
// BOTONES
// =========================================================================

pub fn primary_btn(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered => p.accent_hover,
            button::Status::Pressed => p.accent_press,
            button::Status::Disabled => p.accent_lo,
            button::Status::Active => p.accent,
        };
        let fg = match status {
            button::Status::Disabled => p.muted,
            _ => p.on_accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                radius: Radius::from(17.0),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn secondary_btn(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, border_c) = match status {
            button::Status::Hovered | button::Status::Pressed => (p.hover, p.border_hover),
            _ => (p.elev, p.border),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if status == button::Status::Disabled {
                p.dim
            } else {
                p.text
            },
            border: Border {
                color: border_c,
                width: 1.0,
                radius: Radius::from(15.0),
            },
            ..Default::default()
        }
    }
}

pub fn danger_btn(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => hex("#2a1311"),
            _ => Color::TRANSPARENT,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.danger,
            border: Border {
                color: hex("#5a2723"),
                width: 1.0,
                radius: Radius::from(15.0),
            },
            ..Default::default()
        }
    }
}

pub fn ghost_btn(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: None,
        text_color: match status {
            button::Status::Hovered | button::Status::Pressed => p.text,
            _ => p.muted,
        },
        ..Default::default()
    }
}

pub fn nav_btn(p: Palette, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if active || matches!(status, button::Status::Hovered | button::Status::Pressed) {
            Some(Background::Color(p.elev))
        } else {
            None
        };
        let fg = if active || matches!(status, button::Status::Hovered | button::Status::Pressed) {
            p.text
        } else {
            p.muted
        };
        button::Style {
            background: bg,
            text_color: fg,
            border: Border {
                radius: Radius::from(10.0),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn glass_btn() -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let alpha = match status {
            button::Status::Hovered | button::Status::Pressed => 0.22,
            _ => 0.12,
        };
        button::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, alpha))),
            text_color: Color::WHITE,
            border: Border {
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
                width: 1.0,
                radius: Radius::from(16.0),
            },
            ..Default::default()
        }
    }
}

pub fn glass_icon_btn() -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let alpha = match status {
            button::Status::Hovered | button::Status::Pressed => 0.22,
            _ => 0.12,
        };
        button::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, alpha))),
            text_color: Color::WHITE,
            border: Border {
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
                width: 1.0,
                radius: Radius::from(17.0),
            },
            ..Default::default()
        }
    }
}

pub fn player_icon_btn(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: match status {
            button::Status::Hovered | button::Status::Pressed => Some(Background::Color(p.elev)),
            _ => None,
        },
        text_color: p.muted,
        border: Border {
            radius: Radius::from(17.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn play_circle_btn(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered => p.accent_hi,
            button::Status::Pressed => p.accent,
            button::Status::Disabled => hex("#3a3f34"),
            button::Status::Active => p.text,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.bg,
            border: Border {
                radius: Radius::from(20.0),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn big_play_btn(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered => p.accent_hover,
            button::Status::Pressed => p.accent_press,
            button::Status::Disabled => p.accent_lo,
            button::Status::Active => p.accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.on_accent,
            border: Border {
                radius: Radius::from(22.0),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn genre_chip_btn(p: Palette, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, fg) = if active {
            (p.accent, p.on_accent)
        } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
            (p.hover, p.text)
        } else {
            (p.elev, p.text)
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                radius: Radius::from(15.0),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn season_btn(p: Palette, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, fg, border_c, bw) = if active {
            (p.accent_lo, p.text, p.accent, 2.0)
        } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
            (p.hover, p.text, p.border_hover, 1.0)
        } else {
            (p.elev, p.muted, p.border, 1.0)
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: border_c,
                width: bw,
                radius: Radius::from(14.0),
            },
            ..Default::default()
        }
    }
}

pub fn win_btn(p: Palette, is_close: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => {
                Some(Background::Color(if is_close { hex("#c42b1c") } else { p.elev }))
            }
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: p.muted,
            border: Border {
                radius: Radius::from(8.0),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn row_hover_btn(p: Palette, highlighted: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => Some(Background::Color(p.hover)),
            _ if highlighted => Some(Background::Color(p.elev)),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: p.text,
            border: Border {
                radius: Radius::from(10.0),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn card_hover_btn(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => Some(Background::Color(p.hover)),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: p.text,
            border: Border {
                radius: Radius::from(14.0),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn genre_tile_btn(c1_hex: &'static str, c2_hex: &'static str, empty: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    let c1 = hex(c1_hex);
    let c2 = darken(hex(c2_hex), 0.72);
    move |_, status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let top = if hover {
            lighten(c1, 1.12)
        } else if empty {
            darken(c1, 0.52)
        } else {
            c1
        };
        let bot = if empty && !hover { darken(c2, 0.52) } else { c2 };
        let grad = gradient::Linear::new(Radians(std::f32::consts::FRAC_PI_4 * 3.0))
            .add_stop(0.0, top)
            .add_stop(1.0, bot);
        button::Style {
            background: Some(Background::Gradient(grad.into())),
            text_color: Color::WHITE,
            border: Border {
                radius: Radius::from(16.0),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub fn toggle_btn(p: Palette, checked: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, _| button::Style {
        background: Some(Background::Color(if checked { p.accent } else { hex("#3a3f34") })),
        text_color: p.text,
        border: Border {
            radius: Radius::from(13.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

// =========================================================================
// INPUTS, SLIDERS, PICK LIST Y SCROLLBARS
// =========================================================================

pub fn search_input_style(p: Palette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let (bg, border_c) = match status {
            text_input::Status::Focused => (p.hover, p.accent),
            text_input::Status::Hovered => (p.elev, p.border_hover),
            _ => (p.elev, p.border),
        };
        text_input::Style {
            background: Background::Color(bg),
            border: Border {
                color: border_c,
                width: 1.0,
                radius: Radius::from(19.0),
            },
            icon: p.muted,
            placeholder: p.dim,
            value: p.text,
            selection: p.accent_mid,
        }
    }
}

pub fn settings_input_style(p: Palette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let border_c = match status {
            text_input::Status::Focused => p.accent,
            text_input::Status::Hovered => p.border_hover,
            _ => p.border,
        };
        text_input::Style {
            background: Background::Color(p.elev),
            border: Border {
                color: border_c,
                width: 1.0,
                radius: Radius::from(10.0),
            },
            icon: p.muted,
            placeholder: p.dim,
            value: p.text,
            selection: p.accent_mid,
        }
    }
}

pub fn slider_style(p: Palette, enabled: bool) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    move |_, status| {
        let active_bar = if !enabled {
            hex("#363c30")
        } else if matches!(status, slider::Status::Hovered | slider::Status::Dragged) {
            p.accent
        } else {
            p.text
        };
        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(active_bar),
                    Background::Color(hex("#363c30")),
                ),
                width: 4.0,
                border: Border {
                    radius: Radius::from(2.0),
                    ..Default::default()
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle {
                    radius: if enabled { 6.0 } else { 0.0 },
                },
                background: Background::Color(Color::WHITE),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        }
    }
}

pub fn pick_list_style(p: Palette) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
    move |_, status| pick_list::Style {
        text_color: p.text,
        placeholder_color: p.muted,
        handle_color: p.muted,
        background: Background::Color(p.elev),
        border: Border {
            color: if matches!(status, pick_list::Status::Hovered | pick_list::Status::Opened) {
                p.border_hover
            } else {
                p.border
            },
            width: 1.0,
            radius: Radius::from(10.0),
        },
    }
}

pub fn glass_pick_list_style() -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
    move |_, status| {
        let alpha = if matches!(status, pick_list::Status::Hovered | pick_list::Status::Opened) {
            0.22
        } else {
            0.12
        };
        pick_list::Style {
            text_color: Color::WHITE,
            placeholder_color: Color::WHITE,
            handle_color: Color::WHITE,
            background: Background::Color(Color::from_rgba(1.0, 1.0, 1.0, alpha)),
            border: Border {
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
                width: 1.0,
                radius: Radius::from(16.0),
            },
        }
    }
}

pub fn pick_list_menu_style(p: Palette) -> impl Fn(&Theme) -> iced::overlay::menu::Style {
    move |_| iced::overlay::menu::Style {
        text_color: p.text,
        background: Background::Color(p.elev),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: Radius::from(10.0),
        },
        selected_text_color: p.text,
        selected_background: Background::Color(p.accent_lo),
    }
}

pub fn scrollable_style(_p: Palette) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |_, status| {
        let hovered = matches!(status, scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. });
        let scroller = scrollable::Scroller {
            color: if hovered { hex("#4b5342") } else { hex("#2e3428") },
            border: Border {
                radius: Radius::from(3.0),
                ..Default::default()
            },
        };
        let rail = scrollable::Rail {
            background: None,
            border: Border::default(),
            scroller,
        };
        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
        }
    }
}
