//! Página Biblioteca y Favoritas: búsqueda local, ordenamiento, chips de género y tabla completa.

use crate::genre::{
    display_title, fmt_seconds, genre_colors, humanize_dt, plural, GENRES_LIST,
};
use crate::ui::artwork::artwork_box;
use crate::ui::icons::{icon_svg, Icon};
use crate::ui::theme;
use crate::ui::{divider, truncate_str, Message, PlayEntry, PuquichuApp, SortMode, FAV_FILTER};
use iced::widget::{
    button, column, container, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};

pub fn view(app: &PuquichuApp) -> Element<'_, Message> {
    let p = app.palette();
    let list = app.filtered_library();
    let is_fav = app.selected_genre == FAV_FILTER;
    let heading = if is_fav {
        "Favoritas".to_string()
    } else if app.selected_genre == "Todos" {
        "Tu biblioteca".to_string()
    } else {
        app.selected_genre.clone()
    };

    let total_secs: i64 = list.iter().map(|s| s.duration.max(0)).sum();
    let count_text = if total_secs > 0 {
        format!(
            "{} · {}",
            plural(list.len(), "canción", "canciones"),
            fmt_seconds(total_secs)
        )
    } else {
        plural(list.len(), "canción", "canciones")
    };

    // Encabezado + filtro + ordenamiento
    let hdr = row![
        column![
            text(heading).size(30).color(p.text),
            text(count_text).size(13).color(p.muted),
        ]
        .spacing(2),
        Space::with_width(Length::Fill),
        text_input("Filtrar por título, artista o género", &app.lib_filter)
            .on_input(Message::LibFilterChanged)
            .padding([8, 12])
            .size(13)
            .width(Length::Fixed(250.0))
            .style(theme::settings_input_style(p)),
        pick_list(SortMode::ALL, Some(app.lib_sort), Message::LibSortChanged)
            .width(Length::Fixed(215.0))
            .padding([8, 12])
            .text_size(13)
            .style(theme::pick_list_style(p))
            .menu_style(theme::pick_list_menu_style(p)),
    ]
    .spacing(10)
    .align_y(Alignment::End);

    // Fila de acciones + chips de filtro
    let mut chips = row![].spacing(8);
    let mut chip_keys: Vec<(&str, &str)> = vec![("Todos", "Todos"), (FAV_FILTER, "Favoritas")];
    for &g in GENRES_LIST {
        chip_keys.push((g, g));
    }
    for (key, label) in chip_keys {
        let active = app.selected_genre == key;
        chips = chips.push(
            button(text(label).size(13))
                .padding([7, 14])
                .style(theme::genre_chip_btn(p, active))
                .on_press(Message::OpenLibraryGenre(key.to_string())),
        );
    }

    let play_all_btn = button(
        container(icon_svg(Icon::Play, p.on_accent, 20.0))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .width(Length::Fixed(44.0))
    .height(Length::Fixed(44.0))
    .padding(0)
    .style(theme::big_play_btn(p))
    .on_press_maybe((!list.is_empty()).then_some(Message::PlayCurrentList(false)));

    let shuffle_all_btn = button(
        container(icon_svg(Icon::Shuffle, p.muted, 20.0))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .width(Length::Fixed(38.0))
    .height(Length::Fixed(38.0))
    .padding(0)
    .style(theme::player_icon_btn(p))
    .on_press_maybe((!list.is_empty()).then_some(Message::PlayCurrentList(true)));

    let actions = row![
        play_all_btn,
        shuffle_all_btn,
        Space::with_width(6),
        scrollable(chips)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ))
            .style(theme::scrollable_style(p))
            .width(Length::Fill),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    // Cabecera de tabla
    let table_hdr = row![
        container(text("#").size(11).color(p.dim))
            .width(Length::Fixed(40.0))
            .align_x(Alignment::Center),
        container(text("TÍTULO").size(11).color(p.dim)).width(Length::Fill),
        container(text("GÉNERO").size(11).color(p.dim)).width(Length::Fixed(150.0)),
        container(text("ESCUCHAS").size(11).color(p.dim)).width(Length::Fixed(76.0)),
        container(text("ÚLTIMA VEZ").size(11).color(p.dim)).width(Length::Fixed(110.0)),
        Space::with_width(Length::Fixed(36.0)),
        container(text("DURACIÓN").size(11).color(p.dim))
            .width(Length::Fixed(64.0))
            .align_x(Alignment::End),
        Space::with_width(Length::Fixed(36.0)),
    ]
    .spacing(8)
    .padding([6, 8])
    .align_y(Alignment::Center);

    let playing_id = app.current_song.as_ref().map(|s| s.id).unwrap_or(-1);
    let entries: Vec<PlayEntry> = list.iter().map(|s| PlayEntry::Local(s.id)).collect();

    let table_body: Element<'_, Message> = if list.is_empty() {
        container(
            text(if is_fav {
                "Todavía no tienes favoritas. Toca el ♥ en cualquier canción para guardarla aquí."
            } else {
                "No hay canciones que coincidan con este filtro."
            })
            .size(14)
            .color(p.muted),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .into()
    } else {
        let mut rows_col = column![].spacing(2).width(Length::Fill);
        for (i, song) in list.iter().enumerate() {
            let is_playing = song.id == playing_id;
            let (g_c1, _) = genre_colors(&song.genre);
            let num_cell: Element<'_, Message> = if is_playing {
                container(icon_svg(Icon::Eq, p.accent, 18.0))
                    .width(Length::Fixed(40.0))
                    .align_x(Alignment::Center)
                    .into()
            } else {
                container(text((i + 1).to_string()).size(13).color(p.dim))
                    .width(Length::Fixed(40.0))
                    .align_x(Alignment::Center)
                    .into()
            };

            let title_str = truncate_str(&display_title(&song.title, &song.artist), 44);
            let artist_str = truncate_str(
                if song.artist.is_empty() {
                    "Artista desconocido"
                } else {
                    &song.artist
                },
                44,
            );

            let genre_pill = container(
                text(truncate_str(&song.genre, 18))
                    .size(11),
            )
            .padding([4, 10])
            .style(theme::genre_pill_box(g_c1));

            let main_row = button(
                row![
                    num_cell,
                    row![
                        artwork_box(&song.thumbnail_path, &song.genre, 40, 7),
                        column![
                            text(title_str)
                                .size(14)
                                .color(if is_playing { p.accent_hi } else { p.text }),
                            text(artist_str).size(12).color(p.muted),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
                    container(genre_pill).width(Length::Fixed(150.0)),
                    container(text(song.play_count.to_string()).size(13).color(p.muted))
                        .width(Length::Fixed(76.0)),
                    container(text(humanize_dt(&song.last_played)).size(12).color(p.muted))
                        .width(Length::Fixed(110.0)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([6, 6])
            .style(theme::row_hover_btn(p, is_playing))
            .on_press(Message::PlayFromList(entries.clone(), i));

            let fav_btn = button(
                container(icon_svg(
                    if song.favorite {
                        Icon::HeartFill
                    } else {
                        Icon::Heart
                    },
                    if song.favorite { p.accent } else { p.dim },
                    17.0,
                ))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center),
            )
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(34.0))
            .padding(0)
            .style(theme::player_icon_btn(p))
            .on_press(Message::ToggleFavorite(song.id));

            let dur_lbl = container(text(fmt_seconds(song.duration)).size(12).color(p.muted))
                .width(Length::Fixed(64.0))
                .align_x(Alignment::End);

            let menu_btn = button(
                container(text("⋮").size(16).color(p.muted))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .width(Length::Fixed(32.0))
            .height(Length::Fixed(32.0))
            .padding(0)
            .style(theme::player_icon_btn(p))
            .on_press(Message::OpenSongMenu(song.id));

            rows_col = rows_col.push(
                row![main_row, fav_btn, dur_lbl, menu_btn]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
            );
        }

        scrollable(rows_col)
            .height(Length::Fill)
            .style(theme::scrollable_style(p))
            .into()
    };

    container(
        column![
            hdr,
            actions,
            table_hdr,
            divider(p),
            table_body,
            text("Clic en una canción para reproducir · ♥ para favorita · ⋮ para más opciones")
                .size(11)
                .color(p.dim),
        ]
        .spacing(10)
        .height(Length::Fill)
        .width(Length::Fill),
    )
    .padding([4, 32])
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}
