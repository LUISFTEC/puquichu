//! Barra lateral: marca Puquichu, navegación, Top 10 Más escuchadas y caja de almacenamiento.

use crate::config::format_display_path;
use crate::genre::{display_title, plural};
use crate::ui::artwork::artwork_box;
use crate::ui::icons::{brand_logo, icon_svg, Icon};
use crate::ui::theme;
use crate::ui::{divider, truncate_str, Message, Page, PlayEntry, PuquichuApp, FAV_FILTER};
use iced::widget::{button, column, container, mouse_area, row, scrollable, text, Space};
use iced::{Alignment, Element, Length};

pub fn view(app: &PuquichuApp) -> Element<'_, Message> {
    let p = app.palette();

    // Encabezado arrastrable con logo y estación
    let brand_header = mouse_area(
        row![
            brand_logo(38.0),
            column![
                text("Puquichu").size(19).color(p.text),
                text(app.season.label()).size(11).color(p.dim),
            ]
            .spacing(1)
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .padding([0, 8]),
    )
    .on_press(Message::WindowDrag);

    // Navegación principal
    let is_fav = app.page == Page::Library && app.selected_genre == FAV_FILTER;
    let is_lib = app.page == Page::Library && app.selected_genre != FAV_FILTER;

    let nav_items = [
        ("Inicio", Icon::Home, app.page == Page::Home, Message::GoPage(Page::Home)),
        ("Explorar", Icon::Compass, app.page == Page::Explore, Message::OpenExplore),
        (
            "Biblioteca",
            Icon::Library,
            is_lib,
            Message::OpenLibraryGenre("Todos".to_string()),
        ),
        (
            "Favoritas",
            Icon::Heart,
            is_fav,
            Message::OpenLibraryGenre(FAV_FILTER.to_string()),
        ),
        (
            "Ajustes",
            Icon::Settings,
            app.page == Page::Settings,
            Message::GoPage(Page::Settings),
        ),
    ];

    let mut nav_col = column![].spacing(4);
    for (label, icon, active, msg) in nav_items {
        let icon_color = if active { p.accent } else { p.muted };
        nav_col = nav_col.push(
            button(
                row![
                    icon_svg(icon, icon_color, 20.0),
                    text(label).size(14).color(if active { p.text } else { p.muted })
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([10, 14])
            .style(theme::nav_btn(p, active))
            .on_press(msg),
        );
    }

    // Ranking Top 10 "MÁS ESCUCHADAS"
    let top_header = row![
        icon_svg(Icon::Trend, p.accent, 16.0),
        text("MÁS ESCUCHADAS").size(11).color(p.dim),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .padding([0, 8]);

    let mut top_songs = app.all_songs.clone();
    top_songs.sort_by(|a, b| {
        b.play_count
            .cmp(&a.play_count)
            .then(b.last_played.cmp(&a.last_played))
    });
    top_songs.truncate(10);

    let top_entries: Vec<PlayEntry> = top_songs.iter().map(|s| PlayEntry::Local(s.id)).collect();
    let playing_id = app.current_song.as_ref().map(|s| s.id).unwrap_or(-1);

    let top_area: Element<'_, Message> = if top_songs.is_empty() {
        container(
            text("Tus canciones más escuchadas aparecerán aquí.")
                .size(12)
                .color(p.dim),
        )
        .padding([8, 8])
        .height(Length::Fill)
        .into()
    } else {
        let mut list_col = column![].spacing(3);
        for (i, song) in top_songs.iter().enumerate() {
            let rank = i + 1;
            let is_playing = song.id == playing_id;
            let title = truncate_str(&display_title(&song.title, &song.artist), 21);
            let sub = truncate_str(
                &format!(
                    "{} · {}",
                    if song.artist.is_empty() {
                        &song.genre
                    } else {
                        &song.artist
                    },
                    plural(song.play_count.max(0) as usize, "escucha", "escuchas")
                ),
                24,
            );
            let row_content = row![
                container(
                    text(rank.to_string())
                        .size(13)
                        .color(if rank <= 3 { p.gold } else { p.dim })
                )
                .width(Length::Fixed(22.0))
                .align_x(Alignment::Center),
                artwork_box(&song.thumbnail_path, &song.genre, 40, 7),
                column![
                    text(title)
                        .size(13)
                        .color(if is_playing { p.accent_hi } else { p.text }),
                    text(sub).size(11).color(p.muted),
                ]
                .spacing(2)
                .width(Length::Fill),
            ]
            .spacing(10)
            .align_y(Alignment::Center);

            list_col = list_col.push(
                button(row_content)
                    .width(Length::Fill)
                    .padding([6, 6])
                    .style(theme::row_hover_btn(p, is_playing))
                    .on_press(Message::PlayFromList(top_entries.clone(), i)),
            );
        }
        scrollable(list_col)
            .height(Length::Fill)
            .style(theme::scrollable_style(p))
            .into()
    };

    // Caja de almacenamiento inferior
    let mode_text = if app.settings.listen_mode == "save" {
        "Local + guardar al escuchar"
    } else {
        "Modo solo en línea"
    };
    let dir_short = truncate_str(&format_display_path(&app.settings.download_dir), 28);
    let storage_card = button(
        row![
            icon_svg(Icon::Folder, p.muted, 18.0),
            column![
                text(dir_short).size(12).color(p.muted),
                text(mode_text).size(11).color(p.dim),
            ]
            .spacing(2)
            .width(Length::Fill),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([10, 12])
    .style(theme::secondary_btn(p))
    .on_press(Message::OpenDownloadDir);

    container(
        column![
            brand_header,
            Space::with_height(14),
            nav_col,
            Space::with_height(12),
            divider(p),
            Space::with_height(10),
            top_header,
            Space::with_height(4),
            top_area,
            Space::with_height(8),
            storage_card,
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fixed(296.0))
    .height(Length::Fill)
    .padding([16, 14])
    .style(theme::panel_box(p))
    .into()
}
