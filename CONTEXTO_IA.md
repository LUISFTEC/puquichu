# CONTEXTO PARA AGENTES DE IA (AI HANDOVER)

Lee `README.md` en esta misma carpeta antes de realizar cualquier cambio (sección "Notas para asistentes de IA").

## Resumen
- **Nombre:** Puquichu. Nombre inventado: *puquy* (lluvias, pasto verde) + *ichu* (pasto seco dorado).
- **Tipo:** aplicación nativa de escritorio en **Rust** (`iced` + `tiny-skia` + `symphonia`/`symphonia-opus` + `rusqlite` + `zbus` MPRIS2 + `yt-dlp` bajo demanda + `ffmpeg`). **NO es web.** Publicada para Windows y Linux.
- **Entrada:** `src/main.rs` → `src/config.rs`, `src/db.rs`, `src/genre.rs`, `src/audio/`, `src/services/`, `src/platform/`, `src/ui/`.
- **Consumo de RAM (medido en Linux):** ~53 MB RSS total (~13.7 MB heap privado) vs ~170 MB RSS (~80 MB heap) en Python/PyQt6. Se fuerza `ICED_BACKEND=tiny-skia` para evitar cargar Mesa/Vulkan/LLVM en RAM.
- **Datos:** 100% compatible con la base de datos `puquichu.db` y `settings.json` existentes (modo portable junto al proyecto o instalado en `~/.local/share/puquichu` / `%APPDATA%\Puquichu`).
- **Repositorio:** https://github.com/LUISFTEC/puquichu (público, GPL-3.0). Rama `rust` (migración), rama `main`, etiquetas `vX.Y.Z`.

## Ejecutar y compilar (Rust)
```bash
cargo run --release
# Pruebas unitarias y smoke test:
cargo test
PUQUICHU_SMOKE_TEST=1 ./target/release/puquichu
# Armar .deb (Linux):
packaging/linux/build-deb.sh
```

---

## Estado actual (versión 1.3.0)

- ✅ **Windows (`Puquichu-1.3.0-Setup.exe`)** con Inno Setup, `ffmpeg.exe`/`ffprobe.exe` incluidos, tipografía nativa (`Segoe UI`/`Consolas`), bandeja del sistema y notificaciones Qt, ícono `.ico` multi-resolución y teclas multimedia globales (`winmedia.py`). Armado y probado en limpio en `windows-latest`.
- ✅ **Linux (.deb)** publicado en Releases. GitHub Actions (`.github/workflows/instaladores.yml`) arma y prueba ambos instaladores en Ubuntu 22.04, Ubuntu 24.04 y Windows limpios, y los publica al subir una etiqueta `v*`.
- ✅ Prueba automática: `PUQUICHU_SMOKE_TEST=1` (arranque + tono WebM/Opus sin internet) o `=red` (además búsqueda y audio en línea).
- Lecciones del empaquetado (no repetir errores):
  - **Desde la 1.2 no se usa VLC**: VLC 3 corrige la sincronía audio/video y con Bluetooth descartaba audio y metía ~0,8 s
    de silencio al empezar/adelantar (medido grabando el monitor del parlante). `player.py` usa QtMultimedia (FFmpeg incluido en PyQt6).
  - En Linux se fuerza `QT_AUDIO_BACKEND=pulseaudio`: el backend experimental PipeWire de Qt 6.10 marca el flujo con
    `node.dont-reconnect=true` e impide cambiar de parlante desde el mezclador del sistema (`MOVE_SINK_INPUT`).
  - No incluir `libpulse*` en el paquete: el cliente de sonido se toma del sistema (dependencia `libpulse0`).
  - Armar el paquete con un Python que use el OpenSSL del sistema (no Miniconda): si no, choca con el `libcrypto` del sistema.
  - No cargar otra canción dentro de la señal EndOfMedia de QMediaPlayer (se bloquea): `player.py` la emite diferida.
  - No incluir `libstdc++` ni `libgcc_s`: en distros más nuevas rompen ffmpeg y otras librerías del sistema.
  - Los programas externos (ffmpeg, xdg-open…) deben correr sin el `LD_LIBRARY_PATH` del paquete (ya lo hace `core.py`).
  - Nada de f-strings con comillas iguales anidadas (requieren Python 3.12+; el código debe seguir corriendo en 3.10).

## Hoja de ruta (acordada con el autor, noviembre 2026)

1. **v1.3 — Windows** (`PuquichuSetup.exe` con Inno Setup), armado y probado por GitHub Actions en `windows-latest`.
   El autor preparará una máquina virtual con Windows para probarlo a mano. No hay que reescribir la app; falta:
   - Incluir **ffmpeg.exe** dentro del instalador (el audio ya no necesita VLC: QtMultimedia funciona igual en Windows).
   - Notificaciones con Qt (`QSystemTrayIcon`) en lugar de `notify-send`.
   - Teclas multimedia en Windows (MPRIS no existe ahí; ya es opcional).
   - Fuente: `Ubuntu Sans` no existe en Windows → *Segoe UI* o incluir la fuente.
   - Sin firma digital aparecerá "Windows protegió tu PC" (Más información → Ejecutar de todas formas);
     más adelante se puede pedir firma gratuita para código abierto (p. ej. SignPath).
2. **winget** (`winget install Puquichu`): registrar el `.exe` de Releases en `microsoft/winget-pkgs`. Gratis y rápido.
3. **Tiendas de Linux** (lo que el autor quiere: que aparezca en la tienda de Ubuntu/Debian):
   - **Snap Store** → aparece en el **App Center de Ubuntu** y en Discover. Requiere cuenta de Ubuntu One (gratis),
     reservar el nombre `puquichu`, un `snapcraft.yaml` (ffmpeg dentro del snap; interfaces `network`, `audio-playback`,
     `home`, `desktop`, `x11`/`wayland`, `mpris`) y publicar con `snapcraft upload` (puede automatizarse en Actions).
   - **Flathub** (Flatpak) → aparece en Discover, GNOME Software, Linux Mint, Fedora… Gratis; revisan la app.
   - Los repositorios oficiales de Debian/Ubuntu (`apt install puquichu` sin descargar nada) son un proceso largo
     de empaquetado y revisión; no es prioridad.
4. **macOS** (`.dmg` en `macos-latest`) y **Homebrew** (`brew install --cask puquichu`). Sin notarizar (99 USD/año),
   macOS pide abrirla con clic derecho → Abrir la primera vez.
5. **No recomendado:** Microsoft Store y App Store de Apple (suelen rechazar apps que descargan de YouTube).

## Ideas de funciones pendientes
Listas de reproducción propias, letras sincronizadas, carátula incrustada en archivos importados, normalización de volumen
y crossfade, ícono en la bandeja y mini-reproductor, arrastrar y soltar archivos, más rankings por país.
