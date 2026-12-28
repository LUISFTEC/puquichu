//! Popups flotantes (cola, salida de audio, temporizador sueño, menú de canción) y diálogos modales.

use crate::genre::{display_title, plural, GENRES_LIST};
use crate::ui::icons::{icon_svg, Icon};
use crate::ui::theme;
use crate::ui::{divider, truncate_str, ActiveDialog, ActivePopup, Message, PuquichuApp};
use iced::widget::{
    button, column, container, mouse_area, pick_list, row, scrollable, stack, text, text_input,
    Space,
};
use iced::{Alignment, Element, Length};
use std::time::Instant;

pub fn view_popup(app: &PuquichuApp) -> Option<Element<'_, Message>> {
    let p = app.palette();
    let card: Element<'_, Message> = match &app.popup {
        ActivePopup::None => return None,
        ActivePopup::Queue => {
            let mut col = column![
                row![
                    icon_svg(Icon::Queue, p.accent, 16.0),
                    text("A continuación").size(14).color(p.text),
                    Space::with_width(Length::Fill),
                    button(icon_svg(Icon::Close, p.muted, 14.0))
                        .padding(4)
                        .style(theme::player_icon_btn(p))
                        .on_press(Message::ClosePopup),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                divider(p),
            ]
            .spacing(8);

            if app.up_next.is_empty() {
                col = col.push(
                    text("La cola está vacía.\nUsa el menú ⋮ de cualquier canción para añadirla.")
                        .size(12)
                        .color(p.muted),
                );
            } else {
                let mut items = column![].spacing(4);
                for (i, &sid) in app.up_next.iter().enumerate() {
                    if let Some(s) = app.all_songs.iter().find(|x| x.id == sid) {
                        let label = format!(
                            "{}. {}",
                            i + 1,
                            truncate_str(&display_title(&s.title, &s.artist), 34)
                        );
                        items = items.push(
                            button(text(label).size(13).color(p.text))
                                .width(Length::Fill)
                                .padding([7, 10])
                                .style(theme::row_hover_btn(p, false))
                                .on_press(Message::PlayFromQueue(i)),
                        );
                    }
                }
                col = col.push(
                    scrollable(items)
                        .height(Length::Shrink)
                        .style(theme::scrollable_style(p)),
                );
                col = col.push(divider(p));
                col = col.push(
                    button(text("Vaciar cola").size(12).color(p.danger))
                        .padding([6, 12])
                        .style(theme::danger_btn(p))
                        .on_press(Message::ClearQueue),
                );
            }
            container(col)
                .width(Length::Fixed(320.0))
                .max_height(360.0)
                .padding(14)
                .style(theme::popup_card(p))
                .into()
        }

        ActivePopup::AudioOutput => {
            let mut col = column![
                row![
                    icon_svg(Icon::Speaker, p.accent, 16.0),
                    text("Salida de audio").size(14).color(p.text),
                    Space::with_width(Length::Fill),
                    button(icon_svg(Icon::Close, p.muted, 14.0))
                        .padding(4)
                        .style(theme::player_icon_btn(p))
                        .on_press(Message::ClosePopup),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                divider(p),
            ]
            .spacing(6);

            let is_default = app.settings.audio_device.is_empty();
            col = col.push(
                button(
                    row![
                        text(if is_default { "✓ " } else { "   " })
                            .size(13)
                            .color(p.accent),
                        text("Predeterminada del sistema").size(13).color(p.text),
                    ]
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([8, 10])
                .style(theme::row_hover_btn(p, is_default))
                .on_press(Message::SelectAudioDevice(String::new(), String::new())),
            );

            for dev in &app.output_devices {
                let active = app.settings.audio_device == dev.id;
                col = col.push(
                    button(
                        row![
                            text(if active { "✓ " } else { "   " })
                                .size(13)
                                .color(p.accent),
                            text(truncate_str(&dev.name, 34)).size(13).color(p.text),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([8, 10])
                    .style(theme::row_hover_btn(p, active))
                    .on_press(Message::SelectAudioDevice(dev.id.clone(), dev.name.clone())),
                );
            }

            container(col)
                .width(Length::Fixed(330.0))
                .padding(14)
                .style(theme::popup_card(p))
                .into()
        }

        ActivePopup::SleepTimer => {
            let mut col = column![
                row![
                    icon_svg(Icon::Moon, p.accent, 16.0),
                    text("Temporizador para dormir").size(14).color(p.text),
                    Space::with_width(Length::Fill),
                    button(icon_svg(Icon::Close, p.muted, 14.0))
                        .padding(4)
                        .style(theme::player_icon_btn(p))
                        .on_press(Message::ClosePopup),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                divider(p),
            ]
            .spacing(6);

            if let Some(deadline) = app.sleep_deadline {
                let rem_min = deadline
                    .saturating_duration_since(Instant::now())
                    .as_secs()
                    .div_ceil(60);
                col = col.push(
                    text(format!("Activo: pausa en ~{rem_min} min"))
                        .size(12)
                        .color(p.accent_hi),
                );
            } else if app.sleep_end_of_track {
                col = col.push(
                    text("Activo: pausa al terminar esta canción")
                        .size(12)
                        .color(p.accent_hi),
                );
            }

            for mins in [15u64, 30, 45, 60] {
                col = col.push(
                    button(text(format!("{mins} minutos")).size(13).color(p.text))
                        .width(Length::Fill)
                        .padding([8, 10])
                        .style(theme::row_hover_btn(p, false))
                        .on_press(Message::SetSleepMinutes(Some(mins))),
                );
            }
            col = col.push(
                button(text("Al terminar esta canción").size(13).color(p.text))
                    .width(Length::Fill)
                    .padding([8, 10])
                    .style(theme::row_hover_btn(p, app.sleep_end_of_track))
                    .on_press(Message::SetSleepEndOfTrack),
            );
            if app.sleep_deadline.is_some() || app.sleep_end_of_track {
                col = col.push(divider(p));
                col = col.push(
                    button(text("Desactivar temporizador").size(12).color(p.danger))
                        .width(Length::Fill)
                        .padding([7, 10])
                        .style(theme::danger_btn(p))
                        .on_press(Message::SetSleepMinutes(None)),
                );
            }

            container(col)
                .width(Length::Fixed(270.0))
                .padding(14)
                .style(theme::popup_card(p))
                .into()
        }

        ActivePopup::SongMenu(sid) => {
            let sid = *sid;
            let song = app.all_songs.iter().find(|s| s.id == sid);
            let title = song
                .map(|s| truncate_str(&display_title(&s.title, &s.artist), 28))
                .unwrap_or_else(|| "Canción".to_string());
            let fav = song.map(|s| s.favorite).unwrap_or(false);

            let menu_item = |icon: Icon, label: &'static str, msg: Message, danger: bool| {
                button(
                    row![
                        icon_svg(icon, if danger { p.danger } else { p.muted }, 16.0),
                        text(label)
                            .size(13)
                            .color(if danger { p.danger } else { p.text }),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([8, 10])
                .style(theme::row_hover_btn(p, false))
                .on_press(msg)
            };

            let col = column![
                row![
                    text(title).size(13).color(p.accent_hi),
                    Space::with_width(Length::Fill),
                    button(icon_svg(Icon::Close, p.muted, 14.0))
                        .padding(4)
                        .style(theme::player_icon_btn(p))
                        .on_press(Message::ClosePopup),
                ]
                .align_y(Alignment::Center),
                divider(p),
                menu_item(Icon::Play, "Reproducir ahora", Message::PlayLocalSong(sid), false),
                menu_item(Icon::Music, "Ver página de la canción", Message::OpenSongPage(Some(sid)), false),
                menu_item(Icon::Queue, "Reproducir a continuación", Message::AddToQueue(sid, true), false),
                menu_item(Icon::Queue, "Añadir a la cola", Message::AddToQueue(sid, false), false),
                menu_item(
                    if fav { Icon::HeartFill } else { Icon::Heart },
                    if fav { "Quitar de favoritas" } else { "Me gusta" },
                    Message::ToggleFavorite(sid),
                    false,
                ),
                divider(p),
                menu_item(Icon::Edit, "Editar información", Message::OpenEditDialog(sid), false),
                menu_item(Icon::Folder, "Abrir en la carpeta", Message::OpenSongFolder(Some(sid)), false),
                divider(p),
                menu_item(Icon::Trash, "Eliminar canción…", Message::AskDeleteSong(sid), true),
            ]
            .spacing(4);

            container(col)
                .width(Length::Fixed(270.0))
                .padding(12)
                .style(theme::popup_card(p))
                .into()
        }
    };

    // Fondo transparente que cierra al pulsar FUERA; la tarjeta absorbe sus propios clics para no cerrarse
    let backdrop = mouse_area(Space::new(Length::Fill, Length::Fill)).on_press(Message::ClosePopup);
    let aligned = container(mouse_area(card).on_press(Message::Noop))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::End)
        .align_y(Alignment::End)
        .padding(iced::Padding {
            top: 20.0,
            right: 26.0,
            bottom: 98.0,
            left: 20.0,
        });

    Some(
        stack![backdrop, aligned]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    )
}

pub fn view_dialog(app: &PuquichuApp) -> Option<Element<'_, Message>> {
    let p = app.palette();

    let card: Element<'_, Message> = match &app.dialog {
        ActiveDialog::None => return None,
        ActiveDialog::Message {
            title,
            body,
            is_error,
        } => {
            let icon = if *is_error { Icon::Warning } else { Icon::Check };
            let ic_color = if *is_error { p.danger } else { p.accent_hi };
            let col = column![
                row![
                    container(icon_svg(icon, ic_color, 20.0))
                        .width(Length::Fixed(38.0))
                        .height(Length::Fixed(38.0))
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .style(theme::icon_tile_box(p)),
                    text(title.as_str()).size(19).color(p.text),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                text(body.as_str()).size(13).color(p.muted),
                row![
                    Space::with_width(Length::Fill),
                    button(text("Entendido").size(13).color(p.on_accent))
                        .padding([8, 20])
                        .style(theme::primary_btn(p))
                        .on_press(Message::CloseDialog),
                ],
            ]
            .spacing(14);

            container(col)
                .width(Length::Fixed(460.0))
                .padding([24, 26])
                .style(theme::dialog_card(p))
                .into()
        }

        ActiveDialog::EditSong {
            title,
            artist,
            genre,
            ..
        } => {
            let genre_opts: Vec<String> = GENRES_LIST.iter().map(|g| (*g).to_string()).collect();
            let col = column![
                row![
                    container(icon_svg(Icon::Edit, p.accent_hi, 20.0))
                        .width(Length::Fixed(38.0))
                        .height(Length::Fixed(38.0))
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .style(theme::icon_tile_box(p)),
                    text("Editar información").size(19).color(p.text),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                text("TÍTULO").size(11).color(p.dim),
                text_input("Título", title)
                    .on_input(Message::EditTitleChanged)
                    .padding([8, 12])
                    .size(13)
                    .style(theme::settings_input_style(p)),
                text("ARTISTA").size(11).color(p.dim),
                text_input("Artista", artist)
                    .on_input(Message::EditArtistChanged)
                    .padding([8, 12])
                    .size(13)
                    .style(theme::settings_input_style(p)),
                text("GÉNERO").size(11).color(p.dim),
                pick_list(genre_opts, Some(genre.clone()), Message::EditGenreChanged)
                    .width(Length::Fill)
                    .padding([8, 12])
                    .text_size(13)
                    .style(theme::pick_list_style(p))
                    .menu_style(theme::pick_list_menu_style(p)),
                Space::with_height(4),
                row![
                    Space::with_width(Length::Fill),
                    button(text("Cancelar").size(13))
                        .padding([8, 16])
                        .style(theme::secondary_btn(p))
                        .on_press(Message::CloseDialog),
                    button(text("Guardar").size(13).color(p.on_accent))
                        .padding([8, 20])
                        .style(theme::primary_btn(p))
                        .on_press(Message::SaveEditDialog),
                ]
                .spacing(8),
            ]
            .spacing(10);

            container(col)
                .width(Length::Fixed(460.0))
                .padding([24, 26])
                .style(theme::dialog_card(p))
                .into()
        }

        ActiveDialog::ConfirmDelete { song_id, title } => {
            let sid = *song_id;
            let col = column![
                row![
                    container(icon_svg(Icon::Warning, p.danger, 20.0))
                        .width(Length::Fixed(38.0))
                        .height(Length::Fixed(38.0))
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .style(theme::icon_tile_box(p)),
                    text("Eliminar canción").size(19).color(p.text),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                text(format!(
                    "¿Qué quieres hacer con «{title}»?\nPuedes quitarla solo de la biblioteca o borrar también el archivo del disco."
                ))
                .size(13)
                .color(p.muted),
                row![
                    Space::with_width(Length::Fill),
                    button(text("Cancelar").size(13))
                        .padding([8, 14])
                        .style(theme::secondary_btn(p))
                        .on_press(Message::CloseDialog),
                    button(text("Solo quitar").size(13))
                        .padding([8, 14])
                        .style(theme::secondary_btn(p))
                        .on_press(Message::ConfirmDeleteSong(sid, false)),
                    button(text("Borrar del disco").size(13).color(p.danger))
                        .padding([8, 16])
                        .style(theme::danger_btn(p))
                        .on_press(Message::ConfirmDeleteSong(sid, true)),
                ]
                .spacing(8),
            ]
            .spacing(14);

            container(col)
                .width(Length::Fixed(480.0))
                .padding([24, 26])
                .style(theme::dialog_card(p))
                .into()
        }

        ActiveDialog::ConfirmMissing { missing } => {
            let ids: Vec<i64> = missing.iter().map(|(id, _, _)| *id).collect();
            let mut lines: Vec<String> = missing
                .iter()
                .take(8)
                .map(|(_, title, _)| format!("• {}", display_title(title, "")))
                .collect();
            if missing.len() > 8 {
                lines.push(format!("…y {} más", missing.len() - 8));
            }
            let body = format!(
                "Estos archivos ya no están en el disco:\n\n{}\n\n¿Quitarlas de la biblioteca?",
                lines.join("\n")
            );
            let col = column![
                row![
                    container(icon_svg(Icon::Warning, p.gold, 20.0))
                        .width(Length::Fixed(38.0))
                        .height(Length::Fixed(38.0))
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .style(theme::icon_tile_box(p)),
                    text(plural(missing.len(), "canción perdida", "canciones perdidas"))
                        .size(19)
                        .color(p.text),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                text(body).size(13).color(p.muted),
                row![
                    Space::with_width(Length::Fill),
                    button(text("Ahora no").size(13))
                        .padding([8, 16])
                        .style(theme::secondary_btn(p))
                        .on_press(Message::CloseDialog),
                    button(text("Quitar de la biblioteca").size(13).color(p.on_accent))
                        .padding([8, 18])
                        .style(theme::primary_btn(p))
                        .on_press(Message::RemoveMissingFiles(ids)),
                ]
                .spacing(8),
            ]
            .spacing(14);

            container(col)
                .width(Length::Fixed(470.0))
                .padding([24, 26])
                .style(theme::dialog_card(p))
                .into()
        }
    };

    Some(
        container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(theme::dialog_backdrop())
            .into(),
    )
}
