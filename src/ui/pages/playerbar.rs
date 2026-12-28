//! Barra inferior del reproductor: carátula, controles centrales, barra de tiempo y herramientas.

use crate::genre::{display_title, fmt_ms};
use crate::ui::artwork::artwork_box;
use crate::ui::icons::{icon_svg, Icon};
use crate::ui::theme;
use crate::ui::{truncate_str, ActivePopup, Message, PuquichuApp};
use iced::widget::{button, column, container, mouse_area, row, slider, text, Space};
use iced::{Alignment, Element, Length};

pub fn view(app: &PuquichuApp) -> Element<'_, Message> {
    let p = app.palette();
    let has_song = app.current_song.is_some();
    let playing = app.player.is_playing();
    let vol = app.player.volume();
    let muted = app.player.is_muted();

    // Izquierda: carátula + título/artista + Me gusta
    let (thumb, genre, title, sub, is_fav) = if let Some(ref s) = app.current_song {
        (
            s.thumbnail_path.as_str(),
            s.genre.as_str(),
            truncate_str(&display_title(&s.title, &s.artist), 28),
            truncate_str(
                if s.artist.is_empty() {
                    "Artista desconocido"
                } else {
                    &s.artist
                },
                30,
            ),
            s.favorite,
        )
    } else {
        (
            "",
            "Otros",
            "Nada sonando".to_string(),
            "Elige una canción para empezar".to_string(),
            false,
        )
    };

    let song_info = mouse_area(
        row![
            artwork_box(thumb, genre, 56, 8),
            column![
                text(title).size(14).color(p.text),
                text(sub).size(12).color(p.muted),
            ]
            .spacing(3)
            .width(Length::Fill),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .on_press(Message::OpenSongPage(None));

    let fav_btn = button(icon_svg(
        if is_fav { Icon::HeartFill } else { Icon::Heart },
        if is_fav { p.accent } else { p.muted },
        19.0,
    ))
    .width(Length::Fixed(34.0))
    .height(Length::Fixed(34.0))
    .style(theme::player_icon_btn(p))
    .on_press_maybe(has_song.then_some(Message::ToggleCurrentFavorite));

    let left = row![song_info, fav_btn]
        .spacing(6)
        .align_y(Alignment::Center)
        .width(Length::Fixed(320.0));

    // Centro: controles + barra deslizante
    let shuffle_btn = button(icon_svg(
        Icon::Shuffle,
        if app.settings.shuffle { p.accent } else { p.muted },
        18.0,
    ))
    .width(Length::Fixed(34.0))
    .height(Length::Fixed(34.0))
    .style(theme::player_icon_btn(p))
    .on_press(Message::ToggleShuffle);

    let prev_btn = button(icon_svg(Icon::Prev, p.muted, 18.0))
        .width(Length::Fixed(34.0))
        .height(Length::Fixed(34.0))
        .style(theme::player_icon_btn(p))
        .on_press(Message::PrevSong);

    let back10_btn = button(icon_svg(Icon::Back10, p.muted, 18.0))
        .width(Length::Fixed(34.0))
        .height(Length::Fixed(34.0))
        .style(theme::player_icon_btn(p))
        .on_press(Message::SeekRelativeMs(-10_000));

    let play_btn = button(
        container(icon_svg(
            if playing { Icon::Pause } else { Icon::Play },
            p.bg,
            18.0,
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center),
    )
    .width(Length::Fixed(40.0))
    .height(Length::Fixed(40.0))
    .padding(0)
    .style(theme::play_circle_btn(p))
    .on_press_maybe(has_song.then_some(Message::TogglePlayPause));

    let fwd10_btn = button(icon_svg(Icon::Fwd10, p.muted, 18.0))
        .width(Length::Fixed(34.0))
        .height(Length::Fixed(34.0))
        .style(theme::player_icon_btn(p))
        .on_press(Message::SeekRelativeMs(10_000));

    let next_btn = button(icon_svg(Icon::Next, p.muted, 18.0))
        .width(Length::Fixed(34.0))
        .height(Length::Fixed(34.0))
        .style(theme::player_icon_btn(p))
        .on_press(Message::NextSong);

    let loop_btn = button(icon_svg(
        Icon::Repeat,
        if app.settings.loop_enabled { p.accent } else { p.muted },
        18.0,
    ))
    .width(Length::Fixed(34.0))
    .height(Length::Fixed(34.0))
    .style(theme::player_icon_btn(p))
    .on_press(Message::ToggleLoop);

    let controls = row![
        Space::with_width(Length::Fill),
        shuffle_btn,
        prev_btn,
        back10_btn,
        play_btn,
        fwd10_btn,
        next_btn,
        loop_btn,
        Space::with_width(Length::Fill),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let slider_val = if app.is_seeking {
        app.seek_preview
    } else if app.duration_ms > 0 {
        ((app.position_ms as f32 / app.duration_ms as f32) * 1000.0).clamp(0.0, 1000.0)
    } else {
        0.0
    };

    let seek_enabled = has_song && app.duration_ms > 0;
    let seek_bar = slider(0.0..=1000.0, slider_val, Message::SeekChanged)
        .on_release(Message::SeekReleased)
        .width(Length::Fill)
        .style(theme::slider_style(p, seek_enabled));

    let seek_row = row![
        container(text(fmt_ms(app.position_ms)).size(11).color(p.muted))
            .width(Length::Fixed(44.0))
            .align_x(Alignment::End),
        seek_bar,
        container(text(fmt_ms(app.duration_ms)).size(11).color(p.muted))
            .width(Length::Fixed(44.0))
            .align_x(Alignment::Start),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let center = column![controls, seek_row]
        .spacing(4)
        .max_width(680.0)
        .width(Length::Fill);

    // Derecha: salida de audio, cola, sueño, volumen
    let output_active = !app.settings.audio_device.is_empty();
    let queue_active = !app.up_next.is_empty();
    let sleep_active = app.sleep_deadline.is_some() || app.sleep_end_of_track;
    let vol_icon = if muted || vol == 0 {
        Icon::Mute
    } else if vol < 45 {
        Icon::VolumeLow
    } else {
        Icon::Volume
    };

    let right = row![
        Space::with_width(Length::Fill),
        button(icon_svg(
            Icon::Speaker,
            if output_active { p.accent } else { p.muted },
            19.0
        ))
        .width(Length::Fixed(34.0))
        .height(Length::Fixed(34.0))
        .style(theme::player_icon_btn(p))
        .on_press(Message::TogglePopup(ActivePopup::AudioOutput)),
        button(icon_svg(
            Icon::Queue,
            if queue_active { p.accent } else { p.muted },
            19.0
        ))
        .width(Length::Fixed(34.0))
        .height(Length::Fixed(34.0))
        .style(theme::player_icon_btn(p))
        .on_press(Message::TogglePopup(ActivePopup::Queue)),
        button(icon_svg(
            Icon::Moon,
            if sleep_active { p.accent } else { p.muted },
            19.0
        ))
        .width(Length::Fixed(34.0))
        .height(Length::Fixed(34.0))
        .style(theme::player_icon_btn(p))
        .on_press(Message::TogglePopup(ActivePopup::SleepTimer)),
        button(icon_svg(
            vol_icon,
            if muted { p.danger } else { p.muted },
            19.0
        ))
        .width(Length::Fixed(34.0))
        .height(Length::Fixed(34.0))
        .style(theme::player_icon_btn(p))
        .on_press(Message::ToggleMute),
        slider(0.0..=100.0, vol as f32, Message::VolumeChanged)
            .on_release(Message::VolumeReleased)
            .width(Length::Fixed(108.0))
            .style(theme::slider_style(p, true)),
        container(text(format!("{vol}%")).size(11).color(p.muted))
            .width(Length::Fixed(36.0))
            .align_x(Alignment::End),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .width(Length::Fixed(320.0));

    container(
        row![left, center, right]
            .spacing(16)
            .align_y(Alignment::Center)
            .width(Length::Fill),
    )
    .height(Length::Fixed(86.0))
    .width(Length::Fill)
    .padding([6, 8])
    .into()
}
