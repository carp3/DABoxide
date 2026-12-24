#!/bin/bash
# Installs the app from a disk image into a temporary folder and starts it: try.sh IMAGE [signed]
# With "signed", macOS must also accept it like a download, without a warning.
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
  kinds=" $(lipo -archs "$app/Contents/MacOS/$name") "
  [[ $kinds == *" arm64 "* && $kinds == *" x86_64 "* ]] || fail "$name is not universal"
done
signed=
if [[ "${2:-}" == signed ]]; then
  xcrun stapler validate -q "$1" || fail "the approval from Apple is missing"
  spctl --assess --type open --context context:primary-signature "$1" || fail "macOS refuses the disk image"
  verdict=$(spctl --assess --type execute --verbose=2 "$app" 2>&1) || fail "macOS refuses the app: $verdict"
  [[ $verdict == *"Notarized Developer ID"* ]] || fail "the app is not notarised: $verdict"
  signed=", signed and notarised"
fi
DABOXIDE_DATA=$work/data "$app/Contents/MacOS/DABoxide" > "$work/log" 2>&1 &
process=$!
sleep 8
cat "$work/log"
kill -0 $process || fail "the app does not run: $(tail -3 "$work/log" | tr '\n' ' ')"
kill $process
echo "::notice title=DMG::$(du -h "$1" | cut -f1), starts$signed"
