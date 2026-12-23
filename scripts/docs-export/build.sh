#!/bin/bash
# Exports vuretro's baseline documents (English, from the current Markdown) to Word:
# one .docx per document (all ADRs in one file) under docs/presentation/baseline/,
# plus docs/presentation/baseline/README.md (document, source, commits, build date).
#
# Run from anywhere: scripts/docs-export/build.sh
# Tools: pandoc 3.x (tested with 3.15), rsvg-convert, python3 (stdlib only), git.
# House style is shared with scripts/docs-reference (make_ref.py, refdoc.lua, post.py,
# prep.py); export.py drives the build, export.lua handles images, links and metadata.
# Options (environment): BUILD_DATE=YYYY-MM-DD (default today), PANDOC, RSVG.
# The zip entries and the docx creation date take the time of the HEAD commit, so a
# rebuild of the same commit on the same build date gives the same bytes.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
PANDOC="${PANDOC:-pandoc}"
RSVG="${RSVG:-rsvg-convert}"

for tool in "$PANDOC" "$RSVG" python3 git; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: $tool not found (ask the PM to install it)" >&2; exit 1; }
done

SOURCE_DATE_EPOCH="$(git -C "$REPO" log -1 --format=%ct)"
export SOURCE_DATE_EPOCH PANDOC RSVG

TMP="$(mktemp -d)"
trap 'rm -rf "${TMP:?}"' EXIT

# -B: leave no __pycache__ next to the shared prep.py
python3 -B "$HERE/export.py" "$REPO" "$TMP"
