//! Teclas multimedia globales en Windows (Win32 RegisterHotKey) y AppUserModelID.

use crate::platform::MediaCommand;
use std::sync::mpsc;
use tokio::sync::broadcast;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE,
    VK_MEDIA_PREV_TRACK, VK_MEDIA_STOP,
};
use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

pub fn set_app_user_model_id() {
    let mut wide: Vec<u16> = "LUISFTEC.Puquichu".encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
    }
}

pub fn spawn_win_media_keys(cmd_tx: broadcast::Sender<MediaCommand>) -> bool {
    let (ready_tx, ready_rx) = mpsc::channel::<bool>();
    let _ = std::thread::Builder::new()
        .name("puquichu-winmedia".to_string())
        .spawn(move || unsafe {
            let bindings = [
                (0x5001, VK_MEDIA_PLAY_PAUSE as u32),
                (0x5002, VK_MEDIA_NEXT_TRACK as u32),
                (0x5003, VK_MEDIA_PREV_TRACK as u32),
                (0x5004, VK_MEDIA_STOP as u32),
            ];
            let mut registered = Vec::new();
            for (id, vk) in bindings {
                if RegisterHotKey(std::ptr::null_mut(), id, MOD_NOREPEAT, vk) != 0 {
                    registered.push(id);
                }
            }
            let ok = !registered.is_empty();
            let _ = ready_tx.send(ok);
            if !ok {
                return;
            }
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                if msg.message == WM_HOTKEY {
                    let cmd = match msg.wParam as i32 {
                        0x5001 => Some(MediaCommand::PlayPause),
                        0x5002 => Some(MediaCommand::Next),
                        0x5003 => Some(MediaCommand::Previous),
                        0x5004 => Some(MediaCommand::Stop),
                        _ => None,
                    };
                    if let Some(c) = cmd {
                        let _ = cmd_tx.send(c);
                    }
                }
            }
            for id in registered {
                let _ = UnregisterHotKey(std::ptr::null_mut(), id);
            }
        });

    ready_rx
        .recv_timeout(std::time::Duration::from_millis(500))
        .unwrap_or(false)
}
