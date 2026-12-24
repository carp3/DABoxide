#!/bin/bash
# Signs target/DABoxide.app with the certificate in SIGN_IDENTITY, or ad hoc without one.
set -euo pipefail
cd "$(dirname "$0")/../.."
app=target/DABoxide.app
# The hardened runtime is needed for notarisation.
for item in "$app/Contents/MacOS/daboxide-usb" "$app"; do
  codesign --force --options runtime --sign "${SIGN_IDENTITY:--}" \
    ${SIGN_IDENTITY:+--timestamp} "$item"
done
