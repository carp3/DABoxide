#!/bin/bash
# Builds target/DABoxide.app. Usage: packaging/macos/bundle.sh [--universal]
#
# --universal   also build for the other processor family (Intel or Apple silicon)
# SIGN_IDENTITY certificate name for signing. Without one, the app is signed ad hoc.
set -euo pipefail
cd "$(dirname "$0")/../.."

export MACOSX_DEPLOYMENT_TARGET=12.0
if [[ "${1:-}" == --universal ]]; then
  targets=(aarch64-apple-darwin x86_64-apple-darwin)
else
  targets=("$(rustc -vV | sed -n 's/^host: //p')")
fi
for target in "${targets[@]}"; do
  cargo build --release --locked --target "$target" -p daboxide-macos -p daboxide-usb
done

app=target/DABoxide.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
for name in DABoxide daboxide-usb; do
  files=()
  for target in "${targets[@]}"; do files+=("target/$target/release/$name"); done
  lipo -create "${files[@]}" -output "$app/Contents/MacOS/$name"
done

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
languages=$(ls crates/i18n/locales | sed 's|.*|<string>&</string>|' | tr -d '\n')
sed -e "s|@VERSION@|$version|" -e "s|@LANGUAGES@|$languages|" \
  packaging/macos/Info.plist > "$app/Contents/Info.plist"
cp packaging/icons/DABoxide.icns "$app/Contents/Resources/"
[[ -f target/licences.html ]] && cp target/licences.html "$app/Contents/Resources/"
xcrun actool packaging/macos/Assets.xcassets --compile "$app/Contents/Resources" \
  --platform macosx --minimum-deployment-target 12.0 --accent-color AccentColor \
  --output-partial-info-plist target/assets.plist > /dev/null

# The hardened runtime is needed for notarisation.
for item in "$app/Contents/MacOS/daboxide-usb" "$app"; do
  codesign --force --options runtime --sign "${SIGN_IDENTITY:--}" \
    ${SIGN_IDENTITY:+--timestamp} "$item"
done
echo "$app"
