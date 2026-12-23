#!/usr/bin/env python3
"""Build reference.docx for the vuretro reference document from pandoc's default.

Usage: make_ref.py <pandoc-default.docx> <out.docx> [--header TEXT] [--lang xx-XX]
                   [--page-label TEXT] [--page-sep TEXT]
The defaults give the Vietnamese reference document; scripts/docs-export uses the
options for the English baseline export (same house style).
"""
import argparse
import re
import zipfile

ap = argparse.ArgumentParser()
ap.add_argument('src')
ap.add_argument('dst')
ap.add_argument('--header', default="vuretro — Bản đối chiếu tài liệu dự án")
ap.add_argument('--lang', default='vi-VN')
ap.add_argument('--page-label', default='Trang ')
ap.add_argument('--page-sep', default=' / ')
ARGS = ap.parse_args()
SRC, DST = ARGS.src, ARGS.dst
FONT = "Arial"
MONO = "Courier New"
ACCENT = "1F3864"   # dark blue for headings
ACCENT2 = "2E74B5"
HEADER_TITLE = ARGS.header.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')
LANG = ARGS.lang

W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" ' \
    'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"'


def fonts(f):
    return f'<w:rFonts w:ascii="{f}" w:hAnsi="{f}" w:eastAsia="{f}" w:cs="{f}"/>'


def replace_style(styles, sid, new):
    pat = re.compile(r'<w:style [^>]*w:styleId="%s".*?</w:style>' % sid, re.S)
    if pat.search(styles):
        return pat.sub(lambda m: new, styles, count=1)
    return styles.replace('</w:styles>', new + '</w:styles>')


def heading(sid, name, level, size, before, after, color, extra_ppr=""):
    return (f'<w:style w:type="paragraph" w:styleId="{sid}"><w:name w:val="{name}"/>'
            f'<w:basedOn w:val="Normal"/><w:next w:val="BodyText"/><w:uiPriority w:val="9"/><w:qFormat/>'
            f'<w:pPr><w:keepNext/><w:keepLines/>{extra_ppr}<w:spacing w:before="{before}" w:after="{after}"/>'
            f'<w:outlineLvl w:val="{level}"/></w:pPr>'
            f'<w:rPr>{fonts(FONT)}<w:b/><w:bCs/><w:color w:val="{color}"/><w:sz w:val="{size}"/><w:szCs w:val="{size}"/></w:rPr></w:style>')


zin = zipfile.ZipFile(SRC)
files = {n: zin.read(n) for n in zin.namelist() if not n.endswith('/')}

# ---- styles
s = files['word/styles.xml'].decode()
s = re.sub(r'<w:docDefaults>.*?</w:docDefaults>',
           '<w:docDefaults><w:rPrDefault><w:rPr>' + fonts(FONT) +
           f'<w:sz w:val="22"/><w:szCs w:val="22"/><w:lang w:val="{LANG}" w:eastAsia="en-US" w:bidi="ar-SA"/>'
           '</w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="120" w:line="264" w:lineRule="auto"/>'
           '</w:pPr></w:pPrDefault></w:docDefaults>', s, flags=re.S)
s = replace_style(s, 'Normal',
                  '<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/>'
                  f'<w:rPr>{fonts(FONT)}<w:sz w:val="22"/><w:szCs w:val="22"/><w:lang w:val="{LANG}"/></w:rPr></w:style>')
s = replace_style(s, 'BodyText',
                  '<w:style w:type="paragraph" w:styleId="BodyText"><w:name w:val="Body Text"/><w:basedOn w:val="Normal"/>'
                  '<w:link w:val="BodyTextChar"/><w:qFormat/><w:pPr><w:spacing w:before="60" w:after="120"/></w:pPr></w:style>')
s = replace_style(s, 'Compact',
                  '<w:style w:type="paragraph" w:customStyle="1" w:styleId="Compact"><w:name w:val="Compact"/>'
                  '<w:basedOn w:val="BodyText"/><w:qFormat/><w:pPr><w:spacing w:before="20" w:after="20"/></w:pPr></w:style>')
s = replace_style(s, 'Heading1', heading('Heading1', 'heading 1', 0, 36, 0, 240, ACCENT,
                                         '<w:pageBreakBefore/><w:pBdr><w:bottom w:val="single" w:sz="12" w:space="4" w:color="' + ACCENT2 + '"/></w:pBdr>'))
s = replace_style(s, 'Heading2', heading('Heading2', 'heading 2', 1, 28, 320, 120, ACCENT))
s = replace_style(s, 'Heading3', heading('Heading3', 'heading 3', 2, 24, 240, 80, ACCENT2))
s = replace_style(s, 'Heading4', heading('Heading4', 'heading 4', 3, 22, 200, 60, ACCENT2))
s = replace_style(s, 'TOCHeading',
                  '<w:style w:type="paragraph" w:styleId="TOCHeading"><w:name w:val="TOC Heading"/><w:basedOn w:val="Normal"/>'
                  '<w:next w:val="BodyText"/><w:uiPriority w:val="39"/><w:unhideWhenUsed/><w:qFormat/>'
                  '<w:pPr><w:pageBreakBefore/><w:pBdr><w:bottom w:val="single" w:sz="12" w:space="4" w:color="' + ACCENT2 + '"/></w:pBdr><w:spacing w:before="0" w:after="240"/><w:outlineLvl w:val="9"/></w:pPr>'
                  f'<w:rPr>{fonts(FONT)}<w:b/><w:color w:val="{ACCENT}"/><w:sz w:val="36"/><w:szCs w:val="36"/></w:rPr></w:style>')
for lvl, ind, bold in ((1, 0, True), (2, 360, False)):
    s = replace_style(s, f'TOC{lvl}',
                      f'<w:style w:type="paragraph" w:styleId="TOC{lvl}"><w:name w:val="toc {lvl}"/><w:basedOn w:val="Normal"/>'
                      f'<w:next w:val="Normal"/><w:uiPriority w:val="39"/><w:unhideWhenUsed/>'
                      f'<w:pPr><w:tabs><w:tab w:val="right" w:leader="dot" w:pos="9628"/></w:tabs>'
                      f'<w:spacing w:before="{80 if bold else 0}" w:after="{40 if bold else 20}"/><w:ind w:left="{ind}"/></w:pPr>'
                      f'<w:rPr>{"<w:b/>" if bold else ""}<w:sz w:val="{22 if bold else 20}"/></w:rPr></w:style>')
s = replace_style(s, 'SourceCode',
                  '<w:style w:type="paragraph" w:customStyle="1" w:styleId="SourceCode"><w:name w:val="Source Code"/>'
                  '<w:basedOn w:val="Normal"/><w:link w:val="VerbatimChar"/>'
                  '<w:pPr><w:pBdr><w:left w:val="single" w:sz="12" w:space="6" w:color="' + ACCENT2 + '"/></w:pBdr>'
                  '<w:shd w:val="clear" w:color="auto" w:fill="F4F6F8"/><w:wordWrap w:val="off"/>'
                  '<w:spacing w:before="60" w:after="120" w:line="240" w:lineRule="auto"/><w:ind w:left="120"/></w:pPr>'
                  f'<w:rPr>{fonts(MONO)}<w:sz w:val="14"/><w:szCs w:val="14"/></w:rPr></w:style>')
s = replace_style(s, 'VerbatimChar',
                  '<w:style w:type="character" w:customStyle="1" w:styleId="VerbatimChar"><w:name w:val="Verbatim Char"/>'
                  f'<w:basedOn w:val="DefaultParagraphFont"/><w:rPr>{fonts(MONO)}<w:color w:val="7B2C2C"/><w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr></w:style>')
s = replace_style(s, 'TableText',
                  '<w:style w:type="paragraph" w:customStyle="1" w:styleId="TableText"><w:name w:val="Table Text"/>'
                  '<w:basedOn w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:before="30" w:after="30" w:line="240" w:lineRule="auto"/></w:pPr>'
                  '<w:rPr><w:sz w:val="17"/><w:szCs w:val="17"/></w:rPr></w:style>')
s = replace_style(s, 'SourceNote',
                  '<w:style w:type="paragraph" w:customStyle="1" w:styleId="SourceNote"><w:name w:val="Source Note"/>'
                  '<w:basedOn w:val="BodyText"/><w:qFormat/><w:pPr><w:spacing w:before="60" w:after="160"/></w:pPr>'
                  '<w:rPr><w:i/><w:color w:val="595959"/><w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr></w:style>')
s = replace_style(s, 'Caption',
                  '<w:style w:type="paragraph" w:styleId="Caption"><w:name w:val="Caption"/><w:basedOn w:val="Normal"/>'
                  '<w:pPr><w:spacing w:before="40" w:after="200"/><w:jc w:val="center"/></w:pPr>'
                  '<w:rPr><w:i/><w:color w:val="404040"/><w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr></w:style>')
s = replace_style(s, 'CaptionedFigure',
                  '<w:style w:type="paragraph" w:customStyle="1" w:styleId="CaptionedFigure"><w:name w:val="Captioned Figure"/>'
                  '<w:basedOn w:val="Normal"/><w:pPr><w:keepNext/><w:spacing w:before="120" w:after="40"/><w:jc w:val="center"/></w:pPr></w:style>')
s = replace_style(s, 'Figure',
                  '<w:style w:type="paragraph" w:customStyle="1" w:styleId="Figure"><w:name w:val="Figure"/>'
                  '<w:basedOn w:val="Normal"/><w:pPr><w:keepNext/><w:jc w:val="center"/></w:pPr></w:style>')
s = replace_style(s, 'Hyperlink',
                  '<w:style w:type="character" w:styleId="Hyperlink"><w:name w:val="Hyperlink"/>'
                  f'<w:basedOn w:val="DefaultParagraphFont"/><w:rPr><w:color w:val="{ACCENT2}"/></w:rPr></w:style>')
s = replace_style(s, 'Header',
                  '<w:style w:type="paragraph" w:styleId="Header"><w:name w:val="header"/><w:basedOn w:val="Normal"/>'
                  '<w:pPr><w:pBdr><w:bottom w:val="single" w:sz="4" w:space="4" w:color="BFBFBF"/></w:pBdr><w:spacing w:after="0"/><w:jc w:val="right"/></w:pPr>'
                  '<w:rPr><w:color w:val="7F7F7F"/><w:sz w:val="16"/><w:szCs w:val="16"/></w:rPr></w:style>')
s = replace_style(s, 'Footer',
                  '<w:style w:type="paragraph" w:styleId="Footer"><w:name w:val="footer"/><w:basedOn w:val="Normal"/>'
                  '<w:pPr><w:spacing w:after="0"/><w:jc w:val="center"/></w:pPr>'
                  '<w:rPr><w:color w:val="7F7F7F"/><w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr></w:style>')
border = '<w:{0} w:val="single" w:sz="4" w:space="0" w:color="A6A6A6"/>'
borders = ''.join(border.format(b) for b in ('top', 'left', 'bottom', 'right', 'insideH', 'insideV'))
s = replace_style(s, 'Table',
                  '<w:style w:type="table" w:default="1" w:styleId="Table"><w:name w:val="Table"/><w:basedOn w:val="TableNormal"/><w:qFormat/>'
                  '<w:pPr><w:spacing w:before="0" w:after="0"/></w:pPr><w:rPr><w:sz w:val="17"/><w:szCs w:val="17"/></w:rPr>'
                  f'<w:tblPr><w:tblInd w:w="0" w:type="dxa"/><w:tblBorders>{borders}</w:tblBorders>'
                  '<w:tblCellMar><w:top w:w="40" w:type="dxa"/><w:left w:w="80" w:type="dxa"/><w:bottom w:w="40" w:type="dxa"/><w:right w:w="80" w:type="dxa"/></w:tblCellMar></w:tblPr>'
                  '<w:tblStylePr w:type="firstRow"><w:rPr><w:b/><w:bCs/><w:color w:val="FFFFFF"/></w:rPr>'
                  f'<w:tcPr><w:shd w:val="clear" w:color="auto" w:fill="{ACCENT}"/><w:vAlign w:val="center"/></w:tcPr></w:tblStylePr></w:style>')
files['word/styles.xml'] = s.encode()

# ---- header / footer parts
hdr = (f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:hdr {W}><w:p><w:pPr><w:pStyle w:val="Header"/></w:pPr>'
       f'<w:r><w:t xml:space="preserve">{HEADER_TITLE}</w:t></w:r></w:p></w:hdr>')
fld = ('<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> {0} </w:instrText></w:r>'
       '<w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>1</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>')
ftr = (f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:ftr {W}><w:p><w:pPr><w:pStyle w:val="Footer"/></w:pPr>'
       f'<w:r><w:t xml:space="preserve">{ARGS.page_label}</w:t></w:r>' + fld.format('PAGE') +
       f'<w:r><w:t xml:space="preserve">{ARGS.page_sep}</w:t></w:r>' + fld.format('NUMPAGES') + '</w:p></w:ftr>')
empty_hdr = f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:hdr {W}><w:p><w:pPr><w:spacing w:after="0"/></w:pPr></w:p></w:hdr>'
empty_ftr = f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:ftr {W}><w:p><w:pPr><w:spacing w:after="0"/></w:pPr></w:p></w:ftr>'
files['word/header1.xml'] = hdr.encode()
files['word/footer1.xml'] = ftr.encode()
files['word/header2.xml'] = empty_hdr.encode()
files['word/footer2.xml'] = empty_ftr.encode()

rels = files['word/_rels/document.xml.rels'].decode()
R = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships/'
rels = rels.replace('</Relationships>',
                    f'<Relationship Id="rIdHdr1" Type="{R}header" Target="header1.xml"/>'
                    f'<Relationship Id="rIdFtr1" Type="{R}footer" Target="footer1.xml"/>'
                    f'<Relationship Id="rIdHdr2" Type="{R}header" Target="header2.xml"/>'
                    f'<Relationship Id="rIdFtr2" Type="{R}footer" Target="footer2.xml"/></Relationships>')
files['word/_rels/document.xml.rels'] = rels.encode()

ct = files['[Content_Types].xml'].decode()
CT = 'application/vnd.openxmlformats-officedocument.wordprocessingml.'
ct = ct.replace('</Types>',
                f'<Override PartName="/word/header1.xml" ContentType="{CT}header+xml"/>'
                f'<Override PartName="/word/footer1.xml" ContentType="{CT}footer+xml"/>'
                f'<Override PartName="/word/header2.xml" ContentType="{CT}header+xml"/>'
                f'<Override PartName="/word/footer2.xml" ContentType="{CT}footer+xml"/></Types>')
files['[Content_Types].xml'] = ct.encode()

# ---- section: A4, 2 cm margins, header/footer, distinct first page (cover)
sect = ('<w:sectPr><w:headerReference w:type="default" r:id="rIdHdr1"/><w:headerReference w:type="first" r:id="rIdHdr2"/>'
        '<w:footerReference w:type="default" r:id="rIdFtr1"/><w:footerReference w:type="first" r:id="rIdFtr2"/>'
        '<w:footnotePr><w:numRestart w:val="eachSect"/></w:footnotePr>'
        '<w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1247" w:right="1134" w:bottom="1134" w:left="1134" w:header="567" w:footer="567" w:gutter="0"/>'
        '<w:titlePg/></w:sectPr>')
d = files['word/document.xml'].decode()
d = re.sub(r'<w:sectPr>.*?</w:sectPr>', sect, d, flags=re.S)
if 'xmlns:r=' not in d[:2000]:
    d = d.replace('<w:document ', '<w:document xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" ', 1)
files['word/document.xml'] = d.encode()

# ---- settings: ask Word to update fields (TOC page numbers) on open
st = files['word/settings.xml'].decode()
if '<w:updateFields' not in st:
    st = st.replace('<w:defaultTabStop', '<w:updateFields w:val="true"/><w:defaultTabStop', 1)
st = st.replace('<w:themeFontLang w:val="en-US" />', f'<w:themeFontLang w:val="{LANG}"/>')
files['word/settings.xml'] = st.encode()

with zipfile.ZipFile(DST, 'w', zipfile.ZIP_DEFLATED) as z:
    order = ['[Content_Types].xml'] + [n for n in files if n != '[Content_Types].xml']
    for n in order:
        z.writestr(n, files[n])
print('wrote', DST)
