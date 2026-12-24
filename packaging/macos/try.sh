#!/bin/bash
# Installs the app from a disk image into a temporary folder and starts it: try.sh IMAGE
set -euo pipefail
fail() {
  echo "::error title=DMG::$1"
  exit 1
}
work=$(mktemp -d)
volume=$work/volume
hdiutil attach "$1" -nobrowse -readonly -mountpoint "$volume" > /dev/null
trap 'hdiutil detach "$volume" > /dev/null || true; rm -rf "$work"' EXIT
[[ $(readlink "$volume/Applications") == /Applications ]] || fail "no link to Applications"
cp -R "$volume/DABoxide.app" "$work/"
app=$work/DABoxide.app
codesign --verify --deep --strict "$app" || fail "the signature is broken"
for name in DABoxide daboxide-usb; do
  lipo "$app/Contents/MacOS/$name" -verify_arch arm64 x86_64 || fail "$name is not universal"
done
DABOXIDE_DATA=$work/data "$app/Contents/MacOS/DABoxide" > "$work/log" 2>&1 &
process=$!
sleep 8
cat "$work/log"
kill -0 $process || fail "the app does not run: $(tail -3 "$work/log" | tr '\n' ' ')"
kill $process
echo "::notice title=DMG::$(du -h "$1" | cut -f1), starts"
