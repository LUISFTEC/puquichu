//! Página Inicio: saludo, buscador, banner de descargas, resultados, HeroCard, recientes y géneros.

use crate::db::Song;
use crate::genre::{
    display_title, fmt_seconds, fmt_views, genre_colors, plural, GENRES_LIST,
};
use crate::services::ytdlp::YtResult;
use crate::ui::artwork::{artwork_box, dominant_color, wide_thumb_box};
use crate::ui::icons::{icon_svg, Icon};
use crate::ui::theme;
use crate::ui::{section_header, truncate_str, Message, PlayEntry, PuquichuApp};
use chrono::{Local, Timelike};
use iced::widget::{
    button, column, container, mouse_area, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Color, Element, Length};
use std::collections::HashMap;

pub fn view(app: &PuquichuApp) -> Element<'_, Message> {
    let p = app.palette();
    let hour = Local::now().hour();
    let greeting = if hour < 12 {
        "Buenos días"
    } else if hour < 19 {
        "Buenas tardes"
    } else {
        "Buenas noches"
    };

    let total_songs = app.all_songs.len();
    let total_plays: usize = app.all_songs.iter().map(|s| s.play_count.max(0) as usize).sum();
    let fav_count = app.all_songs.iter().filter(|s| s.favorite).count();
    let stats_line = if total_songs == 0 {
        "Tu biblioteca está vacía. Busca cualquier canción arriba para empezar.".to_string()
    } else {
        format!(
            "{} en tu biblioteca · {} · {}",
            plural(total_songs, "canción", "canciones"),
            plural(fav_count, "favorita", "favoritas"),
            plural(total_plays, "escucha", "escuchas")
        )
    };

    let header = column![
        text(greeting).size(30).color(p.text),
        text(stats_line).size(13).color(p.muted),
    ]
    .spacing(4);

    // Buscador
    let search_bar = row![
        text_input(
            "¿Qué quieres escuchar? Busca una canción o artista y elige la versión correcta",
            &app.search_query,
        )
        .id(app.search_input_id.clone())
        .on_input(Message::SearchInputChanged)
        .on_submit(Message::SubmitSearch)
        .padding([10, 16])
        .size(14)
        .width(Length::Fill)
        .style(theme::search_input_style(p)),
        button(
            text(if app.searching { "Buscando…" } else { "Buscar" })
                .size(14)
                .color(p.on_accent)
        )
        .padding([10, 22])
        .style(theme::primary_btn(p))
        .on_press_maybe((!app.searching).then_some(Message::SubmitSearch)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let mut content = column![header, search_bar].spacing(20).width(Length::Fill);

    // Banner de descargas en curso
    if let Some(ref job) = app.current_download {
        let queue_txt = if app.download_queue.is_empty() {
            String::new()
        } else {
            format!("+{} en cola", app.download_queue.len())
        };
        let pct_f = app.download_pct.map(|v| v as f32 / 100.0).unwrap_or(0.35);
        let pct_label = match app.download_pct {
            Some(v) => format!("Guardando «{}» ({v}%)", truncate_str(&job.title, 44)),
            None => format!("Guardando «{}»…", truncate_str(&job.title, 44)),
        };
        let fill_w = (pct_f * 100.0).clamp(4.0, 100.0) as u16;
        let rem_w = 100u16.saturating_sub(fill_w).max(1);

        let bar = container(
            row![
                container(Space::new(Length::Fill, 4))
                    .width(Length::FillPortion(fill_w))
                    .style(theme::progress_fill(p)),
                Space::with_width(Length::FillPortion(rem_w)),
            ]
            .height(Length::Fixed(4.0)),
        )
        .width(Length::Fill)
        .height(Length::Fixed(4.0))
        .style(theme::progress_track());

        let banner = container(
            column![
                row![
                    icon_svg(Icon::Download, p.accent_hi, 18.0),
                    text(pct_label).size(13).color(Color::WHITE),
                    Space::with_width(Length::Fill),
                    text(queue_txt).size(12).color(p.accent_hi),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                bar,
            ]
            .spacing(8),
        )
        .width(Length::Fill)
        .padding([12, 16])
        .style(theme::status_banner_box(p));

        content = content.push(banner);
    }

    // Panel de resultados de búsqueda
    if app.show_results {
        content = content.push(view_search_results(app));
    }

    // Tarjeta Hero 'Sonando ahora'
    content = content.push(view_hero_card(app));

    // Escuchado recientemente (carrusel horizontal)
    let mut recent: Vec<&Song> = app.all_songs.iter().collect();
    recent.sort_by(|a, b| b.last_played.cmp(&a.last_played));
    recent.truncate(14);
    let recent_entries: Vec<PlayEntry> = recent.iter().map(|s| PlayEntry::Local(s.id)).collect();

    content = content.push(section_header(
        p,
        "Escuchado recientemente",
        Some((
            "Ver todo",
            Message::OpenLibraryGenre("Todos".to_string()),
        )),
    ));

    if recent.is_empty() {
        content = content.push(
            text("Todavía no has escuchado ninguna canción.")
                .size(13)
                .color(p.dim),
        );
    } else {
        let mut cards_row = row![].spacing(8);
        for (idx, s) in recent.iter().enumerate() {
            cards_row = cards_row.push(song_card(
                app,
                s,
                Message::PlayFromList(recent_entries.clone(), idx),
            ));
        }
        content = content.push(
            scrollable(cards_row)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(6).scroller_width(6),
                ))
                .style(theme::scrollable_style(p))
                .width(Length::Fill),
        );
    }

    // Grilla de géneros (5 columnas)
    content = content.push(section_header(
        p,
        "Tus géneros",
        Some((
            "Abrir biblioteca",
            Message::OpenLibraryGenre("Todos".to_string()),
        )),
    ));

    let mut counts: HashMap<&str, usize> = HashMap::new();
    for s in &app.all_songs {
        *counts.entry(s.genre.as_str()).or_insert(0) += 1;
    }

    let mut grid = column![].spacing(12).width(Length::Fill);
    for chunk in GENRES_LIST.chunks(5) {
        let mut r = row![].spacing(12).width(Length::Fill);
        for &g in chunk {
            let count = counts.get(g).copied().unwrap_or(0);
            let (c1, c2) = genre_colors(g);
            let tile = button(
                column![
                    text(g).size(15).color(Color::WHITE),
                    Space::with_height(Length::Fill),
                    row![
                        text(plural(count, "canción", "canciones"))
                            .size(12)
                            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.82)),
                        Space::with_width(Length::Fill),
                        icon_svg(Icon::Music, Color::from_rgba(1.0, 1.0, 1.0, 0.8), 24.0),
                    ]
                    .align_y(Alignment::Center),
                ]
                .height(Length::Fill)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fixed(94.0))
            .padding([14, 16])
            .style(theme::genre_tile_btn(c1, c2, count == 0))
            .on_press(Message::OpenLibraryGenre(g.to_string()));
            r = r.push(tile);
        }
        grid = grid.push(r);
    }
    content = content.push(grid);

    scrollable(container(content).padding([4, 32]).width(Length::Fill))
        .height(Length::Fill)
        .style(theme::scrollable_style(p))
        .into()
}

fn view_hero_card(app: &PuquichuApp) -> Element<'_, Message> {
    let p = app.palette();
    let (dom, thumb, genre, kicker, title, artist, source_badge, meta_txt, is_fav, is_stream, has_song) =
        if let Some(ref s) = app.current_song {
            let dom = dominant_color(&s.thumbnail_path, &s.genre);
            let kicker = if app.player.is_playing() {
                "SONANDO AHORA"
            } else {
                "LISTA PARA SONAR"
            };
            let src = if s.is_stream {
                "En línea"
            } else {
                "Local · sin internet"
            };
            let meta = if s.is_stream {
                if app.saving_ids.contains(&s.source_id) {
                    "Guardando en segundo plano en tu biblioteca…".to_string()
                } else {
                    "Reproduciendo en línea".to_string()
                }
            } else {
                format!(
                    "{} · {}",
                    plural(s.play_count.max(0) as usize, "escucha", "escuchas"),
                    fmt_seconds(s.duration)
                )
            };
            (
                dom,
                s.thumbnail_path.as_str(),
                s.genre.as_str(),
                kicker,
                display_title(&s.title, &s.artist),
                if s.artist.is_empty() {
                    "Artista desconocido".to_string()
                } else {
                    s.artist.clone()
                },
                src,
                meta,
                s.favorite,
                s.is_stream,
                true,
            )
        } else {
            (
                p.accent_mid,
                "",
                "Otros",
                "BIENVENIDO",
                "Tu música, en tu escritorio".to_string(),
                "Busca una canción arriba o elige una de tu biblioteca".to_string(),
                "100% local",
                "Sin navegador ni consumo excesivo de RAM".to_string(),
                false,
                false,
                false,
            )
        };

    let art = mouse_area(artwork_box(thumb, genre, 192, 14)).on_press(Message::OpenSongPage(None));

    let badges = row![
        container(text(genre).size(11).color(Color::WHITE))
            .padding([4, 10])
            .style(theme::glass_badge_box()),
        container(text(source_badge).size(11).color(Color::WHITE))
            .padding([4, 10])
            .style(theme::glass_badge_box()),
    ]
    .spacing(8);

    let mut actions = row![].spacing(10).align_y(Alignment::Center);

    if has_song {
        actions = actions.push(
            button(
                container(icon_svg(
                    if is_fav { Icon::HeartFill } else { Icon::Heart },
                    if is_fav { p.accent } else { Color::WHITE },
                    18.0,
                ))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
            )
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(34.0))
            .padding(0)
            .style(theme::glass_icon_btn())
            .on_press(Message::ToggleCurrentFavorite),
        );

        if is_stream {
            actions = actions.push(
                button(
                    row![
                        icon_svg(Icon::Download, Color::WHITE, 15.0),
                        text("Guardar").size(13).color(Color::WHITE),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([8, 16])
                .style(theme::glass_btn())
                .on_press(Message::SaveCurrentStream(false)),
            );
        } else {
            actions = actions.push(
                button(
                    row![
                        icon_svg(Icon::Folder, Color::WHITE, 15.0),
                        text("Abrir carpeta").size(13).color(Color::WHITE),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([8, 16])
                .style(theme::glass_btn())
                .on_press(Message::OpenSongFolder(None)),
            );

            let genre_opts: Vec<String> = GENRES_LIST.iter().map(|g| (*g).to_string()).collect();
            actions = actions.push(
                pick_list(genre_opts, None::<String>, Message::ChangeCurrentGenre)
                    .placeholder("Cambiar género…")
                    .padding([7, 14])
                    .text_size(13)
                    .style(theme::glass_pick_list_style())
                    .menu_style(theme::pick_list_menu_style(p)),
            );
        }
    }

    let info = column![
        text(kicker)
            .size(11)
            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.75)),
        text(truncate_str(&title, 62)).size(30).color(Color::WHITE),
        text(truncate_str(&artist, 60))
            .size(15)
            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.88)),
        Space::with_height(4),
        badges,
        text(meta_txt)
            .size(12)
            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.62)),
        Space::with_height(6),
        actions,
    ]
    .spacing(5)
    .width(Length::Fill);

    container(
        row![art, info]
            .spacing(26)
            .align_y(Alignment::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([26, 28])
    .style(theme::hero_card_box(p, dom))
    .into()
}

fn view_search_results(app: &PuquichuApp) -> Element<'_, Message> {
    let p = app.palette();
    let header = row![
        text(format!("Resultados para «{}»", app.last_search_query))
            .size(15)
            .color(p.text),
        Space::with_width(Length::Fill),
        button(icon_svg(Icon::Close, p.muted, 16.0))
            .width(Length::Fixed(30.0))
            .height(Length::Fixed(30.0))
            .style(theme::player_icon_btn(p))
            .on_press(Message::CloseResults),
    ]
    .align_y(Alignment::Center);

    let mut col = column![header].spacing(8).width(Length::Fill);

    if app.searching {
        col = col.push(
            text("Buscando en tu biblioteca y en YouTube…")
                .size(12)
                .color(p.dim),
        );
    } else if let Some(ref err) = app.search_error {
        col = col.push(
            text(format!("Sin conexión a YouTube: {}", truncate_str(err, 120)))
                .size(12)
                .color(p.danger),
        );
    }

    if !app.search_local.is_empty() {
        col = col.push(text("EN TU BIBLIOTECA").size(11).color(p.dim));
        for s in &app.search_local {
            col = col.push(local_result_row(app, s));
        }
    }

    if !app.search_yt.is_empty() {
        col = col.push(text("EN YOUTUBE (ESCUCHAR AL INSTANTE)").size(11).color(p.dim));
        for res in &app.search_yt {
            col = col.push(yt_result_row(app, res));
        }
    } else if !app.searching && app.search_local.is_empty() && app.search_error.is_none() {
        col = col.push(text("No se encontraron resultados.").size(13).color(p.muted));
    }

    container(col)
        .width(Length::Fill)
        .padding([16, 18])
        .style(theme::results_panel_box(p))
        .into()
}

pub fn local_result_row<'a>(app: &'a PuquichuApp, s: &'a Song) -> Element<'a, Message> {
    let p = app.palette();
    let title = truncate_str(&display_title(&s.title, &s.artist), 54);
    let sub = format!(
        "{} · {} · {}",
        if s.artist.is_empty() {
            "Artista desconocido"
        } else {
            &s.artist
        },
        s.genre,
        fmt_seconds(s.duration)
    );
    let pill = container(
        row![
            icon_svg(Icon::Play, p.on_accent, 14.0),
            text("Reproducir").size(12).color(p.on_accent),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([7, 14])
    .style(move |_| container::Style {
        background: Some(iced::Background::Color(p.accent)),
        border: iced::Border {
            radius: iced::border::Radius::from(16.0),
            ..Default::default()
        },
        ..Default::default()
    });

    button(
        row![
            artwork_box(&s.thumbnail_path, &s.genre, 60, 8),
            column![
                text(title).size(14).color(p.text),
                text(truncate_str(&sub, 62)).size(12).color(p.muted),
                text("✓ En tu biblioteca").size(11).color(p.accent_hi),
            ]
            .spacing(3)
            .width(Length::Fill),
            pill,
        ]
        .spacing(14)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([8, 10])
    .style(theme::row_hover_btn(p, false))
    .on_press(Message::PlayLocalSong(s.id))
    .into()
}

pub fn yt_result_row<'a>(app: &'a PuquichuApp, res: &'a YtResult) -> Element<'a, Message> {
    let p = app.palette();
    let saving = app.saving_ids.contains(&res.id);
    let has_local = res.local_song.is_some();

    let mut sub_parts = Vec::new();
    if !res.channel.is_empty() {
        sub_parts.push(res.channel.clone());
    }
    let v = fmt_views(res.views);
    if !v.is_empty() {
        sub_parts.push(v);
    }
    if res.duration > 0 {
        sub_parts.push(fmt_seconds(res.duration));
    }
    let sub = sub_parts.join(" · ");

    let (pill_bg, pill_fg, pill_icon, pill_text) = if saving {
        (p.accent_lo, p.accent_hi, Icon::Download, "Guardando…")
    } else if has_local {
        (p.accent, p.on_accent, Icon::Play, "Reproducir")
    } else {
        (p.elev, p.text, Icon::Play, "Escuchar")
    };

    let pill = container(
        row![
            icon_svg(pill_icon, pill_fg, 14.0),
            text(pill_text).size(12).color(pill_fg),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([7, 14])
    .style(move |_| container::Style {
        background: Some(iced::Background::Color(pill_bg)),
        border: iced::Border {
            radius: iced::border::Radius::from(16.0),
            ..Default::default()
        },
        ..Default::default()
    });

    let mut meta = column![
        text(truncate_str(&res.title, 60)).size(14).color(p.text),
        text(truncate_str(&sub, 64)).size(12).color(p.muted),
    ]
    .spacing(3)
    .width(Length::Fill);

    if has_local {
        meta = meta.push(
            text("✓ Ya está en tu biblioteca")
                .size(11)
                .color(p.accent_hi),
        );
    }

    button(
        row![
            wide_thumb_box(&res.thumb, 108, 60, 8, p.elev),
            meta,
            pill,
        ]
        .spacing(14)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([8, 10])
    .style(theme::row_hover_btn(p, false))
    .on_press(Message::PlayYtResult(res.clone()))
    .into()
}

pub fn song_card<'a>(app: &'a PuquichuApp, song: &'a Song, on_click: Message) -> Element<'a, Message> {
    let p = app.palette();
    let title = truncate_str(&display_title(&song.title, &song.artist), 18);
    let artist = truncate_str(
        if song.artist.is_empty() {
            "Artista desconocido"
        } else {
            &song.artist
        },
        20,
    );

    button(
        column![
            artwork_box(&song.thumbnail_path, &song.genre, 140, 10),
            Space::with_height(8),
            text(title).size(13).color(p.text),
            text(artist).size(12).color(p.muted),
        ]
        .width(Length::Fixed(140.0)),
    )
    .padding(10)
    .style(theme::card_hover_btn(p))
    .on_press(on_click)
    .into()
}
