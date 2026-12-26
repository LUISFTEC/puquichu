## 📥 Cómo instalar

### 🪟 Windows (10 y 11, 64 bits)

1. Descarga el archivo **`Puquichu-…-Setup.exe`** que está más abajo, en *Assets*.
2. Haz **doble clic** en el instalador.
   - Si Windows muestra *"Windows protegió tu PC"* (SmartScreen, porque es una app libre sin firma digital de pago): pulsa **Más información** → **Ejecutar de todas formas**.
3. Sigue el asistente (no necesitas instalar Python ni ffmpeg; todo viene incluido).
4. Abre **Puquichu** desde el Escritorio o el menú Inicio. ¡Listo! 🌱

Tu música se guarda en **Música\Puquichu** y tu biblioteca en **%APPDATA%\Puquichu**.
Para desinstalar: desde *Configuración → Aplicaciones* (tu música y tu biblioteca no se borran).

---

### 🐧 Linux (Ubuntu 22.04+, Linux Mint 21+, Pop!_OS, Debian 12, Kubuntu, Zorin…)

1. Descarga el archivo **`puquichu_…_amd64.deb`** que está más abajo, en *Assets*.
2. Haz **doble clic** en el archivo descargado: se abre el Centro de software.
3. Pulsa **Instalar** y escribe tu contraseña. Se instala solo lo necesario (ffmpeg).
4. Busca **Puquichu** en tu menú de aplicaciones. ¡Listo! 🌱

<details>
<summary>¿Prefieres la terminal?</summary>

```bash
sudo apt install ./puquichu_*_amd64.deb
```
Para desinstalar: `sudo apt remove puquichu` (tu música y tu biblioteca no se borran).
</details>

Tu música se guarda en **~/Música/Puquichu** y tu biblioteca en **~/.local/share/puquichu**.

> 🍎 macOS: en preparación.

---

## ✨ Novedades de la 1.3

- 🪟 **Versión completa para Windows (`Puquichu-1.3.0-Setup.exe`)**:
  - Instalador nativo con asistente en español (Inno Setup), acceso directo en Inicio y Escritorio, y desinstalador limpio que conserva tu música.
  - **Todo incluido**: viene con `ffmpeg` y motor de audio QtMultimedia integrados, listo para escuchar y guardar sin instalar nada extra.
  - **Integración con Windows**: tipografía nativa (*Segoe UI* / *Consolas*), ícono propio en la barra de tareas y bandeja del sistema, notificaciones de escritorio nativas, teclas multimedia globales (`▶`, `⏭`, `⏮`, `⏹`) y detección automática de tu carpeta *Música* (aunque la hayas movido a otro disco).
  - Manejo seguro de archivos abiertos al cambiar género o eliminar la canción que está sonando.

## ✨ Incluido desde la 1.2

- ⚡ **Más rápida, más estable y barra superior unificada**: controles de ventana (`−`, `□`, `×`) integrados dentro del panel principal, navegación hasta **8× más rápida**, búsqueda local instantánea sin tildes y carga diferida de `yt-dlp`.
- 🔈 **Selector de salida de audio**: elige en qué parlante suena desde el botón de parlante del reproductor; Puquichu recuerda tu parlante y se reconecta automáticamente.
- 🔊 **Motor de audio limpio (QtMultimedia)**: sin pausas ni cortes con parlantes Bluetooth y arranque rápido en canciones en línea.
- ▶️ **Reproducción continua y sesión**: sigue el orden de la lista elegida, salta canciones con error sin detenerse y retoma la última canción donde la dejaste.
- 🔒 **Seguridad**: títulos siempre como texto plano, caché privada y descargas con límites de tiempo y tamaño.
