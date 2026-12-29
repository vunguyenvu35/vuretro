#!/bin/sh
# Renders mockup.html into mockup/<sheet>.png with a headless Chrome (a throwaway profile, removed after).
# Usage: sh docs/03-design/PC-QUICKEXIT-1/render-mockup.sh   (from the repository root)
# The backgrounds come from before/ (real UI screenshots made by `node scripts/ui-shots.mjs`, mock data).
set -eu
DIR="$(cd "$(dirname "$0")" && pwd)"
CHROME="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
PROFILE="$(mktemp -d "${TMPDIR:-/tmp}/qx-mockup.XXXXXX")"
trap 'rm -rf "${PROFILE:?}"' EXIT
mkdir -p "$DIR/mockup"
shot() { # sheet width height
  "$CHROME" --headless=new --use-mock-keychain --disable-gpu --hide-scrollbars --no-first-run --user-data-dir="$PROFILE" \
    --force-device-scale-factor=1 --window-size="$2,$3" --screenshot="$DIR/mockup/$1.png" \
    "file://$DIR/mockup.html#$1" >/dev/null 2>&1
  echo "mockup/$1.png ($2x$3)"
}
shot library-onlinefix 1280 800
shot library-generic 1280 800
shot library-steam 1280 800
shot library-states 1280 800
shot library-narrow 720 800
shot home 1280 800
shot home-compact 1000 640
