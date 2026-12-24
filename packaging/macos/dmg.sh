#!/bin/bash
# Packs target/DABoxide.app into dist/DABoxide-VERSION-macos.dmg. Needs uv or dmgbuild.
set -euo pipefail
cd "$(dirname "$0")/../.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
mkdir -p dist
out=dist/DABoxide-$version-macos.dmg
rm -f "$out"
tool=(dmgbuild)
command -v dmgbuild > /dev/null || tool=(uvx --from dmgbuild==1.6.5 dmgbuild)
"${tool[@]}" -s packaging/macos/dmg.py -D app=target/DABoxide.app DABoxide "$out"
echo "$out"
