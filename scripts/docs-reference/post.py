#!/usr/bin/env python3
"""Post-process the pandoc docx: table cell style, shaded/repeating header rows, core properties.

Usage: post.py <raw.docx> <out.docx> [--title T] [--creator C] [--expect-drawings N]
               [--picture-sizes WxH,WxH,...]
               [--drop-custom PREFIX] [--strip-prefix PATH]
Defaults are those of the Vietnamese reference document. Used also by
scripts/docs-export: the markers <!--VR-LANDSCAPE-BEGIN--> / <!--VR-LANDSCAPE-END-->
(written by its Lua filter) become section breaks around a landscape page, and
--expect-drawings fails the build when the number of embedded pictures differs.
--picture-sizes (inches, in document order) restores the intended sizes: pandoc caps
every picture at the portrait text width, also on landscape pages.
The build stops when ooxml_check.py finds a wrong property order or a table that is
wider than the text. With SOURCE_DATE_EPOCH set, the zip entries get that time (reproducible bytes).
"""
import argparse
import os
import re
import sys
import time
import zipfile

sys.dont_write_bytecode = True  # leave no __pycache__ in the repo
import ooxml_check  # noqa: E402

ap = argparse.ArgumentParser()
ap.add_argument('src')
ap.add_argument('dst')
ap.add_argument('--title', default='vuretro — Bản đối chiếu tài liệu dự án')
ap.add_argument('--creator', default='vuretro PM')
ap.add_argument('--expect-drawings', type=int, default=None)
ap.add_argument('--picture-sizes', default='', help='WxH in inches, comma-separated, in document order')
ap.add_argument('--drop-custom', default=None, help='drop custom properties whose name starts with this')
ap.add_argument('--strip-prefix', default=None, help='remove this path prefix from every part (temp paths)')
ARGS = ap.parse_args()
SRC, DST = ARGS.src, ARGS.dst
FILL = '1F3864'
zin = zipfile.ZipFile(SRC)
files = {n: zin.read(n) for n in zin.namelist() if not n.endswith('/')}
d = files['word/document.xml'].decode()


TEXTW = 9638  # A4 width minus 2 x 1134 twips
BORDERS = '<w:tblBorders>' + ''.join(
    f'<w:{b} w:val="single" w:sz="4" w:space="0" w:color="A6A6A6"/>'
    for b in ('top', 'left', 'bottom', 'right', 'insideH', 'insideV')) + '</w:tblBorders>'


def fix_table(m):
    t = m.group(0)
    t = re.sub(r'<w:pStyle w:val="Compact"\s*/>', '<w:pStyle w:val="TableText"/>', t)
    t = re.sub(r'<w:tcPr\s*/>', '<w:tcPr></w:tcPr>', t)
    # inline code inside tables: 8 pt so it matches the 8.5 pt cell text
    t = re.sub(r'(<w:rStyle w:val="VerbatimChar"\s*/>)((?:(?!</w:rPr>).)*?)(<w:lang[^>]*/>)?</w:rPr>',
               lambda x: x.group(1) + x.group(2) + '<w:sz w:val="16"/><w:szCs w:val="16"/>' + (x.group(3) or '') + '</w:rPr>', t, flags=re.S)
    # table width in twips (a table in a list is indented: keep its right edge on the
    # margin) + explicit borders, at their place in the schema order of tblPr
    pr = re.search(r'<w:tblPr>.*?</w:tblPr>', t, re.S).group(0)
    ind = re.search(r'<w:tblInd [^>]*w:w="(\d+)"', pr)
    width = TEXTW - (int(ind.group(1)) if ind else 0)
    new = re.sub(r'<w:tblW [^>]*/>', f'<w:tblW w:type="dxa" w:w="{width}"/>', pr, count=1)
    new = re.sub(r'(?=<w:(?:shd|tblLayout|tblCellMar|tblLook|tblCaption|tblDescription)\b|</w:tblPr>)', BORDERS, new, count=1)
    t = t.replace(pr, new, 1)
    cols = [int(x) for x in re.findall(r'<w:gridCol w:w="(\d+)"\s*/>', t)]
    tot = sum(cols) or 1
    widths = [round(c * width / tot) for c in cols]
    widths[-1] += width - sum(widths)
    grid = '<w:tblGrid>' + ''.join(f'<w:gridCol w:w="{w}"/>' for w in widths) + '</w:tblGrid>'
    t = re.sub(r'<w:tblGrid>.*?</w:tblGrid>', grid, t, count=1, flags=re.S)

    def fix_row(r):
        row = r.group(0)
        header = '<w:tblHeader' in row
        k = [0]

        def fix_cell(c):
            i = min(k[0], len(widths) - 1); k[0] += 1
            extra = f'<w:tcW w:w="{widths[i]}" w:type="dxa"/>'
            if header:
                extra += f'<w:shd w:val="clear" w:color="auto" w:fill="{FILL}"/>'
            return '<w:tc><w:tcPr>' + extra
        row = re.sub(r'<w:tc><w:tcPr>', fix_cell, row)
        if header:
            row = re.sub(r'<w:r>(?!<w:rPr>)', '<w:r><w:rPr></w:rPr>', row)
            def add_color(x):
                body = x.group(1)
                order_after = ('<w:spacing', '<w:w ', '<w:kern', '<w:position', '<w:sz', '<w:highlight', '<w:u ',
                               '<w:effect', '<w:bdr', '<w:shd', '<w:fitText', '<w:vertAlign', '<w:rtl', '<w:cs',
                               '<w:em', '<w:lang', '<w:eastAsianLayout', '<w:specVanish', '<w:oMath')
                pos = min([body.find(t) for t in order_after if body.find(t) >= 0] or [len(body)])
                return '<w:r><w:rPr>' + body[:pos] + '<w:color w:val="FFFFFF"/>' + body[pos:] + '</w:rPr>'
            row = re.sub(r'<w:r><w:rPr>(.*?)</w:rPr>', add_color, row)
        return row
    t = re.sub(r'<w:tr>.*?</w:tr>|<w:tr .*?</w:tr>', fix_row, t, flags=re.S)
    return t


def fix_code(m):
    # code block runs: 7 pt (the inline-code character style is 9 pt), dark text
    return re.sub(r'<w:rStyle w:val="VerbatimChar"\s*/>',
                  '<w:rStyle w:val="VerbatimChar"/><w:color w:val="1F1F1F"/><w:sz w:val="14"/><w:szCs w:val="14"/>', m.group(0))


d = re.sub(r'<w:p><w:pPr><w:pStyle w:val="SourceCode"\s*/>.*?</w:p>', fix_code, d, flags=re.S)
n_before = d.count('<w:tbl>')
d = re.sub(r'<w:tbl>.*?</w:tbl>', fix_table, d, flags=re.S)


def esc(x):
    return x.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')


# ---- landscape sections (export only; the reference document has no markers)
BEGIN, END = '<!--VR-LANDSCAPE-BEGIN-->', '<!--VR-LANDSCAPE-END-->'
n_land = d.count(BEGIN)
if n_land != d.count(END):
    sys.exit(f'post.py: unbalanced landscape markers ({n_land} begin, {d.count(END)} end)')
if n_land:
    body_sect = re.findall(r'<w:sectPr>.*?</w:sectPr>', d, flags=re.S)[-1]
    plain = re.sub(r'<w:titlePg\s*/>', '', body_sect)
    land = re.sub(r'<w:pgSz [^>]*/>', '<w:pgSz w:w="16838" w:h="11906" w:orient="landscape"/>', plain)
    tiny = ('<w:p><w:pPr><w:spacing w:before="0" w:after="0" w:line="20" w:lineRule="exact"/>'
            '<w:rPr><w:sz w:val="2"/><w:szCs w:val="2"/></w:rPr>{}</w:pPr></w:p>')
    first = [True]

    def begin(_):
        sect = body_sect if first[0] else plain
        first[0] = False
        return tiny.format(sect)
    d = re.sub(re.escape(BEGIN), begin, d)
    d = d.replace(END, tiny.format(land))
    # the last section is portrait and never holds the cover
    i = d.rfind(body_sect)
    d = d[:i] + plain + d[i + len(body_sect):]
n_draw = d.count('<w:drawing>')
if ARGS.expect_drawings is not None and n_draw != ARGS.expect_drawings:
    sys.exit(f'post.py: {n_draw} pictures embedded, {ARGS.expect_drawings} expected')
if ARGS.picture_sizes:
    sizes = [tuple(float(v) for v in s.split('x')) for s in ARGS.picture_sizes.split(',')]
    if len(sizes) != n_draw:
        sys.exit(f'post.py: {n_draw} pictures embedded, {len(sizes)} sizes given')
    todo = iter(sizes)

    def resize(m):
        w, h = next(todo)
        cx, cy = (int(v) for v in re.search(r'<wp:extent cx="(\d+)" cy="(\d+)"', m.group(0)).groups())
        if abs((cx / cy) / (w / h) - 1) > 0.02:  # wrong picture for this size
            sys.exit(f'post.py: picture shape {cx}x{cy} does not match the size {w}x{h} in')
        new = f'cx="{round(w * 914400)}" cy="{round(h * 914400)}"'
        return re.sub(r'(<(?:wp:extent|a:ext) )cx="\d+" cy="\d+"', lambda x: x.group(1) + new, m.group(0))
    d = re.sub(r'<w:drawing>.*?</w:drawing>', resize, d, flags=re.S)
files['word/document.xml'] = d.encode()

if ARGS.strip_prefix:
    for n in list(files):
        if n.endswith('.xml') or n.endswith('.rels'):
            files[n] = files[n].replace(ARGS.strip_prefix.encode(), b'')
if ARGS.drop_custom and 'docProps/custom.xml' in files:
    cx = files['docProps/custom.xml'].decode()
    cx = re.sub(r'<property [^>]*name="%s[^"]*">.*?</property>' % re.escape(ARGS.drop_custom), '', cx, flags=re.S)
    files['docProps/custom.xml'] = cx.encode()

core = files['docProps/core.xml'].decode()
title = esc(ARGS.title)
if '<dc:title>' in core:
    core = re.sub(r'<dc:title>.*?</dc:title>', f'<dc:title>{title}</dc:title>', core)
else:
    core = core.replace('</cp:coreProperties>', f'<dc:title>{title}</dc:title></cp:coreProperties>')
core = re.sub(r'<dc:creator>.*?</dc:creator>', f'<dc:creator>{esc(ARGS.creator)}</dc:creator>', core)
files['docProps/core.xml'] = core.encode()

bad = ooxml_check.problems(files, TEXTW)
if bad:
    sys.exit('post.py: invalid document: ' + '; '.join(bad))

epoch = os.environ.get('SOURCE_DATE_EPOCH')
stamp = time.gmtime(int(epoch))[:6] if epoch else None
with zipfile.ZipFile(DST, 'w', zipfile.ZIP_DEFLATED) as z:
    for n in ['[Content_Types].xml'] + [x for x in files if x != '[Content_Types].xml']:
        if stamp:
            info = zipfile.ZipInfo(n, date_time=stamp)
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, files[n])
        else:
            z.writestr(n, files[n])
print('tables:', n_before, 'header rows:', d.count('<w:tblHeader'))
if n_land or ARGS.expect_drawings is not None:
    print('pictures:', n_draw, 'landscape sections:', n_land)
