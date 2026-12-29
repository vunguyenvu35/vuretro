#!/bin/sh
# Renders mockup.html into mockup/board.png with a headless Chrome (a throwaway profile, removed after).
# Usage: sh docs/03-design/STEAM-STARTING-1/render-mockup.sh
set -eu
DIR="$(cd "$(dirname "$0")" && pwd)"
CHROME="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
PROFILE="$(mktemp -d "${TMPDIR:-/tmp}/steam-starting.XXXXXX")"
trap 'rm -rf "${PROFILE:?}"' EXIT
mkdir -p "$DIR/mockup"
"$CHROME" --headless=new --use-mock-keychain --disable-gpu --hide-scrollbars --no-first-run --user-data-dir="$PROFILE" \
  --force-device-scale-factor=1 --window-size=1400,1380 --screenshot="$DIR/mockup/board.png" "file://$DIR/mockup.html" >/dev/null 2>&1
echo "mockup/board.png (1400x1380)"
