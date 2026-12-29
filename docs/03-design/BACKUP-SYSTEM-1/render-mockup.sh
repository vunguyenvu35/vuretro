#!/bin/sh
# Renders mockup.html into mockup/board.png with a headless Chrome (a throwaway profile, removed after).
# Usage: sh docs/03-design/BACKUP-SYSTEM-1/render-mockup.sh [measure]   ("measure" prints heights instead)
set -eu
DIR="$(cd "$(dirname "$0")" && pwd)"
CHROME="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
PROFILE="$(mktemp -d "${TMPDIR:-/tmp}/backup-mockup.XXXXXX")"
trap 'rm -rf "${PROFILE:?}"' EXIT
mkdir -p "$DIR/mockup"
run() { "$CHROME" --headless=new --use-mock-keychain --disable-gpu --hide-scrollbars --no-first-run --allow-file-access-from-files --user-data-dir="$PROFILE" --force-device-scale-factor=1 "$@" 2>/dev/null; }
measure() { run --dump-dom "file://$DIR/mockup.html#measure" | grep -o '<pre>MEASURE .*</pre>'; }
if [ "${1:-}" = measure ]; then measure; exit; fi
H="$(measure | sed 's/.*"h":\([0-9]*\).*/\1/')"
run --window-size=1400,"$H" --screenshot="$DIR/mockup/board.png" "file://$DIR/mockup.html" >/dev/null
echo "mockup/board.png (1400x$H)"
