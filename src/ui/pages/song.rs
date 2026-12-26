//! Página de detalle de canción: ficha, detalles técnicos del archivo, más del artista y Top Deezer.

use crate::config::format_display_path;
use crate::genre::{display_title, fmt_seconds, humanize_dt, plural};
use crate::ui::artwork::{artwork_box, dominant_color};
use crate::ui::icons::{icon_svg, Icon};
use crate::ui::pages::explore::chart_card;
use crate::ui::pages::home::{song_card, yt_result_row};
use crate::ui::theme;
use crate::ui::{truncate_str, Message, PlayEntry, PuquichuApp};
use iced::widget::{button, column, container, mouse_area, row, scrollable, text, Space};
use iced::{Alignment, Color, Element, Length};
use std::path::Path;

pub fn view(app: &PuquichuApp) -> Element<'_, Message> {
    let p = app.palette();
    let Some(ref song) = app.song_page_song else {
        return container(text("Ninguna canción seleccionada.").size(14).color(p.muted))
            .padding(32)
            .into();
    };

    let genre = if song.genre.is_empty() { "Otros" } else { &song.genre };
    let artist = if song.artist.is_empty() {
        "Artista desconocido"
    } else {
        &song.artist
    };
    let title = display_title(&song.title, artist);
    let dom = dominant_color(&song.thumbnail_path, genre);
    let is_current = app
        .current_song
        .as_ref()
        .map(|c| (song.id > 0 && c.id == song.id) || (!song.source_id.is_empty() && c.source_id == song.source_id))
        .unwrap_or(false);
    let playing_this = is_current && app.player.is_playing();
    let saved = song.id > 0;

    // Badges
    let mut badges = row![
        container(text(genre).size(11).color(Color::WHITE))
            .padding([4, 10])
            .style(theme::glass_badge_box()),
    ]
    .spacing(8);

    let dur = fmt_seconds(song.duration);
    if dur != "—" {
        badges = badges.push(
            container(text(dur.clone()).size(11).color(Color::WHITE))
                .padding([4, 10])
                .style(theme::glass_badge_box()),
        );
    }
    let plays_lbl = if song.is_stream {
        "En línea".to_string()
    } else {
        plural(song.play_count.max(0) as usize, "escucha", "escuchas")
    };
    badges = badges.push(
        container(text(plays_lbl).size(11).color(Color::WHITE))
            .padding([4, 10])
            .style(theme::glass_badge_box()),
    );
    if song.favorite {
        badges = badges.push(
            container(text("♥ Favorita").size(11).color(Color::WHITE))
                .padding([4, 10])
                .style(theme::glass_badge_box()),
        );
    }

    // Acciones
    let play_action = if is_current {
        Message::TogglePlayPause
    } else if saved {
        Message::PlayLocalSong(song.id)
    } else {
        Message::TogglePlayPause
    };

    let mut acts = row![
        button(
            container(icon_svg(
                if playing_this { Icon::Pause } else { Icon::Play },
                p.on_accent,
                20.0,
            ))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
        )
        .width(Length::Fixed(44.0))
        .height(Length::Fixed(44.0))
        .padding(0)
        .style(theme::big_play_btn(p))
        .on_press(play_action),
        button(
            container(icon_svg(
                if song.favorite { Icon::HeartFill } else { Icon::Heart },
                if song.favorite { p.accent } else { Color::WHITE },
                18.0,
            ))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
        )
        .width(Length::Fixed(36.0))
        .height(Length::Fixed(36.0))
        .padding(0)
        .style(theme::glass_icon_btn())
        .on_press(if saved {
            Message::ToggleFavorite(song.id)
        } else {
            Message::ToggleCurrentFavorite
        }),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    if saved {
        acts = acts
            .push(glass_icon(Icon::Queue, Message::AddToQueue(song.id, false)))
            .push(glass_icon(Icon::Edit, Message::OpenEditDialog(song.id)))
            .push(glass_icon(Icon::Folder, Message::OpenSongFolder(Some(song.id))));
    } else if song.is_stream && !app.saving_ids.contains(&song.source_id) {
        acts = acts.push(
            button(
                row![
                    icon_svg(Icon::Download, Color::WHITE, 16.0),
                    text("Guardar").size(13).color(Color::WHITE),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([8, 16])
            .style(theme::glass_btn())
            .on_press(Message::SaveCurrentStream(false)),
        );
    }

    let artist_btn = mouse_area(
        text(artist)
            .size(16)
            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.9)),
    )
    .on_press(Message::OpenArtistInLibrary(artist.to_string()));

    let hero = container(
        row![
            artwork_box(&song.thumbnail_path, genre, 224, 16),
            column![
                text(if is_current { "SONANDO AHORA" } else { "CANCIÓN" })
                    .size(11)
                    .color(Color::from_rgba(1.0, 1.0, 1.0, 0.75)),
                text(truncate_str(&title, 66)).size(30).color(Color::WHITE),
                artist_btn,
                Space::with_height(4),
                badges,
                Space::with_height(10),
                acts,
            ]
            .spacing(6)
            .width(Length::Fill),
        ]
        .spacing(28)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([28, 30])
    .style(theme::hero_card_box(p, dom));

    // Detalles técnicos del archivo
    let path = Path::new(&song.file_path);
    let exists = !song.file_path.is_empty() && path.exists();
    let ext = if exists {
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase()
    } else {
        String::new()
    };
    let fmt_str = match ext.as_str() {
        "opus" => "Opus · máxima calidad".to_string(),
        "m4a" => "M4A / AAC".to_string(),
        "mp3" => "MP3".to_string(),
        "flac" => "FLAC · sin pérdida".to_string(),
        "webm" => "WebM / Opus".to_string(),
        "ogg" => "OGG".to_string(),
        "wav" => "WAV · sin compresión".to_string(),
        "" if song.is_stream => "En línea (no guardada)".to_string(),
        "" => "—".to_string(),
        other => other.to_uppercase(),
    };
    let size_str = if exists {
        let bytes = path.metadata().map(|m| m.len()).unwrap_or(0);
        let mb = bytes as f64 / 1_048_576.0;
        if song.duration > 0 {
            let kbps = ((mb * 8388.6) / song.duration.max(1) as f64).round() as u64;
            format!("{mb:.1} MB · {kbps} kbps")
        } else {
            format!("{mb:.1} MB")
        }
    } else {
        "—".to_string()
    };
    let loc_str = if exists {
        truncate_str(&format_display_path(&song.file_path), 36)
    } else if app.saving_ids.contains(&song.source_id) {
        "Se está guardando…".to_string()
    } else {
        "—".to_string()
    };

    let detail_cell = |label: &'static str, val: String| {
        column![
            text(label).size(10).color(p.dim),
            text(val).size(13).color(p.text),
        ]
        .spacing(3)
        .width(Length::Fill)
    };

    let details_card = container(
        column![
            row![
                detail_cell("FORMATO", fmt_str),
                detail_cell("TAMAÑO", size_str),
                detail_cell("DURACIÓN", dur),
                detail_cell(
                    "ESCUCHAS",
                    if song.is_stream {
                        "—".to_string()
                    } else {
                        song.play_count.to_string()
                    }
                ),
            ]
            .spacing(20),
            row![
                detail_cell("AGREGADA", humanize_dt(&song.added_at)),
                detail_cell(
                    "ÚLTIMA VEZ",
                    if song.is_stream {
                        "Ahora".to_string()
                    } else {
                        humanize_dt(&song.last_played)
                    }
                ),
                detail_cell("GÉNERO", genre.to_string()),
                detail_cell("UBICACIÓN", loc_str),
            ]
            .spacing(20),
        ]
        .spacing(14),
    )
    .width(Length::Fill)
    .padding([20, 24])
    .style(theme::card_box(p));

    let mut content = column![hero, details_card].spacing(20).width(Length::Fill);

    // Más del artista en la biblioteca
    content = content.push(
        text(format!("Más de {artist} en tu biblioteca"))
            .size(19)
            .color(p.text),
    );
    if app.song_page_artist_local.is_empty() {
        content = content.push(
            text("Todavía no tienes otras canciones de este artista. Mira abajo lo más escuchado.")
                .size(12)
                .color(p.dim),
        );
    } else {
        let entries: Vec<PlayEntry> = app
            .song_page_artist_local
            .iter()
            .map(|s| PlayEntry::Local(s.id))
            .collect();
        let mut r = row![].spacing(8);
        for (i, o) in app.song_page_artist_local.iter().enumerate() {
            r = r.push(song_card(app, o, Message::PlayFromList(entries.clone(), i)));
        }
        content = content.push(
            scrollable(r)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(6).scroller_width(6),
                ))
                .style(theme::scrollable_style(p))
                .width(Length::Fill),
        );
    }

    // Top real del artista en Deezer (o respaldo YouTube)
    let unknown = matches!(
        artist.to_lowercase().as_str(),
        "artista desconocido" | "youtube" | "youtube music" | ""
    );
    content = content.push(
        text(if unknown {
            "Canciones parecidas".to_string()
        } else {
            format!("Lo más escuchado de {artist}")
        })
        .size(19)
        .color(p.text),
    );

    if app.artist_top_loading {
        content = content.push(text("Buscando…").size(12).color(p.dim));
    } else if !app.artist_top_tracks.is_empty() {
        content = content.push(
            text("Su top real (Deezer). Toca para escuchar al instante; las que ya tienes llevan ✓.")
                .size(12)
                .color(p.dim),
        );
        let mut r = row![].spacing(8);
        for (i, tr) in app.artist_top_tracks.iter().enumerate() {
            r = r.push(chart_card(app, tr, i + 1, &app.artist_top_tracks, i));
        }
        content = content.push(
            scrollable(r)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(6).scroller_width(6),
                ))
                .style(theme::scrollable_style(p))
                .width(Length::Fill),
        );
    } else if !app.artist_yt_results.is_empty() {
        let mut yt_col = column![].spacing(4).width(Length::Fill);
        for res in &app.artist_yt_results {
            if res.id != song.source_id {
                yt_col = yt_col.push(yt_result_row(app, res));
            }
        }
        content = content.push(yt_col);
    } else if let Some(ref err) = app.artist_top_error {
        content = content.push(
            text(format!("No se pudo buscar (¿sin internet?): {}", truncate_str(err, 100)))
                .size(12)
                .color(p.dim),
        );
    } else {
        content = content.push(text("No se encontraron resultados.").size(12).color(p.dim));
    }

    scrollable(container(content).padding([4, 32]).width(Length::Fill))
        .height(Length::Fill)
        .style(theme::scrollable_style(p))
        .into()
}

fn glass_icon<'a>(icon: Icon, msg: Message) -> Element<'a, Message> {
    button(
        container(icon_svg(icon, Color::WHITE, 18.0))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .width(Length::Fixed(36.0))
    .height(Length::Fixed(36.0))
    .padding(0)
    .style(theme::glass_icon_btn())
    .on_press(msg)
    .into()
}
