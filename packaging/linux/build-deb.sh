#!/usr/bin/env bash
# Arma el instalador .deb de Puquichu en Rust (Ubuntu, Linux Mint, Debian, Pop!_OS…).
# Uso (desde la raíz del proyecto):  packaging/linux/build-deb.sh
# Requiere: cargo (Rust) y dpkg-deb
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
ARCH="$(dpkg --print-architecture)"
PKG="build/deb/puquichu_${VERSION}_${ARCH}"

echo "==> Compilando Puquichu ${VERSION} (${ARCH}) en Rust (--release)"
cargo build --release

echo "==> Armando la estructura del paquete"
rm -rf "$PKG"
mkdir -p "$PKG/DEBIAN" "$PKG/usr/bin" "$PKG/usr/share/puquichu/assets" \
         "$PKG/usr/share/applications" "$PKG/usr/share/icons/hicolor/256x256/apps" \
         "$PKG/usr/share/doc/puquichu"

install -m 755 target/release/puquichu "$PKG/usr/bin/puquichu"
cp -a assets/. "$PKG/usr/share/puquichu/assets/"
cp packaging/linux/puquichu.desktop "$PKG/usr/share/applications/puquichu.desktop"
cp assets/puquichu.png "$PKG/usr/share/icons/hicolor/256x256/apps/puquichu.png"
cp LICENSE "$PKG/usr/share/doc/puquichu/copyright"

INSTALLED_KB="$(du -sk "$PKG" | cut -f1)"
cat > "$PKG/DEBIAN/control" <<EOF
Package: puquichu
Version: ${VERSION}
Section: sound
Priority: optional
Architecture: ${ARCH}
Maintainer: LUISFTEC <74120641+LUISFTEC@users.noreply.github.com>
Installed-Size: ${INSTALLED_KB}
Depends: ffmpeg, libpulse0, libfontconfig1, libxkbcommon0
Recommends: yt-dlp, xdg-user-dirs, libnotify-bin
Homepage: https://github.com/LUISFTEC/puquichu
Description: Reproductor de música nativo en Rust con los colores de la sierra
 Busca una canción, suena al instante y queda guardada en tu equipo para
 escucharla sin internet, en la mejor calidad disponible. Hecho en Rust
 nativo para mínimo consumo de memoria RAM. Incluye Top Perú, Top mundial,
 lo más escuchado por género, favoritas, cola, temporizador y control
 desde el panel del escritorio (MPRIS).
EOF

cat > "$PKG/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q /usr/share/applications || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t /usr/share/icons/hicolor || true
exit 0
EOF
cp "$PKG/DEBIAN/postinst" "$PKG/DEBIAN/postrm"
chmod 755 "$PKG/DEBIAN/postinst" "$PKG/DEBIAN/postrm"

echo "==> Construyendo el .deb"
dpkg-deb --build --root-owner-group "$PKG" "build/puquichu_${VERSION}_${ARCH}.deb"
ls -lh "build/puquichu_${VERSION}_${ARCH}.deb"
