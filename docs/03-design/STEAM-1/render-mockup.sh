#!/bin/sh
# Renders mockup.html into mockup/<sheet>.png with a headless Chrome (a throwaway profile, removed after).
# Usage: sh docs/03-design/STEAM-1/render-mockup.sh   (from the repository root)
# The backgrounds come from before/ (real UI screenshots made by `node scripts/ui-shots.mjs`, mock data).
set -eu
DIR="$(cd "$(dirname "$0")" && pwd)"
CHROME="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
PROFILE="$(mktemp -d "${TMPDIR:-/tmp}/steam-mockup.XXXXXX")"
trap 'rm -rf "${PROFILE:?}"' EXIT
mkdir -p "$DIR/mockup"
shot() { # sheet width height
  "$CHROME" --headless=new --use-mock-keychain --disable-gpu --hide-scrollbars --no-first-run --user-data-dir="$PROFILE" \
    --force-device-scale-factor=1 --window-size="$2,$3" --screenshot="$DIR/mockup/$1.png" \
    "file://$DIR/mockup.html#$1" >/dev/null 2>&1
  echo "mockup/$1.png ($2x$3)"
}
shot menu-setup 1280 800
shot menu-open-steam 1280 800
shot setup-intro 1280 800
shot setup-nospace 1280 800
shot setup-working 1280 800
shot setup-signin 1280 800
shot setup-ready 1280 800
shot setup-failed 1280 800
shot setup-narrow 720 800
shot data-steam 1280 1000
shot confirm-remove 1280 800
shot library-steam-menu 1280 800
shot library-wait-signin 1280 800
shot wait-cards 1280 800
shot home-wait-signin 1280 800
shot home-compact-wait 1000 640
shot library-failed-signin 1280 800
shot library-quickexit-steam 1280 800
