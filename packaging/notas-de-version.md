## 📥 Cómo instalar

### 🪟 Windows (10 y 11, 64 bits)

1. Descarga el archivo **`Puquichu-…-Setup.exe`** que está más abajo, en *Assets*.
2. Haz **doble clic** en el instalador.
   - Si Windows muestra *"Windows protegió tu PC"* (SmartScreen, porque es una app libre sin firma digital de pago): pulsa **Más información** → **Ejecutar de todas formas**.
3. Sigue el asistente (todo viene incluido: binario nativo en Rust, `ffmpeg` y `yt-dlp`).
4. Abre **Puquichu** desde el Escritorio o el menú Inicio. ¡Listo! 🌱

Tu música se guarda en **Música\Puquichu** y tu biblioteca en **%APPDATA%\Puquichu**.
Para desinstalar: desde *Configuración → Aplicaciones* (tu música y tu biblioteca no se borran).

---

### 🐧 Linux (Ubuntu 22.04+, Linux Mint 21+, Pop!_OS, Debian 12, Kubuntu, Zorin…)

1. Descarga el archivo **`puquichu_…_amd64.deb`** que está más abajo, en *Assets*.
2. Haz **doble clic** en el archivo descargado: se abre el Centro de software.
3. Pulsa **Instalar** y escribe tu contraseña. Se instala solo lo necesario (`ffmpeg`, `libpulse0`).
4. Busca **Puquichu** en tu menú de aplicaciones. ¡Listo! 🌱

<details>
<summary>¿Prefieres la terminal?</summary>

```bash
sudo apt install ./puquichu_*_amd64.deb
```
Para desinstalar: `sudo apt remove puquichu` (tu música y tu biblioteca no se borran).
</details>

Tu música se guarda en **~/Música/Puquichu** y tu biblioteca en **~/.local/share/puquichu**.

---

## ✨ Novedades de la 2.0.1

- 🪟 **Ícono nativo de Windows incrustado en `Puquichu.exe`**: ahora aparece el ícono de Puquichu en el Escritorio, el menú Inicio, el Explorador de archivos y la barra de tareas.

## ✨ Novedades de la 2.0 (Reescritura completa en Rust 🦀)

- 🪶 **Consumo de RAM reducido drásticamente (~68% menos RAM total y ~83% menos heap privado)**:
  - Reescrito 100% en **Rust nativo** (`iced` + `tiny-skia`, sin navegador WebView ni Python/Qt6).
  - Instalador `.deb` de solo **~8 MB** (antes ~65 MB) y arranque casi instantáneo.
  - `yt-dlp` se ejecuta solo bajo demanda (0 MB en RAM cuando escuchas música local).
- 🔊 **Motor de audio nativo en Rust**:
  - Decodificación local 100% en Rust (`symphonia` + `symphonia-opus`) para Opus, M4A/AAC, MP3, FLAC, OGG, WAV y WebM.
  - Salida nativa **PulseAudio/PipeWire** en Linux (limpia con parlantes Bluetooth y selector de salida) y **WASAPI** en Windows con remuestreo automático.
- 💾 **100% compatible con tu biblioteca actual**:
  - Conserva intactos tu base de datos `puquichu.db`, tus preferencias `settings.json`, favoritas, historial y carpetas por género.
- 🌱 **Mismas funciones y diseño de estaciones (Puquy / Ichu)**:
  - Inicio, Explorar (Top Perú, Top mundial, géneros), Biblioteca, Favoritas, Ficha de canción con Top real del artista, Cola, Temporizador para dormir, MPRIS2 en Linux y teclas multimedia globales en Windows.
