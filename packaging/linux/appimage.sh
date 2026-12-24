#!/bin/bash
# Builds dist/DABoxide-VERSION-linux-PROCESSOR.AppImage from the finished programs.
#
# Needs the packages that CI installs. The system it runs on is the oldest that the result
# works on.
set -euo pipefail
cd "$(dirname "$0")/../.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
processor=$(uname -m)
work=target/appimage
mkdir -p dist "$work"
packaging/linux/appdir.sh "$work/AppDir" "${1:-target/release}"

# The small program at the start of every AppImage. MIT licence.
release=20251108
case $processor in
x86_64) checksum=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d ;;
aarch64) checksum=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444 ;;
esac
runtime=$work/runtime
curl -fsSL --retry 3 -o "$runtime" \
    "https://github.com/AppImage/type2-runtime/releases/download/$release/runtime-$processor"
echo "$checksum  $runtime" | sha256sum --check --quiet

out=dist/DABoxide-$version-linux-$processor.AppImage
rm -f "$work/files"
mksquashfs "$work/AppDir" "$work/files" -root-owned -noappend -comp zstd -Xcompression-level 19 \
    -quiet -no-progress
cat "$runtime" "$work/files" >"$out"
chmod +x "$out"
echo "$out"
