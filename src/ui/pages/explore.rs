//! Página Explorar: Top Perú, Top mundial (Deezer) y lo más escuchado por género.

use crate::services::deezer::ChartTrack;
use crate::ui::artwork::artwork_box;
use crate::ui::icons::{icon_svg, Icon};
use crate::ui::pages::home::yt_result_row;
use crate::ui::theme;
use crate::ui::{section_header, truncate_str, Message, PuquichuApp, EXPLORE_GENRES};
use iced::widget::{button, column, container, row, scrollable, stack, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Length};

pub fn view(app: &PuquichuApp) -> Element<'_, Message> {
    let p = app.palette();

    let header = column![
        text("Explorar").size(30).color(p.text),
        text("Lo más escuchado ahora. Toca cualquier canción: suena al instante y se guarda sola en tu biblioteca.")
            .size(13)
            .color(p.muted),
    ]
    .spacing(4);

    let mut content = column![header].spacing(18).width(Length::Fill);

    // Top Perú y Top mundial
    for (kind, title) in [("peru", "Top Perú"), ("global", "Top mundial")] {
        content = content.push(section_header(
            p,
            title,
            Some((
                "Actualizar",
                Message::LoadChart(kind.to_string(), true),
            )),
        ));

        if app.chart_loading.contains(kind) {
            content = content.push(text("Cargando…").size(12).color(p.dim));
        } else if let Some(err) = app.chart_errors.get(kind) {
            content = content.push(
                text(format!("No se pudo cargar (¿sin internet?). {}", truncate_str(err, 120)))
                    .size(12)
                    .color(p.danger),
            );
        } else if let Some(tracks) = app.charts.get(kind) {
            if tracks.is_empty() {
                content = content.push(text("Sin datos por ahora.").size(12).color(p.dim));
            } else {
                let mut cards = row![].spacing(8);
                for (i, tr) in tracks.iter().enumerate() {
                    cards = cards.push(chart_card(app, tr, i + 1, tracks, i));
                }
                content = content.push(
                    scrollable(cards)
                        .direction(scrollable::Direction::Horizontal(
                            scrollable::Scrollbar::new().width(6).scroller_width(6),
                        ))
                        .style(theme::scrollable_style(p))
                        .width(Length::Fill),
                );
            }
        }
    }

    // Lo más escuchado por género
    content = content.push(section_header(p, "Lo más escuchado por género", None));

    let mut chips = row![].spacing(8);
    for (label, _q) in EXPLORE_GENRES {
        let active = app.explore_genre_label == *label;
        chips = chips.push(
            button(text(*label).size(13))
                .padding([7, 14])
                .style(theme::genre_chip_btn(p, active))
                .on_press(Message::LoadExploreGenre((*label).to_string())),
        );
    }
    content = content.push(
        scrollable(chips)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ))
            .style(theme::scrollable_style(p))
            .width(Length::Fill),
    );

    if app.explore_genre_loading {
        content = content.push(
            text(format!("Buscando lo más escuchado de {}…", app.explore_genre_label))
                .size(12)
                .color(p.dim),
        );
    } else if let Some(ref err) = app.explore_genre_error {
        content = content.push(
            text(format!("No se pudo cargar: {}", truncate_str(err, 120)))
                .size(12)
                .color(p.danger),
        );
    } else if !app.explore_genre_results.is_empty() {
        let mut res_col = column![].spacing(4).width(Length::Fill);
        for res in &app.explore_genre_results {
            res_col = res_col.push(yt_result_row(app, res));
        }
        content = content.push(res_col);
    }

    scrollable(container(content).padding([4, 32]).width(Length::Fill))
        .height(Length::Fill)
        .style(theme::scrollable_style(p))
        .into()
}

pub fn chart_card<'a>(
    app: &'a PuquichuApp,
    track: &'a ChartTrack,
    rank: usize,
    all_tracks: &'a [ChartTrack],
    idx: usize,
) -> Element<'a, Message> {
    let p = app.palette();
    let in_lib = app.match_in_library(track).is_some();

    let rank_badge = container(
        text(rank.to_string())
            .size(12)
            .color(if rank <= 3 { p.gold } else { Color::WHITE }),
    )
    .padding([3, 9])
    .style(|_| container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.72))),
        border: Border {
            radius: iced::border::Radius::from(11.0),
            ..Default::default()
        },
        ..Default::default()
    });

    let mut top_badges = row![rank_badge].align_y(Alignment::Center);
    if in_lib {
        top_badges = top_badges.push(Space::with_width(Length::Fill)).push(
            container(icon_svg(Icon::Check, p.on_accent, 14.0))
                .width(Length::Fixed(22.0))
                .height(Length::Fixed(22.0))
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(move |_| container::Style {
                    background: Some(Background::Color(p.accent)),
                    border: Border {
                        radius: iced::border::Radius::from(11.0),
                        ..Default::default()
                    },
                    ..Default::default()
                }),
        );
    }

    let art_stack = stack![
        artwork_box(&track.cover, "Otros", 140, 10),
        container(top_badges)
            .width(Length::Fixed(140.0))
            .padding(6),
    ];

    button(
        column![
            art_stack,
            Space::with_height(8),
            text(truncate_str(&track.title, 18)).size(13).color(p.text),
            text(truncate_str(&track.artist, 20)).size(12).color(p.muted),
        ]
        .width(Length::Fixed(140.0)),
    )
    .padding(10)
    .style(theme::card_hover_btn(p))
    .on_press(Message::PlayChartTrack(
        track.clone(),
        all_tracks.to_vec(),
        idx,
    ))
    .into()
}
