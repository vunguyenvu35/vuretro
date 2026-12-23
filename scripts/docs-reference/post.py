#!/usr/bin/env python3
"""Post-process the pandoc docx: table cell style, shaded/repeating header rows, core properties."""
import re
import sys
import zipfile

SRC, DST = sys.argv[1], sys.argv[2]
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
    # table width in twips + explicit borders
    t = re.sub(r'<w:tblW [^>]*/>', f'<w:tblW w:type="dxa" w:w="{TEXTW}"/>' + BORDERS, t, count=1)
    cols = [int(x) for x in re.findall(r'<w:gridCol w:w="(\d+)"\s*/>', t)]
    tot = sum(cols) or 1
    widths = [round(c * TEXTW / tot) for c in cols]
    widths[-1] += TEXTW - sum(widths)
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
files['word/document.xml'] = d.encode()

core = files['docProps/core.xml'].decode()
title = 'vuretro — Bản đối chiếu tài liệu dự án'
if '<dc:title>' in core:
    core = re.sub(r'<dc:title>.*?</dc:title>', f'<dc:title>{title}</dc:title>', core)
else:
    core = core.replace('</cp:coreProperties>', f'<dc:title>{title}</dc:title></cp:coreProperties>')
core = re.sub(r'<dc:creator>.*?</dc:creator>', '<dc:creator>vuretro PM</dc:creator>', core)
files['docProps/core.xml'] = core.encode()

with zipfile.ZipFile(DST, 'w', zipfile.ZIP_DEFLATED) as z:
    for n in ['[Content_Types].xml'] + [x for x in files if x != '[Content_Types].xml']:
        z.writestr(n, files[n])
print('tables:', n_before, 'header rows:', d.count('<w:tblHeader'))
