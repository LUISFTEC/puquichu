## 📥 Cómo instalar (Linux)

**Ubuntu 22.04 o más nuevo, Linux Mint 21+, Pop!_OS, Debian 12, Kubuntu, Zorin…**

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

> 🪟 Windows y 🍎 macOS: en preparación.

---

## ✨ Novedades de la 1.2

- ⚡ **1.2.3 — Más rápida, más estable y barra superior unificada**:
  - Se eliminó la barra superior separada y duplicada: ahora los controles de ventana (`−`, `□`, `×`) se integran de forma limpia dentro del panel principal, ganando más espacio vertical y claridad visual.
  - Navegación entre páginas hasta **8× más rápida** (caché de biblioteca, iconos y fuentes, actualización perezosa de vistas e índices en SQLite) y arranque más ágil con carga diferida de `yt-dlp`.
  - Búsqueda local instantánea e insensible a tildes, clasificador de géneros sin falsos positivos y caché de enlaces en línea.
  - Correcciones en el motor de audio (pausa durante carga, retroceso en barra, respaldo de posición), MPRIS (`SetPosition`) y tarjetas de Explorar.

- 🔈 **1.2.2 — Selector de salida de audio y mezclador del sistema**: elige en qué parlante suena desde el botón
  de parlante del reproductor o directamente desde el control de volumen del sistema (KDE/GNOME); Puquichu obedece
  al instante y mantiene el parlante elegido entre canciones. Si el parlante se desconecta, usa la salida del
  sistema y vuelve solo cuando se reconecta.

- 🔊 **Nuevo motor de audio**: se acabó la pausa y el "trabado" al empezar o al adelantar, sobre todo con parlantes **Bluetooth**.
  Además empieza a sonar más rápido (≈0,3 s en canciones en línea).
- ▶️ **Reproducción continua arreglada**: sigue en orden la lista donde elegiste la canción (biblioteca, Escuchado recientemente,
  Top Perú, búsqueda, top del artista…) y ya no salta ni repite canciones al reordenarse la biblioteca.
- Si una canción falla durante la reproducción continua, pasa a la siguiente en vez de detenerse.
- Al abrir la app, la última canción retoma **directo en el segundo donde quedó**.
- 🔒 Seguridad: los títulos que llegan de internet se muestran siempre como texto; caché privada en `~/.cache/puquichu`;
  descargas con límite de tiempo y tamaño; base de datos más robusta.
- Ya no necesita VLC (instalador más simple; base para Windows y Mac).
- Se quitó el ecualizador (dependía de VLC); volverá más adelante.
