//! Página Ajustes: estación Puquy/Ichu, almacenamiento, organización, sonido, mantenimiento y atajos.

use crate::config::APP_VERSION;
use crate::ui::icons::{icon_svg, Icon};
use crate::ui::theme::{self, Palette, GOLD_ICHU, GREEN_PUQUY};
use crate::ui::{
    data_dir_display, divider, toggle_switch, AudioFormatOpt, Message, PuquichuApp, SHORTCUTS_HELP,
};
use iced::widget::{
    button, column, container, pick_list, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Background, Border, Color, Element, Length};

pub fn view(app: &PuquichuApp) -> Element<'_, Message> {
    let p = app.palette();

    let header = column![
        text("Ajustes").size(30).color(p.text),
        text("Apariencia, dónde se guarda tu música, cómo se organiza y cómo suena.")
            .size(13)
            .color(p.muted),
    ]
    .spacing(4);

    // 1. Estación del tema
    let season_row = row![
        season_option(
            p,
            "Automático",
            "según el mes",
            Some(GREEN_PUQUY),
            Some(GOLD_ICHU),
            app.settings.season_theme == "auto",
            Message::SetSeasonTheme("auto".to_string()),
        ),
        season_option(
            p,
            "Puquy",
            "temporada de lluvias",
            Some(GREEN_PUQUY),
            None,
            app.settings.season_theme == "puquy",
            Message::SetSeasonTheme("puquy".to_string()),
        ),
        season_option(
            p,
            "Ichu",
            "temporada seca",
            Some(GOLD_ICHU),
            None,
            app.settings.season_theme == "ichu",
            Message::SetSeasonTheme("ichu".to_string()),
        ),
    ]
    .spacing(10)
    .width(Length::Fill);

    let card_season = settings_card(
        p,
        Icon::Sprout,
        "Estación del tema",
        "Los colores de Puquichu vienen del campo: el verde del pasto que brota con las lluvias (puquy) y el dorado del ichu en la temporada seca.",
        vec![season_row.into()],
    );

    // 2. Almacenamiento
    let dir_row = row![
        text_input("", &app.settings.download_dir)
            .padding([8, 12])
            .size(13)
            .width(Length::Fill)
            .style(theme::settings_input_style(p)),
        button(text("Cambiar carpeta").size(13))
            .padding([8, 16])
            .style(theme::secondary_btn(p))
            .on_press(Message::ChooseDownloadDir),
        button(
            row![
                icon_svg(Icon::Folder, p.text, 15.0),
                text("Abrir").size(13),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([8, 16])
        .style(theme::secondary_btn(p))
        .on_press(Message::OpenDownloadDir),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let import_btn = button(
        row![
            icon_svg(Icon::Download, p.text, 15.0),
            text("Importar carpeta").size(13),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([8, 16])
    .style(theme::secondary_btn(p))
    .on_press(Message::ImportMusicFolder);

    let card_storage = settings_card(
        p,
        Icon::Folder,
        "Almacenamiento",
        "Carpeta donde se guardan las canciones descargadas.",
        vec![
            dir_row.into(),
            settings_row(
                p,
                "Importar canciones existentes",
                "Añade los MP3, M4A, FLAC, OGG… que ya tengas en tu equipo.",
                Some(import_btn.into()),
            ),
        ],
    );

    // 3. Organización por género
    let org_btn = button(text("Ordenar ahora").size(13).color(p.on_accent))
        .padding([9, 18])
        .style(theme::primary_btn(p))
        .on_press(Message::TriggerReorganize);

    let card_org = settings_card(
        p,
        Icon::Library,
        "Organización por género",
        "Clasifica automáticamente (Reggaeton, Rock, Pop, Andina…) y ordena los archivos.",
        vec![
            settings_row(
                p,
                "Subcarpetas por género",
                "Guarda cada canción en Reggaeton/, Rock/, Pop/, Andina - Folklore/…",
                Some(toggle_switch(
                    p,
                    app.settings.organize_by_genre,
                    Message::ToggleOrganizeByGenre,
                )),
            ),
            settings_row(
                p,
                "Nombres de archivo limpios",
                "Usa el título real de la canción en vez del código de YouTube.",
                Some(toggle_switch(
                    p,
                    app.settings.clean_filenames,
                    Message::ToggleCleanFilenames,
                )),
            ),
            settings_row(
                p,
                "Reclasificar toda la biblioteca",
                "Vuelve a detectar géneros y mueve los archivos a su carpeta.",
                Some(org_btn.into()),
            ),
        ],
    );

    // 4. Sonido y reproducción
    let listen_row = row![
        mode_option(
            p,
            Icon::Download,
            "Escuchar y guardar (recomendado)",
            "Suena al instante y queda en tu equipo: la próxima vez sin internet",
            app.settings.listen_mode == "save",
            Message::SetListenMode("save".to_string()),
        ),
        mode_option(
            p,
            Icon::Cloud,
            "Solo en línea",
            "No ocupa espacio; necesita internet cada vez",
            app.settings.listen_mode == "stream",
            Message::SetListenMode("stream".to_string()),
        ),
    ]
    .spacing(10)
    .width(Length::Fill);

    let fmt_picker = pick_list(
        AudioFormatOpt::ALL,
        Some(AudioFormatOpt::from_code(&app.settings.audio_format)),
        Message::SetAudioFormat,
    )
    .width(Length::Fixed(340.0))
    .padding([8, 12])
    .text_size(13)
    .style(theme::pick_list_style(p))
    .menu_style(theme::pick_list_menu_style(p));

    let card_sound = settings_card(
        p,
        Icon::SlidersV,
        "Sonido y reproducción",
        "Cómo se escucha y con qué calidad se guarda.",
        vec![
            settings_row(
                p,
                "Modo de escucha",
                "Al tocar una canción de internet siempre suena al instante. Tú decides si además se guarda.",
                None,
            ),
            listen_row.into(),
            settings_row(
                p,
                "Calidad al guardar",
                "YouTube da como máximo Opus ~135-160 kbps; se guarda tal cual, sin perder calidad.",
                Some(fmt_picker.into()),
            ),
            settings_row(
                p,
                "Reproducción continua",
                "Pasa a la siguiente canción al terminar.",
                Some(toggle_switch(
                    p,
                    app.settings.auto_next,
                    Message::ToggleAutoNext,
                )),
            ),
            settings_row(
                p,
                "Notificaciones de escritorio",
                "Avisa qué canción empieza y cuándo termina una descarga.",
                Some(toggle_switch(
                    p,
                    app.settings.notifications,
                    Message::ToggleNotifications,
                )),
            ),
        ],
    );

    // 5. Mantenimiento
    let ytdlp_title = match &app.ytdlp_ver {
        Some(v) => format!("Motor de descargas (yt-dlp {v})"),
        None => "Motor de descargas (yt-dlp)".to_string(),
    };
    let ytdlp_btn = button(
        row![
            icon_svg(Icon::Refresh, p.text, 15.0),
            text(if app.updating_ytdlp {
                "Actualizando…"
            } else {
                "Actualizar"
            })
            .size(13),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([8, 16])
    .style(theme::secondary_btn(p))
    .on_press_maybe((!app.updating_ytdlp).then_some(Message::UpdateYtDlp));

    let missing_btn = button(
        row![
            icon_svg(Icon::Search, p.text, 15.0),
            text("Revisar").size(13),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([8, 16])
    .style(theme::secondary_btn(p))
    .on_press(Message::CheckMissingFiles);

    let card_maint = settings_card(
        p,
        Icon::Refresh,
        "Mantenimiento",
        "Mantén al día el motor de descargas y limpia la biblioteca.",
        vec![
            settings_row(
                p,
                &ytdlp_title,
                "YouTube cambia seguido; si las descargas empiezan a fallar, actualízalo.",
                Some(ytdlp_btn.into()),
            ),
            settings_row(
                p,
                "Canciones perdidas",
                "Busca canciones cuyo archivo ya no existe en el disco.",
                Some(missing_btn.into()),
            ),
            settings_row(
                p,
                &format!("Puquichu {APP_VERSION} (Rust nativo)"),
                &format!("Tus datos se guardan en {}", data_dir_display()),
                None,
            ),
        ],
    );

    // 6. Atajos de teclado
    let mut kbd_grid = column![].spacing(10).width(Length::Fill);
    for pair in SHORTCUTS_HELP.chunks(2) {
        let mut r = row![].spacing(18).width(Length::Fill);
        for &(keys, desc) in pair {
            r = r.push(
                row![
                    container(text(keys).size(12).color(p.text))
                        .width(Length::Fixed(118.0))
                        .padding([4, 8])
                        .align_x(Alignment::Center)
                        .style(theme::kbd_box(p)),
                    text(desc).size(13).color(p.muted),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            );
        }
        kbd_grid = kbd_grid.push(r);
    }

    let card_kbd = settings_card(
        p,
        Icon::Keyboard,
        "Atajos de teclado",
        "Funcionan con la ventana abierta. Las teclas multimedia (▶ ⏭ ⏮) y el control del escritorio funcionan siempre.",
        vec![kbd_grid.into()],
    );

    let content = column![
        header,
        card_season,
        card_storage,
        card_org,
        card_sound,
        card_maint,
        card_kbd,
    ]
    .spacing(18)
    .width(Length::Fill);

    scrollable(container(content).padding([4, 32]).width(Length::Fill))
        .height(Length::Fill)
        .style(theme::scrollable_style(p))
        .into()
}

fn settings_card<'a>(
    p: Palette,
    icon: Icon,
    title: &'a str,
    desc: &'a str,
    children: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    let head = row![
        container(icon_svg(icon, p.accent_hi, 20.0))
            .width(Length::Fixed(38.0))
            .height(Length::Fixed(38.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(theme::icon_tile_box(p)),
        column![
            text(title).size(15).color(p.text),
            text(desc).size(12).color(p.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
    ]
    .spacing(14)
    .align_y(Alignment::Center);

    let mut col = column![head, divider(p)].spacing(14).width(Length::Fill);
    for child in children {
        col = col.push(child);
    }
    container(col)
        .width(Length::Fill)
        .padding([20, 22])
        .style(theme::card_box(p))
        .into()
}

fn settings_row<'a>(
    p: Palette,
    title: &str,
    desc: &str,
    control: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut text_col = column![text(title.to_string()).size(14).color(p.text)].spacing(2);
    if !desc.is_empty() {
        text_col = text_col.push(text(desc.to_string()).size(12).color(p.dim));
    }
    let mut r = row![text_col.width(Length::Fill)]
        .spacing(16)
        .align_y(Alignment::Center);
    if let Some(ctrl) = control {
        r = r.push(ctrl);
    }
    r.into()
}

fn season_option<'a>(
    p: Palette,
    title: &'a str,
    sub: &'a str,
    c1: Option<Color>,
    c2: Option<Color>,
    active: bool,
    msg: Message,
) -> Element<'a, Message> {
    let mut dots = row![].spacing(4).align_y(Alignment::Center);
    if let Some(col1) = c1 {
        dots = dots.push(dot(col1, 14.0));
    }
    if let Some(col2) = c2 {
        dots = dots.push(dot(col2, 14.0));
    }
    button(
        row![
            dots,
            column![
                text(title).size(13).color(p.text),
                text(sub).size(11).color(p.muted),
            ]
            .spacing(2),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([12, 14])
    .style(theme::season_btn(p, active))
    .on_press(msg)
    .into()
}

fn mode_option<'a>(
    p: Palette,
    icon: Icon,
    title: &'a str,
    sub: &'a str,
    active: bool,
    msg: Message,
) -> Element<'a, Message> {
    button(
        row![
            icon_svg(icon, if active { p.accent } else { p.muted }, 20.0),
            column![
                text(title).size(13).color(p.text),
                text(sub).size(11).color(p.muted),
            ]
            .spacing(2)
            .width(Length::Fill),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([12, 14])
    .style(theme::season_btn(p, active))
    .on_press(msg)
    .into()
}

fn dot<'a>(color: Color, size: f32) -> Element<'a, Message> {
    container(Space::new(size, size))
        .style(move |_| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                radius: iced::border::Radius::from(size / 2.0),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}
