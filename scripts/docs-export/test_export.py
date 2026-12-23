#!/usr/bin/env python3
"""Tests of the Word export and the shared docs-reference scripts (stdlib unittest).

Run: python3 -B scripts/docs-export/test_export.py     (needs pandoc and rsvg-convert)
"""
import contextlib
import io
import os
import re
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REF = HERE.parent / 'docs-reference'
PANDOC = os.environ.get('PANDOC', 'pandoc')
_tmp = tempfile.TemporaryDirectory()
WORK = Path(_tmp.name).resolve()
_argv, sys.argv = sys.argv, ['export.py', str(WORK / 'repo'), str(WORK / 'tmp')]
sys.path[:0] = [str(HERE), str(REF)]
import export  # noqa: E402
sys.argv = _argv

TBLPR = ['tblStyle', 'tblpPr', 'tblOverlap', 'bidiVisual', 'tblStyleRowBandSize', 'tblStyleColBandSize',
         'tblW', 'jc', 'tblCellSpacing', 'tblInd', 'tblBorders', 'shd', 'tblLayout', 'tblCellMar', 'tblLook',
         'tblCaption', 'tblDescription']
TEXTW = 9638

LIST_TABLE = '''- An item with a table:

  | Case | Text |
  |---|---|
  | one | a long enough text to give the table a width of its own, so that pandoc writes a grid for it |

  1. A deeper item:

     | A | B |
     |---|---|
     | 1 | 2 |

| Top | Level |
|---|---|
| x | y |
'''


def run(*args):
    return subprocess.run([str(a) for a in args], capture_output=True, text=True)


def build(markdown):
    """The reference pipeline without its Lua filter: (reference.docx, out.docx)."""
    d = Path(tempfile.mkdtemp(dir=WORK))
    (d / 'a.md').write_text(markdown, encoding='utf-8')
    run(PANDOC, '-o', d / 'default.docx', '--print-default-data-file', 'reference.docx')
    r = run(sys.executable, REF / 'make_ref.py', d / 'default.docx', d / 'ref.docx')
    assert r.returncode == 0, r.stderr
    r = run(PANDOC, d / 'a.md', '-f', 'gfm', '-t', 'docx', f'--reference-doc={d / "ref.docx"}', '-o', d / 'raw.docx')
    assert r.returncode == 0, r.stderr
    r = run(sys.executable, REF / 'post.py', d / 'raw.docx', d / 'out.docx')
    assert r.returncode == 0, r.stderr
    return d / 'ref.docx', d / 'out.docx'


def part(docx, name):
    with zipfile.ZipFile(docx) as z:
        return z.read(name).decode()


def svg(name, w, h, body):
    p = export.REPO / 'docs' / name
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}">'
                 f'<title>t</title>{body}</svg>', encoding='utf-8')
    return f'docs/{name}'


def prepare(rel):
    log = io.StringIO()
    with contextlib.redirect_stdout(log):
        entry = export.prepare_image(rel, 'x.md:1')
    return entry, log.getvalue()


class Tables(unittest.TestCase):
    def test_tables_in_lists_have_valid_order_and_fit_the_page(self):  # DEF-DOCEXP-01
        doc = part(build(LIST_TABLE)[1], 'word/document.xml')
        props = re.findall(r'<w:tblPr>(.*?)</w:tblPr>', doc, re.S)
        self.assertEqual(len(props), 3)
        indents = []
        for p in props:
            names = [n for n in re.findall(r'<w:(\w+)', p) if n in TBLPR]
            self.assertEqual(names, sorted(names, key=TBLPR.index))
            self.assertEqual(names.count('tblBorders'), 1)
            ind = re.search(r'<w:tblInd [^>]*w:w="(\d+)"', p)
            indents.append(int(ind.group(1)) if ind else 0)
            width = int(re.search(r'<w:tblW [^>]*w:w="(\d+)"', p).group(1))
            self.assertEqual(indents[-1] + width, TEXTW)
        self.assertGreater(indents[0], 0)
        self.assertGreater(indents[1], indents[0])
        self.assertEqual(indents[2], 0)
        for t in re.findall(r'<w:tbl>.*?</w:tbl>', doc, re.S):
            width = int(re.search(r'<w:tblW [^>]*w:w="(\d+)"', t).group(1))
            self.assertEqual(sum(int(x) for x in re.findall(r'<w:gridCol w:w="(\d+)"', t)), width)


class Styles(unittest.TestCase):
    def test_spacing_comes_before_jc_in_every_style(self):  # F1
        styles = part(build('text\n')[0], 'word/styles.xml')
        for sid, body in re.findall(r'<w:style [^>]*w:styleId="([^"]+)".*?>(.*?)</w:style>', styles, re.S):
            if '<w:jc ' in body and '<w:spacing ' in body:
                self.assertLess(body.index('<w:spacing '), body.index('<w:jc '), sid)


class BuildCheck(unittest.TestCase):
    """The check post.py runs on every document it writes."""
    def problems(self, xml):
        import ooxml_check
        xml = f'<x xmlns:w="{ooxml_check.W[1:-1]}">{xml}</x>'
        return ooxml_check.problems({'word/document.xml': xml.encode()}, TEXTW)

    def test_wrong_table_property_order(self):
        self.assertTrue(self.problems('<w:tbl><w:tblPr><w:tblW w:w="100"/><w:tblBorders><w:top/></w:tblBorders>'
                                      '<w:jc w:val="left"/></w:tblPr></w:tbl>'))

    def test_indent_plus_width_too_wide(self):
        self.assertTrue(self.problems('<w:tbl><w:tblPr><w:tblW w:type="dxa" w:w="9638"/>'
                                      '<w:tblInd w:w="720"/></w:tblPr></w:tbl>'))

    def test_wrong_paragraph_property_order(self):
        self.assertTrue(self.problems('<w:pPr><w:jc w:val="center"/><w:spacing w:after="0"/></w:pPr>'))

    def test_good_table(self):
        self.assertEqual(self.problems('<w:tbl><w:tblPr><w:tblW w:type="dxa" w:w="8918"/><w:jc w:val="left"/>'
                                       '<w:tblInd w:w="720"/></w:tblPr></w:tbl>'), [])


class Figures(unittest.TestCase):
    def test_height_limited_diagram_is_cut_between_boxes(self):  # DEF-DOCEXP-02
        boxes = [(100, y, 400, 90) for y in range(120, 1120, 130)] + [(800, 130, 500, 380)]
        body = '<rect x="40" y="80" width="520" height="1080"/><rect x="760" y="80" width="560" height="470"/>'
        body += ''.join(f'<rect x="{x}" y="{y}" width="{w}" height="{h}"/>'
                        f'<text x="{x + 9}" y="{y + 40}" font-size="13">box</text>' for x, y, w, h in boxes)
        rel = svg('tall.svg', 1400, 1220, body)
        entry, log = prepare(rel)
        self.assertEqual(entry['orient'], 'landscape')
        self.assertEqual(len(entry['slices']), 2)
        self.assertGreaterEqual(13 * entry['slices'][0]['w'] * 96 / 1400 * 0.75, 6.0)
        self.assertNotIn('WARN', log)
        # the shared cut row crosses no box
        cut = entry['slices'][0]['h'] / entry['slices'][0]['w'] * 1400
        self.assertFalse([b for b in boxes if b[1] - 8 < cut < b[1] + b[3] + 8], cut)

    def test_small_text_is_reported(self):
        rel = svg('small.svg', 1700, 545, '<text x="9" y="99" font-size="10">tiny</text>')
        _, log = prepare(rel)
        self.assertRegex(log, r'WARN docs/small\.svg: .*4\.3 pt.*6')


class Markdown(unittest.TestCase):
    def test_images_in_tilde_and_backtick_fences_are_not_images(self):  # F5
        text = '~~~\n![a](no.svg)\n```\n![b](no.svg)\n~~~\n![c](yes.svg)\n````\n```\n![d](no.svg)\n````\n'
        self.assertEqual([t for _, _, t in export.find_images('x.md', text.split('\n'))], ['yes.svg'])

    def test_failure_log_ends_with_the_reason(self):  # F5
        err = io.StringIO()
        with contextlib.redirect_stderr(err), self.assertRaises(SystemExit):
            export.die('pandoc failed\nreason\n\n')
        self.assertEqual(err.getvalue().split('\n')[-2:], ['reason', ''])

    def test_pandoc_failure_ends_with_its_message_not_the_traceback(self):  # F5
        err = 'Error running filter x.lua:\nx.lua:9: image not prepared: a.png\nstack traceback:\n\tx.lua:9: in f\n'
        self.assertEqual(export.pandoc_reason(err), 'Error running filter x.lua: x.lua:9: image not prepared: a.png')


if __name__ == '__main__':
    unittest.main()
