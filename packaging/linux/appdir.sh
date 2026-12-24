#!/bin/bash
# Collects everything for the AppImage in one folder: appdir.sh FOLDER [BINARIES]
#
# Needs patchelf, and the packages that CI installs. Works on Debian and Ubuntu.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=$1 binaries=${2:-target/release}
id=io.github.carp3.DABoxide
rm -rf "$out"
mkdir -p "$out"/usr/{bin,lib,share/{applications,metainfo,doc/daboxide,icons/hicolor/scalable/apps}}

for program in daboxide daboxide-cli daboxide-usb; do
    install -s -m 755 "$binaries/$program" "$out/usr/bin/"
done
install -m 755 packaging/linux/AppRun "$out/"
install -m 644 packaging/linux/$id.desktop "$out/usr/share/applications/"
install -m 644 packaging/linux/$id.metainfo.xml "$out/usr/share/metainfo/"
install -m 644 packaging/icons/src/app.svg "$out/usr/share/icons/hicolor/scalable/apps/$id.svg"
install -m 644 packaging/icons/DABoxide-256.png "$out/$id.png"
ln -s "usr/share/applications/$id.desktop" "$out/$id.desktop"
ln -s $id.png "$out/.DirIcon"
cp LICENSE* "$out/usr/share/doc/daboxide/"
if [ -f target/licences.html ]; then cp target/licences.html "$out/usr/share/doc/daboxide/"; fi

# These belong to the system: they must match its kernel, drivers or settings.
# From the list that AppImage projects share, https://github.com/AppImageCommunity/pkg2appimage
system='^(ld-linux.*|lib(c|m|dl|rt|pthread|resolv|gcc_s|stdc\+\+|com_err|gpg-error|z|expat)|libasound|libdrm|libgbm|lib(E|O|GLES.*)?GL.*|libglapi|libX11(-xcb)?|libxcb(-.*)?|libwayland-client|libfontconfig|libfreetype|libharfbuzz|libfribidi|libp11-kit|libsystemd|libudev)\.so'

svg=$(ls /usr/lib/*/gdk-pixbuf-2.0/*/loaders/libpixbufloader-svg.so | head -1)
{ ldd "$out"/usr/bin/* "$svg" | awk '/=> \// { print $3 }'; echo "$svg"; } | sort -u |
    while read -r library; do
        if [[ ! $(basename "$library") =~ $system ]]; then
            install -m 644 "$library" "$out/usr/lib/"
            dpkg -S "$(readlink -f "$library")" 2>/dev/null | cut -d: -f1 || true
        fi
    done | sort -u | while read -r package; do
        # Their licences.
        mkdir -p "$out/usr/share/doc/$package"
        cp -L "/usr/share/doc/$package/copyright" "$out/usr/share/doc/$package/"
    done
# Everything finds its libraries by itself, so that programs of the system, which the app
# opens, do not get to see them.
patchelf --set-rpath '$ORIGIN/../lib' "$out"/usr/bin/*
patchelf --set-rpath '$ORIGIN' "$out"/usr/lib/*.so*

# Without a path, the loader is found the same way.
"$(dirname "$svg")/../../gdk-pixbuf-query-loaders" "$svg" | sed "s|$(dirname "$svg")/||" \
    >"$out/usr/lib/loaders.cache"
schemas=usr/share/glib-2.0/schemas
mkdir -p "$out/$schemas"
cp /$schemas/org.gtk.gtk4.*.xml "$out/$schemas/"
glib-compile-schemas "$out/$schemas"
# The few standard icons that the app uses, for systems with other themes.
adwaita=usr/share/icons/Adwaita
grep -rhoE '"[a-z-]+-symbolic"' apps/linux/src | tr -d '"' | sort -u | while read -r icon; do
    for file in /$adwaita/symbolic/*/"$icon".svg; do
        if [ -f "$file" ]; then install -D -m 644 "$file" "$out${file}"; fi
    done
done
install -m 644 /$adwaita/index.theme "$out/$adwaita/"
du -sh "$out"
