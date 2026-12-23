#!/bin/bash
# Builds the Vietnamese reference document (bản đối chiếu) of vuretro's baseline docs
# into one Word file, one chapter per role.
#
# Inputs (10 Markdown files, front matter and `Role:` lines are stripped):
#   docs/06-governance/reports/pm/2026-12-23-reference-front.md
#   the 8 chapters docs/*/reports/<role>/2026-12-23-reference-ch{1..8}-*.md
#   docs/06-governance/reports/pm/2026-12-23-reference-appendix-a.md
# Output: docs/presentation/vuretro-reference-2026-12-23.docx
# Tools: pandoc (3.x; tested with 3.15), python3 (stdlib only), zip.
#   reference.docx (styles, header/footer, A4) is generated from pandoc's
#   default by make_ref.py; refdoc.lua adds the cover and the table of
#   contents; post.py styles the tables and sets the document properties.
# Run from the repo root: scripts/docs-reference/build.sh
# The cover names the commit the chapters were compiled from; set REF_COMMIT
# to override it (default: 68672eb, the source commit of the 2026-12-23 edition).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
OUT="$REPO/docs/presentation/vuretro-reference-2026-12-23.docx"
COMMIT="${REF_COMMIT:-68672eb}"
PANDOC="${PANDOC:-pandoc}"

TMP="$(mktemp -d)"
trap 'rm -rf "${TMP:?}"' EXIT

"$PANDOC" -o "$TMP/ref-default.docx" --print-default-data-file reference.docx
python3 "$HERE/make_ref.py" "$TMP/ref-default.docx" "$TMP/reference.docx"
python3 "$HERE/prep.py" "$REPO" "$TMP/src"
"$PANDOC" "$TMP"/src/0{0..9}.md \
  -f markdown \
  -t docx --reference-doc="$TMP/reference.docx" \
  --resource-path="$REPO" \
  --lua-filter="$HERE/refdoc.lua" -M vr-commit="$COMMIT" -M lang=vi-VN \
  --syntax-highlighting=none \
  -o "$TMP/raw.docx"
python3 "$HERE/post.py" "$TMP/raw.docx" "$TMP/out.docx"
zip -q -d "$TMP/out.docx" '*/' >/dev/null 2>&1 || true
cp "$TMP/out.docx" "$OUT"
ls -l "$OUT"
