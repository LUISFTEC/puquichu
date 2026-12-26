//! Iconos vectoriales 24x24 de Puquichu (SVGs embebidos en memoria: < 8 KB totales de RAM).

use iced::widget::svg;
use iced::{Color, Length};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Home,
    Compass,
    Library,
    Heart,
    HeartFill,
    Settings,
    Search,
    Play,
    Pause,
    Next,
    Prev,
    Back10,
    Fwd10,
    Shuffle,
    Repeat,
    Volume,
    VolumeLow,
    Mute,
    Speaker,
    Queue,
    Moon,
    Folder,
    Trend,
    Download,
    Cloud,
    Music,
    Eq,
    SlidersV,
    Sprout,
    Edit,
    Trash,
    Check,
    Close,
    Refresh,
    Warning,
    Keyboard,
    WinMin,
    WinMax,
    WinRestore,
    WinClose,
}

fn svg_bytes(icon: Icon) -> &'static [u8] {
    match icon {
        Icon::Home => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3.5 10.5 12 3.5 20.5 10.5"/><polyline points="5.5 9 5.5 20 18.5 20 18.5 9"/><polyline points="10 20 10 14.5 14 14.5 14 20"/></svg>"##,
        Icon::Compass => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><polygon points="15.6 8.4 13.2 13.2 8.4 15.6 10.8 10.8" fill="#fff"/></svg>"##,
        Icon::Library => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"><line x1="5" y1="4" x2="5" y2="20"/><line x1="10" y1="4" x2="10" y2="20"/><line x1="14.5" y1="4.8" x2="19.5" y2="19.2"/></svg>"##,
        Icon::Heart => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20 C6 16 2.5 12.5 3.2 8.6 C3.8 5.2 8.6 3.8 12 7.6 C15.4 3.8 20.2 5.2 20.8 8.6 C21.5 12.5 18 16 12 20 Z"/></svg>"##,
        Icon::HeartFill => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff" stroke="#fff" stroke-width="1.6" stroke-linejoin="round"><path d="M12 20 C6 16 2.5 12.5 3.2 8.6 C3.8 5.2 8.6 3.8 12 7.6 C15.4 3.8 20.2 5.2 20.8 8.6 C21.5 12.5 18 16 12 20 Z"/></svg>"##,
        Icon::Settings => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"><line x1="4" y1="7" x2="11.5" y2="7"/><line x1="17.5" y1="7" x2="20" y2="7"/><circle cx="14" cy="7" r="2.5"/><line x1="4" y1="17" x2="6.5" y2="17"/><line x1="12.5" y1="17" x2="20" y2="17"/><circle cx="9" cy="17" r="2.5"/></svg>"##,
        Icon::Search => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"><circle cx="10.5" cy="10.5" r="6.5"/><line x1="15.5" y1="15.5" x2="20.5" y2="20.5"/></svg>"##,
        Icon::Play => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff" stroke="#fff" stroke-width="1.6" stroke-linejoin="round"><polygon points="7.5 4.5 19.5 12 7.5 19.5"/></svg>"##,
        Icon::Pause => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><rect x="6" y="4.5" width="4.2" height="15" rx="1.2"/><rect x="13.8" y="4.5" width="4.2" height="15" rx="1.2"/></svg>"##,
        Icon::Next => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="5 5 15 12 5 19" fill="#fff"/><line x1="18.5" y1="5" x2="18.5" y2="19"/></svg>"##,
        Icon::Prev => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="19 5 9 12 19 19" fill="#fff"/><line x1="5.5" y1="5" x2="5.5" y2="19"/></svg>"##,
        Icon::Back10 => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4 A8 8 0 1 0 20 12"/><polyline points="14.2 1.8 11.8 4 14.2 6.2"/><line x1="9.5" y1="10" x2="9.5" y2="15"/><circle cx="14" cy="12.5" r="2.2"/></svg>"##,
        Icon::Fwd10 => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4 A8 8 0 1 1 4 12"/><polyline points="9.8 1.8 12.2 4 9.8 6.2"/><line x1="9.5" y1="10" x2="9.5" y2="15"/><circle cx="14" cy="12.5" r="2.2"/></svg>"##,
        Icon::Shuffle => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 17 H6.5 C11 17 12 7 16.5 7 H20"/><path d="M3 7 H6.5 C11 7 12 17 16.5 17 H20"/><polyline points="17.5 4.5 20 7 17.5 9.5"/><polyline points="17.5 14.5 20 17 17.5 19.5"/></svg>"##,
        Icon::Repeat => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 11.5 V9.5 Q4 6.5 7 6.5 H19"/><path d="M20 12.5 V14.5 Q20 17.5 17 17.5 H5"/><polyline points="16.5 4 19 6.5 16.5 9"/><polyline points="7.5 15 5 17.5 7.5 20"/></svg>"##,
        Icon::Volume => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="3.5 9.5 7 9.5 11.5 5.5 11.5 18.5 7 14.5 3.5 14.5" fill="#fff"/><path d="M15 9.2 A4 4 0 0 1 15 14.8"/><path d="M18 6.5 A8 8 0 0 1 18 17.5"/></svg>"##,
        Icon::VolumeLow => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="3.5 9.5 7 9.5 11.5 5.5 11.5 18.5 7 14.5 3.5 14.5" fill="#fff"/><path d="M15 9.2 A4 4 0 0 1 15 14.8"/></svg>"##,
        Icon::Mute => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="3.5 9.5 7 9.5 11.5 5.5 11.5 18.5 7 14.5 3.5 14.5" fill="#fff"/><line x1="15.5" y1="9.5" x2="20.5" y2="14.5"/><line x1="20.5" y1="9.5" x2="15.5" y2="14.5"/></svg>"##,
        Icon::Speaker => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"><rect x="6" y="2.5" width="12" height="19" rx="2.5"/><circle cx="12" cy="13.5" r="3.5"/><circle cx="12" cy="6" r="1" fill="#fff"/></svg>"##,
        Icon::Queue => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="4" y1="6" x2="17" y2="6"/><line x1="4" y1="11" x2="17" y2="11"/><line x1="4" y1="16" x2="11" y2="16"/><polygon points="14.5 13.8 20 16.8 14.5 19.8" fill="#fff"/></svg>"##,
        Icon::Moon => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 14.5 A8.5 8.5 0 1 1 9.5 4 A6.8 6.8 0 0 0 20 14.5 Z"/></svg>"##,
        Icon::Folder => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7 Q3 5 5 5 H9.5 L11.5 7.5 H19 Q21 7.5 21 9.5 V17 Q21 19 19 19 H5 Q3 19 3 17 Z"/></svg>"##,
        Icon::Trend => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 17 9 11 13 15 21 7"/><polyline points="15.5 7 21 7 21 12.5"/></svg>"##,
        Icon::Download => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="12" y1="4" x2="12" y2="15"/><polyline points="7.5 10.5 12 15 16.5 10.5"/><line x1="5" y1="19.5" x2="19" y2="19.5"/></svg>"##,
        Icon::Cloud => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 18.5 C3.5 18.5 2.5 13.5 6 12.5 C6 8 11 6 13.5 9 C15 7.5 18.5 8.5 18 11.5 C21.5 12 21.5 18.5 17.5 18.5 Z"/></svg>"##,
        Icon::Music => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><ellipse cx="7.5" cy="17" rx="3" ry="2.5" fill="#fff"/><ellipse cx="16.5" cy="15" rx="3" ry="2.5" fill="#fff"/><polyline points="10.5 17 10.5 5.5 19.5 3.5 19.5 15"/></svg>"##,
        Icon::Eq => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><rect x="4" y="9" width="3.4" height="11" rx="1"/><rect x="10.3" y="4" width="3.4" height="16" rx="1"/><rect x="16.6" y="12" width="3.4" height="8" rx="1"/></svg>"##,
        Icon::SlidersV => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"><line x1="6" y1="4" x2="6" y2="20"/><circle cx="6" cy="15" r="2.2" fill="#fff"/><line x1="12" y1="4" x2="12" y2="20"/><circle cx="12" cy="8" r="2.2" fill="#fff"/><line x1="18" y1="4" x2="18" y2="20"/><circle cx="18" cy="13" r="2.2" fill="#fff"/></svg>"##,
        Icon::Sprout => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round"><path d="M12 21 Q11.2 12 13.2 3.5"/><path d="M11.2 21 Q9 13.5 3.8 8.5"/><path d="M12.8 21 Q15.2 14.5 20.5 10.5"/><line x1="7" y1="21" x2="17" y2="21"/></svg>"##,
        Icon::Edit => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="4 20 4.6 16 15.5 5.1 18.9 8.5 8 19.4"/><line x1="13.3" y1="7.3" x2="16.7" y2="10.7"/></svg>"##,
        Icon::Trash => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="4" y1="6.5" x2="20" y2="6.5"/><polyline points="9 6.5 9.6 4 14.4 4 15 6.5"/><polyline points="6 6.5 7 20 17 20 18 6.5"/><line x1="10" y1="10.5" x2="10" y2="16.5"/><line x1="14" y1="10.5" x2="14" y2="16.5"/></svg>"##,
        Icon::Check => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="5 12.5 10 17 19 7.5"/></svg>"##,
        Icon::Close => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"><line x1="6.5" y1="6.5" x2="17.5" y2="17.5"/><line x1="17.5" y1="6.5" x2="6.5" y2="17.5"/></svg>"##,
        Icon::Refresh => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 5.5 A7.5 7.5 0 1 0 19.5 12"/><polyline points="15.5 2.5 16 6.5 12 7"/></svg>"##,
        Icon::Warning => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 3.5 21 19.5 3 19.5"/><line x1="12" y1="9.5" x2="12" y2="13.5"/><circle cx="12" cy="16.8" r="0.8" fill="#fff"/></svg>"##,
        Icon::Keyboard => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round"><rect x="2.5" y="6" width="19" height="12" rx="2.5"/><circle cx="6.5" cy="10" r="0.9" fill="#fff"/><circle cx="10" cy="10" r="0.9" fill="#fff"/><circle cx="13.5" cy="10" r="0.9" fill="#fff"/><circle cx="17" cy="10" r="0.9" fill="#fff"/><line x1="7.5" y1="14.5" x2="16.5" y2="14.5"/></svg>"##,
        Icon::WinMin => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.4" stroke-linecap="round"><line x1="6.5" y1="12.5" x2="17.5" y2="12.5"/></svg>"##,
        Icon::WinMax => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.4"><rect x="6.5" y="6.5" width="11" height="11" rx="1.5"/></svg>"##,
        Icon::WinRestore => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><rect x="6.5" y="9" width="8.5" height="8.5" rx="1.2"/><polyline points="9 9 9 6.5 17.5 6.5 17.5 15 15 15"/></svg>"##,
        Icon::WinClose => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.5" stroke-linecap="round"><line x1="7" y1="7" x2="17" y2="17"/><line x1="17" y1="7" x2="7" y2="17"/></svg>"##,
    }
}

pub fn icon_svg<'a>(icon: Icon, color: Color, size: f32) -> svg::Svg<'a> {
    svg(svg::Handle::from_memory(svg_bytes(icon)))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(color) })
}

const BRAND_LOGO_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40">
<defs>
  <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0%" stop-color="#86cf4a"/>
    <stop offset="100%" stop-color="#d8ad55"/>
  </linearGradient>
</defs>
<rect width="40" height="40" rx="11" fill="url(#g)"/>
<g transform="translate(8,8)" fill="none" stroke="#10170a" stroke-width="2.4" stroke-linecap="round">
  <path d="M12 21 Q11.2 12 13.2 3.5"/>
  <path d="M11.2 21 Q9 13.5 3.8 8.5"/>
  <path d="M12.8 21 Q15.2 14.5 20.5 10.5"/>
  <line x1="7" y1="21" x2="17" y2="21"/>
</g>
</svg>"##;

pub fn brand_logo<'a>(size: f32) -> svg::Svg<'a> {
    svg(svg::Handle::from_memory(BRAND_LOGO_SVG))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
}
