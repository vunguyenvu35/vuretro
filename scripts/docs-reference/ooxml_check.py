"""Build-time check of a .docx: property order (the OOXML schema fixes it) and table width.

Used by post.py on every document it writes, for the reference document and the export.
"""
import xml.etree.ElementTree as ET

W = '{http://schemas.openxmlformats.org/wordprocessingml/2006/main}'
ORDER = {
    'tblPr': 'tblStyle tblpPr tblOverlap bidiVisual tblStyleRowBandSize tblStyleColBandSize tblW jc '
             'tblCellSpacing tblInd tblBorders shd tblLayout tblCellMar tblLook tblCaption tblDescription',
    'tcPr': 'cnfStyle tcW gridSpan hMerge vMerge tcBorders shd noWrap tcMar textDirection tcFitText vAlign hideMark',
    'pPr': 'pStyle keepNext keepLines pageBreakBefore framePr widowControl numPr suppressLineNumbers pBdr shd '
           'tabs suppressAutoHyphens kinsoku wordWrap overflowPunct topLinePunct autoSpaceDE autoSpaceDN bidi '
           'adjustRightInd snapToGrid spacing ind contextualSpacing mirrorIndents suppressOverlap jc '
           'textDirection textAlignment textboxTightWrap outlineLvl divId cnfStyle rPr sectPr pPrChange',
    'rPr': 'rStyle rFonts b bCs i iCs caps smallCaps strike dstrike outline shadow emboss imprint noProof '
           'snapToGrid vanish webHidden color spacing w kern position sz szCs highlight u effect bdr shd '
           'fitText vertAlign rtl cs em lang eastAsianLayout specVanish oMath',
}
ORDER = {k: v.split() for k, v in ORDER.items()}


def _num(props, name):
    el = props.find(W + name)
    return int(el.get(W + 'w') or 0) if el is not None and el.get(W + 'type', 'dxa') == 'dxa' else 0


def problems(files, text_width):
    """Problems in the parts {name: bytes}, as a list of messages (empty when all is well)."""
    out = []
    for name, data in files.items():
        if not (name.startswith('word/') and name.endswith('.xml')):
            continue
        tables, where = 0, name
        for el in ET.fromstring(data).iter():
            tag = el.tag.replace(W, '')
            if tag == 'style':
                where = f'{name}, style {el.get(W + "styleId")}'
            elif tag == 'tbl':
                tables += 1
                where = f'{name}, table {tables}'
                props = el.find(W + 'tblPr')
                if props is not None and _num(props, 'tblInd') + _num(props, 'tblW') > text_width:
                    out.append(f'{where}: indent {_num(props, "tblInd")} plus width {_num(props, "tblW")} '
                               f'is more than the text width {text_width}')
            elif tag in ORDER:
                known = [c.tag.replace(W, '') for c in el if c.tag.replace(W, '') in ORDER[tag]]
                if known != sorted(known, key=ORDER[tag].index):
                    out.append(f'at or after {where}: wrong order in {tag}: {" ".join(known)}')
    return out
