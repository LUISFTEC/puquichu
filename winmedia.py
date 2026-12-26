"""Puquichu — teclas multimedia globales en Windows (▶ ⏭ ⏮ ⏹).

Equivalente ligero de MPRIS para Windows: usa RegisterHotKey de Win32
(sin dependencias externas) para que las teclas multimedia del teclado
funcionen aunque Puquichu no tenga el foco.
"""
import sys

from PyQt6.QtCore import QAbstractNativeEventFilter, QTimer
from PyQt6.QtWidgets import QApplication

WM_HOTKEY = 0x0312
MOD_NOREPEAT = 0x4000

VK_MEDIA_NEXT_TRACK = 0xB0
VK_MEDIA_PREV_TRACK = 0xB1
VK_MEDIA_STOP = 0xB2
VK_MEDIA_PLAY_PAUSE = 0xB3


class WinMediaKeys(QAbstractNativeEventFilter):
    """Escucha teclas multimedia globales en Windows vía Win32 RegisterHotKey."""

    def __init__(self, app_window):
        super().__init__()
        self.app_window = app_window
        self._registered: list[int] = []
        self._handlers: dict[int, object] = {}
        self.ok = False

        if not sys.platform.startswith("win"):
            return
        try:
            import ctypes
            from ctypes import wintypes

            class _MSG(ctypes.Structure):
                _fields_ = [
                    ("hwnd", wintypes.HWND),
                    ("message", wintypes.UINT),
                    ("wParam", wintypes.WPARAM),
                    ("lParam", wintypes.LPARAM),
                    ("time", wintypes.DWORD),
                    ("pt", wintypes.POINT),
                ]

            self._ctypes = ctypes
            self._msg_cls = _MSG
            self._user32 = ctypes.windll.user32

            bindings = [
                (0x5001, VK_MEDIA_PLAY_PAUSE, self.app_window.toggle_play_pause),
                (0x5002, VK_MEDIA_NEXT_TRACK, lambda: self.app_window.play_next_song()),
                (0x5003, VK_MEDIA_PREV_TRACK, self.app_window.play_previous_song),
                (0x5004, VK_MEDIA_STOP, self._stop_if_playing),
            ]
            for hk_id, vk, handler in bindings:
                if self._user32.RegisterHotKey(None, hk_id, MOD_NOREPEAT, vk):
                    self._registered.append(hk_id)
                    self._handlers[hk_id] = handler

            if self._registered:
                qapp = QApplication.instance()
                if qapp is not None:
                    qapp.installNativeEventFilter(self)
                    self.ok = True
        except Exception:
            self.stop()

    def _stop_if_playing(self):
        if self.app_window.player.is_playing():
            self.app_window.toggle_play_pause()

    def nativeEventFilter(self, event_type, message):
        if event_type in (b"windows_generic_MSG", b"windows_dispatcher_MSG"):
            try:
                msg = self._msg_cls.from_address(int(message))
                if msg.message == WM_HOTKEY:
                    handler = self._handlers.get(int(msg.wParam))
                    if handler is not None:
                        QTimer.singleShot(0, handler)
                        return True, 0
            except Exception:
                pass
        return False, 0

    def stop(self):
        try:
            qapp = QApplication.instance()
            if qapp is not None and self.ok:
                qapp.removeNativeEventFilter(self)
        except Exception:
            pass
        if getattr(self, "_user32", None) is not None:
            for hk_id in self._registered:
                try:
                    self._user32.UnregisterHotKey(None, hk_id)
                except Exception:
                    pass
        self._registered.clear()
        self._handlers.clear()
        self.ok = False
