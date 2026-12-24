#!/bin/bash
# Runs inside of a fresh Fedora: does the AppImage in /dist work without GTK 4 installed?
set -euo pipefail
fail() {
    echo "::error title=AppImage::$1"
    exit 1
}
# Everything here is part of any desktop system.
dnf -y -q install xorg-x11-server-Xvfb dbus-daemon alsa-lib fontconfig freetype harfbuzz \
    fribidi expat libwayland-client p11-kit libcom_err libgpg-error mesa-libGL mesa-libEGL \
    libX11 libxcb systemd-libs dejavu-sans-fonts shared-mime-info procps-ng >/dev/null
cp /dist/*.AppImage /tmp/app
# There is no FUSE in a container.
export APPIMAGE_EXTRACT_AND_RUN=1 DABOXIDE_DATA=/tmp/data DISPLAY=:7 GSK_RENDERER=cairo
export XDG_RUNTIME_DIR=/tmp/run GTK_A11Y=none
mkdir -m 700 /tmp/run
/tmp/app --version || fail "the command line does not start"
Xvfb :7 -screen 0 1000x700x24 >/dev/null 2>&1 &
sleep 2
dbus-run-session /tmp/app >/tmp/log 2>&1 &
sleep 12
cat /tmp/log
pgrep -x daboxide >/dev/null || fail "the app does not run: $(tail -3 /tmp/log | tr '\n' ' ')"
if grep -E 'CRITICAL|cannot open shared object|Failed to load' /tmp/log; then
    fail "$(grep -E 'CRITICAL|cannot open shared object|Failed to load' /tmp/log | head -3 | tr '\n' ' ')"
fi
echo "::notice title=AppImage::$(du -h /tmp/app | cut -f1), starts on Fedora"
