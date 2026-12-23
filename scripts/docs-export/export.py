#!/usr/bin/env python3
"""Export vuretro's baseline documents (English, from the current Markdown) to Word.

Usage (normally through build.sh): export.py <repo-root> <tmp-dir>
Environment: BUILD_DATE (default today), PANDOC (default pandoc), RSVG (default
rsvg-convert).

One .docx per document (all ADRs in one combined file) under
docs/presentation/baseline/<folder>/, plus docs/presentation/baseline/README.md.
House style (reference.docx, Lua filter, table post-processing) is shared with
scripts/docs-reference. Images: paths resolve from each source file's folder; SVG
is rendered to PNG at 2x with rsvg-convert; wide diagrams go on landscape pages,
tall sequence diagrams are cut at blank rows into parts. A missing image stops the
build. Everything is written to the tmp dir first; the outputs are replaced only
when every document built.
"""
import datetime
import json
import math
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REF = HERE.parent / 'docs-reference'
sys.path.insert(0, str(REF))
import prep  # noqa: E402  (shared Markdown clean-up of the reference build)

REPO = Path(sys.argv[1]).resolve()
TMP = Path(sys.argv[2]).resolve()
OUT = REPO / 'docs/presentation/baseline'
PANDOC = os.environ.get('PANDOC', 'pandoc')
RSVG = os.environ.get('RSVG', 'rsvg-convert')
BUILD_DATE = os.environ.get('BUILD_DATE') or datetime.date.today().isoformat()
READER = 'gfm+attributes+fenced_divs+implicit_figures-raw_html'

# page geometry (twips from make_ref.py: A4, 2 cm sides, 2.2 cm top, 2 cm bottom)
PX = 96.0                                     # CSS px per inch
TEXT_W = {'portrait': 9638 / 1440, 'landscape': 14570 / 1440}
MAX_H = {'portrait': 9.0, 'landscape': 6.0}   # room left for the caption and a note
MIN_PT = 6.0                                  # smallest diagram text we aim for, in points (else a warning)
CUT_PT = 5.0                                  # below this a diagram limited by its height is cut in parts
LABEL_GAP = 26                                # SVG units from a label down to its arrow

SINGLE = [
    'docs/00-overview/CHARTER.md',
    'docs/00-overview/PLAN.md',
    'docs/01-business-analysis/SRS.md',
    'docs/01-business-analysis/USE-CASES.md',
    'docs/01-business-analysis/GLOSSARY.md',
    # every spec in spec/ is appended below
    'docs/02-architecture/ARCHITECTURE.md',
    'docs/02-architecture/DATA-DICTIONARY.md',
    'docs/02-architecture/INTERFACE-SPEC.md',
    'docs/02-architecture/SECURITY-PRIVACY.md',
    'docs/03-design/UI.md',
    'docs/03-design/SCREEN-INVENTORY.md',
    'docs/05-quality/TEST-PLAN.md',
    'docs/06-governance/process.md',
    'docs/08-implementation/DEVELOPMENT.md',
    'docs/08-implementation/RELEASE.md',
]
ADR_DIR = 'docs/02-architecture/adr'
ADR_OUT = '02-architecture/adr/ADRs.docx'


def die(msg):
    sys.stdout.flush()  # keep the error the last line of a redirected log
    print('ERROR: ' + msg.rstrip(), file=sys.stderr)
    sys.exit(1)


def pandoc_reason(stderr):
    """The message of a pandoc failure on one line, without the Lua traceback."""
    return ' '.join(stderr.split('stack traceback:')[0].split())


def git(*args):
    return subprocess.run(['git', '-C', str(REPO), *args], capture_output=True, text=True,
                          check=True).stdout.strip()


# ------------------------------------------------------------------ documents
def doc_list():
    docs = []
    specs = sorted((REPO / 'docs/01-business-analysis/spec').glob('*.md'))
    for rel in SINGLE:
        docs.append({'kind': 'single', 'sources': [rel]})
        if rel.endswith('GLOSSARY.md'):
            for p in specs:  # CLEANROOM-LOG.md is included when it exists
                docs.append({'kind': 'single', 'sources': [str(p.relative_to(REPO))]})
        if rel.endswith('SECURITY-PRIVACY.md'):
            adrs = sorted((REPO / ADR_DIR).glob('ADR-*.md'),
                          key=lambda p: int(re.match(r'ADR-(\d+)', p.name).group(1)))
            docs.append({'kind': 'adr', 'sources': [f'{ADR_DIR}/README.md'] +
                         [str(p.relative_to(REPO)) for p in adrs]})
    for d in docs:
        first = d['sources'][0]
        if not (REPO / first).is_file():
            die(f'source missing: {first}')
        if d['kind'] == 'adr':
            d['out'] = ADR_OUT
        else:
            d['out'] = str(Path(first).relative_to('docs').with_suffix('.docx'))
    return docs


def parse_front(lines):
    meta = []
    for ln in lines or []:
        m = re.match(r'^([A-Za-z][\w-]*):\s?(.*)$', ln)
        if m and not ln[:1].isspace():
            v = m.group(2).strip()
            meta.append([m.group(1), '' if re.fullmatch(r'[>|][-+]?', v) else v])  # YAML block scalar
        elif meta and ln.strip():
            meta[-1][1] = (meta[-1][1] + ' ' + ln.strip()).strip()
    for kv in meta:
        v = kv[1]
        if len(v) >= 2 and v[0] == v[-1] and v[0] in '"\'':
            kv[1] = v[1:-1]
    return meta


def plain_title(md):
    t = re.sub(r'\[([^\]]*)\]\([^)]*\)', r'\1', md)
    t = re.sub(r'\s*\{#[^}]*\}\s*$', '', t)
    return re.sub(r'[`*_]', '', t).strip()


def first_h1(lines):
    for ln, in_code in zip(lines, prep.code_mask(lines)):
        if not in_code and ln.startswith('# '):
            return ln[2:].strip()
    return None


IMG = re.compile(r'!\[((?:[^\]\\]|\\.)*)\]\(\s*<?([^)\s>]+)>?(?:\s+"[^"]*")?\s*\)')


def find_images(rel, lines):
    """Image references outside code fences: [(line_no, alt, target)]."""
    out = []
    for i, (ln, in_code) in enumerate(zip(lines, prep.code_mask(lines)), 1):
        if in_code:
            continue
        scan = re.sub(r'`[^`]*`', '', ln)
        for m in IMG.finditer(scan):
            out.append((i, m.group(1), m.group(2)))
        if re.search(r'!\[[^\]]*\]\[[^\]]*\]', scan) or re.search(r'<img\b', scan, re.I):
            die(f'{rel}:{i}: reference-style or HTML image is not supported by the export; '
                f'use ![alt](path)')
    return out


def resolve(src_rel, target):
    if re.match(r'^[a-z]+:', target):
        return None
    target = target.split('#')[0]
    base = Path(src_rel).parent
    p = (REPO / base / target).resolve() if not target.startswith('/') else (REPO / target[1:]).resolve()
    try:
        return str(p.relative_to(REPO))
    except ValueError:
        return str(p)


# ------------------------------------------------------------------ images
def num(attrs, name, default=None):
    m = re.search(r'\b' + name + r'="\s*(-?[\d.]+)', attrs)
    return float(m.group(1)) if m else default


def svg_geometry(text, rel):
    root = re.search(r'<svg\b[^>]*>', text)
    if not root:
        die(f'{rel}: no <svg> root element')
    r = root.group(0)
    vb = re.search(r'viewBox="\s*([-\d.]+)[\s,]+([-\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)', r)
    w, h = num(r, 'width'), num(r, 'height')
    if vb:
        vb = tuple(float(x) for x in vb.groups())
        w = w or vb[2]
        h = h or vb[3]
    elif w and h:
        vb = (0.0, 0.0, w, h)
    else:
        die(f'{rel}: SVG has neither viewBox nor width/height')
    return r, vb, w, h


def svg_obstacles(text, total_h, gap=LABEL_GAP):
    """Vertical bands (viewBox units) a cut must not cross, and the large frames
    (phase boxes of a sequence diagram); a cut between frames is preferred."""
    body = re.sub(r'<defs\b.*?</defs>', '', text, flags=re.S)
    bands, frames = [], []
    for m in re.finditer(r'<text\b([^>]*)>', body):
        y, fs = num(m.group(1), 'y'), num(m.group(1), 'font-size', 13.0)
        if y is not None:
            # a message label sits just above its arrow: keep both on one side of a cut
            bands.append((y - fs * 1.05, y + fs * 0.4 + gap))
    for m in re.finditer(r'<rect\b([^>]*)>', body):
        y, hh = num(m.group(1), 'y', 0.0), num(m.group(1), 'height', 0.0)
        if hh <= 300:
            bands.append((y - 3, y + hh + gap))
        elif hh < 0.9 * total_h:  # not the background
            frames.append((y, y + hh))
    for m in re.finditer(r'<circle\b([^>]*)>', body):
        cy, rr = num(m.group(1), 'cy', 0.0), num(m.group(1), 'r', 0.0)
        bands.append((cy - rr - 3, cy + rr + 3))
    for m in re.finditer(r'<line\b([^>]*)>', body):
        y1, y2 = num(m.group(1), 'y1', 0.0), num(m.group(1), 'y2', 0.0)
        if abs(y1 - y2) <= 60:
            bands.append((min(y1, y2) - 8, max(y1, y2) + 8))
    for m in re.finditer(r'<(?:path|polygon|polyline)\b([^>]*)>', body):
        a = m.group(1)
        d = re.search(r'\b(?:d|points)="([^"]*)"', a)
        if not d:
            continue
        ys = path_ys(d.group(1))
        if ys and max(ys) - min(ys) <= 60:
            bands.append((min(ys) - 8, max(ys) + 8))
    return bands, frames


def path_ys(d):
    """Absolute y values of a path (M/L/H/V/C/Q/T/S/A/Z) or a points list."""
    toks = re.findall(r'[A-Za-z]|-?\d*\.?\d+(?:e-?\d+)?', d)
    if toks and not re.match(r'[A-Za-z]', toks[0]):  # points="x,y x,y"
        nums = [float(t) for t in toks]
        return nums[1::2]
    ys, cmd, args, cur_y = [], None, [], 0.0
    per = {'M': 2, 'L': 2, 'T': 2, 'H': 1, 'V': 1, 'C': 6, 'S': 4, 'Q': 4, 'A': 7, 'Z': 0}

    def flush():
        nonlocal cur_y
        n = per.get(cmd.upper(), 0)
        if n == 0:
            return
        for k in range(0, len(args) - n + 1, n):
            grp = args[k:k + n]
            rel = cmd.islower()
            if cmd.upper() == 'H':
                ys.append(cur_y)
                continue
            if cmd.upper() == 'V':
                cur_y = grp[0] + (cur_y if rel else 0)
            elif cmd.upper() == 'A':
                cur_y = grp[6] + (cur_y if rel else 0)
            else:
                pts = grp[1::2]
                if rel:
                    ys.extend(cur_y + p for p in pts[:-1])
                    cur_y = cur_y + pts[-1]
                else:
                    ys.extend(pts[:-1])
                    cur_y = pts[-1]
            ys.append(cur_y)
    for t in toks:
        if re.match(r'[A-Za-z]', t):
            if cmd:
                flush()
            cmd, args = t, []
        else:
            args.append(float(t))
    if cmd:
        flush()
    return ys


def participant_band(text, vb):
    """The participant row of a sequence diagram: from the top of the boxes the
    lifelines hang from to the start of the lifelines (viewBox units), or None."""
    starts = [float(m.group(2)) for m in re.finditer(r'<path d="M\s*([\d.]+)[ ,]+([\d.]+)\s*V\s*([\d.]+)"', text)
              if float(m.group(3)) - float(m.group(2)) > 0.5 * vb[3]]
    if len(starts) < 2:
        return None
    y1 = min(starts)
    tops = [num(m.group(1), 'y', 0.0) for m in re.finditer(r'<rect\b([^>]*)>', text)
            if abs(num(m.group(1), 'y', 0.0) + num(m.group(1), 'height', 0.0) - y1) <= 6]
    if not tops:
        return None
    return (max(vb[1], min(tops) - 12), y1 + 6)


def cut_points(text, vb, max_units, rel, later_max=None):
    """Cut y positions (viewBox units) so the first part is at most max_units tall
    and every later part at most later_max (room kept for the repeated header)."""
    bands, frames = svg_obstacles(text, vb[3])
    y0, total = vb[1], vb[1] + vb[3]
    first_max, later_max = max_units, (later_max or max_units)

    def free(y):
        return not any(a < y < b for a, b in bands)

    def in_frame(y):
        return any(a + 1 < y < b - 1 for a, b in frames)

    cuts, start = [], y0
    max_units = first_max
    while total - start > max_units:
        hi = start + max_units
        pick = None
        for lo_frac, need_frame_free in ((0.55, True), (0.35, False)):
            y = math.floor(hi)
            while y > start + lo_frac * max_units:
                if free(y) and (not need_frame_free or not in_frame(y)):
                    pick = y
                    break
                y -= 1
            if pick is not None:
                break
        if pick is None:
            print(f'  WARN {rel}: no blank row for a cut near y={hi:.0f}; cut there anyway')
            pick = hi
        else:  # middle of the blank gap
            top = pick
            while top - 1 > start and free(top - 1) and in_frame(top - 1) == in_frame(pick) \
                    and pick - top < 80:
                top -= 1
            pick = (top + pick) / 2
        cuts.append(pick)
        start = pick
        max_units = later_max
    return cuts


def balanced_cut(text, vb, max_units):
    """One cut (viewBox units) for a diagram that fits on two pages: the blank row
    that crosses the fewest group frames, then the one nearest the middle."""
    bands, frames = svg_obstacles(text, vb[3], gap=3)
    y0, y1 = vb[1], vb[1] + vb[3]
    runs = []  # [frames crossed, first row, last row] of each blank gap
    for y in range(math.ceil(y1 - max_units), math.floor(y0 + max_units) + 1):
        if any(a < y < b for a, b in bands):
            continue
        crossed = sum(a < y < b for a, b in frames)
        if runs and runs[-1][0] == crossed and runs[-1][2] == y - 1:
            runs[-1][2] = y
        else:
            runs.append([crossed, y, y])
    if not runs:
        return None
    _, a, b = min(runs, key=lambda r: (r[0], abs((r[1] + r[2]) / 2 - (y0 + y1) / 2)))
    return (a + b) / 2  # the middle of the gap, so neither part touches a box


def png_size(path):
    with open(path, 'rb') as f:
        head = f.read(24)
    if head[:8] != b'\x89PNG\r\n\x1a\n':
        return None
    return int.from_bytes(head[16:20], 'big'), int.from_bytes(head[20:24], 'big')


IMG_CACHE = {}


def prepare_image(rel, where):
    if rel in IMG_CACHE:
        return IMG_CACHE[rel]
    path = REPO / rel
    if not path.is_file():
        die(f'{where}: image not found: {rel}')
    ext = path.suffix.lower()
    stem = re.sub(r'[^A-Za-z0-9]+', '-', rel)
    entry = {'title': '', 'slices': []}
    if ext == '.svg':
        text = path.read_text(encoding='utf-8')
        if re.search(r'(?:xlink:)?href="(?!#)', text):
            die(f'{rel}: SVG links an external resource; the export cannot render it safely')
        root, vb, w, h = svg_geometry(text, rel)
        t = re.search(r'<title\b[^>]*>(.*?)</title>', text, re.S)
        if t:
            entry['title'] = re.sub(r'\s+', ' ', t.group(1)).strip()
        fonts = [float(x) for x in re.findall(r'font-size="\s*([\d.]+)', text)]
        min_font = min(fonts) if fonts else 12.0

        def fit(o, hh=h):
            return min(1.0, TEXT_W[o] * PX / w, MAX_H[o] * PX / hh)
        sp, sl = fit('portrait'), fit('landscape')
        pt = lambda s: min_font * s * 0.75  # noqa: E731
        if pt(sp) >= MIN_PT or sp >= 0.9 * sl:
            orient, scale = 'portrait', sp
        else:
            orient, scale = 'landscape', sl
        cuts = []
        if pt(scale) < MIN_PT and h > 0.9 * w:
            # tall diagram: full landscape width, cut into parts at blank rows
            orient = 'landscape'
            scale = min(1.0, TEXT_W[orient] * PX / w)
            max_units = MAX_H[orient] * PX / scale * vb[3] / h
            band = participant_band(text, vb)
            head_h = (band[1] - band[0]) if band else 0
            cuts = cut_points(text, vb, max_units, rel, max_units - head_h)
        elif pt(scale) < CUT_PT:
            # as wide as a landscape page allows, on two pages, when that makes the text readable
            wide = min(1.0, TEXT_W['landscape'] * PX / w)
            max_units = MAX_H['landscape'] * PX / wide * vb[3] / h
            cut = balanced_cut(text, vb, max_units) if vb[3] <= 2 * max_units and pt(wide) >= MIN_PT else None
            if cut is not None:
                orient, scale, cuts, head_h = 'landscape', wide, [cut], 0
        if round(pt(scale), 1) < MIN_PT:
            print(f'  WARN {rel}: smallest text prints at {pt(scale):.1f} pt, below the {MIN_PT:g} pt aim')
        edges = [vb[1]] + cuts + [vb[1] + vb[3]]
        for i in range(len(edges) - 1):
            a, b = edges[i], edges[i + 1]
            out = TMP / 'img' / f'{stem}-{i + 1}.png'
            out.parent.mkdir(parents=True, exist_ok=True)
            hh = head_h if (i > 0 and cuts) else 0  # repeat the participant row on later parts
            units = (b - a) + hh
            if len(edges) == 2:
                src = path
            else:
                inner = text[text.index(root) + len(root):text.rindex('</svg>')]
                new_root = re.sub(r'\bviewBox="[^"]*"', f'viewBox="0 0 {vb[2]:g} {units:g}"', root)
                new_root = re.sub(r'\bheight="[^"]*"', f'height="{units * h / vb[3]:g}"', new_root, count=1)
                parts = []
                if hh:
                    parts.append(f'<svg x="0" y="0" width="{vb[2]:g}" height="{hh:g}" '
                                 f'viewBox="{vb[0]:g} {band[0]:g} {vb[2]:g} {hh:g}">{inner}</svg>'
                                 f'<line x1="0" y1="{hh:g}" x2="{vb[2]:g}" y2="{hh:g}" stroke="#8D86A8" '
                                 f'stroke-width="1" stroke-dasharray="2 3"/>')
                parts.append(f'<svg x="0" y="{hh:g}" width="{vb[2]:g}" height="{b - a:g}" '
                             f'viewBox="{vb[0]:g} {a:g} {vb[2]:g} {b - a:g}">{inner}</svg>')
                src = TMP / 'img' / f'{stem}-{i + 1}.svg'
                src.write_text(new_root + ''.join(parts) + '</svg>\n', encoding='utf-8')
            r = subprocess.run([RSVG, '-z', '2', '-f', 'png', '-o', str(out), str(src)],
                               capture_output=True, text=True)
            if r.returncode != 0 or not out.is_file():
                die(f'{rel}: rsvg-convert failed: {r.stderr.strip()}')
            part_h_px = units * h / vb[3]
            entry['slices'].append({'png': str(out), 'w': round(w * scale / PX, 3),
                                    'h': round(part_h_px * scale / PX, 3)})
        entry['orient'] = orient
        entry['note'] = (f'{w:g}x{h:g} svg -> {orient}, {len(entry["slices"])} part(s), '
                         f'{w * scale / PX:.2f} in wide, smallest text {pt(scale):.1f} pt')
    elif ext in ('.png', '.jpg', '.jpeg', '.gif'):
        size = png_size(path) if ext == '.png' else None
        if not size:
            die(f'{rel}: only PNG and SVG images are supported by the export')
        w, h = size
        scale = min(1.0, TEXT_W['portrait'] * PX / w, MAX_H['portrait'] * PX / h)
        out = TMP / 'img' / f'{stem}-1.png'
        out.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, out)
        entry['orient'] = 'portrait'
        entry['slices'].append({'png': str(out), 'w': round(w * scale / PX, 3),
                                'h': round(h * scale / PX, 3)})
        entry['note'] = f'{w}x{h} png -> portrait, {w * scale / PX:.2f} in wide (scale {scale:.2f})'
    else:
        die(f'{where}: unsupported image type: {rel}')
    IMG_CACHE[rel] = entry
    return entry


# ------------------------------------------------------------------ build
def build_doc(doc, index, head, all_docs):
    sources = doc['sources']
    parts, metas, images = [], [], {}
    sizes = []  # of every picture, in document order
    referenced = 0
    title = None
    status = None
    for k, rel in enumerate(sources):
        raw = (REPO / rel).read_text(encoding='utf-8').split('\n')
        front, body = prep.split_front(raw)
        meta = parse_front(front)
        body, _ = prep.drop_role_lines(body)
        for ln_no, alt, target in find_images(rel, body):
            if re.match(r'^[a-z]+:', target):
                die(f'{rel}: remote image is not supported: {target}')
            img_rel = resolve(rel, target)
            entry = prepare_image(img_rel, f'{rel}:{ln_no}')
            images[img_rel] = entry
            referenced += 1
            sizes += [f'{s["w"]}x{s["h"]}' for s in entry['slices']]
        body, _, _ = prep.fix_tables(body)
        fm = dict(meta)
        h1 = first_h1(body)
        if k == 0:
            title = fm.get('title') or (plain_title(h1) if h1 else Path(rel).stem)
            status = fm.get('status')
        metas.append(meta)
        if doc['kind'] == 'single':
            block = ([f'::: {{.vr-meta .vr-cover idx="{k}"}}', 'meta', ':::', ''] if meta else [])
            parts.append('\n'.join(block + body))
        else:
            anchor = 'adr-index' if Path(rel).name == 'README.md' else \
                'adr-' + re.match(r'ADR-(\d+)', Path(rel).name).group(1)
            out, done = [], False
            for ln, in_code in zip(body, prep.code_mask(body)):
                if not done and not in_code and ln.startswith('# '):
                    out.append(ln.rstrip() + ' {#' + anchor + '}')
                    out.append('')
                    if meta:
                        out += [f'::: {{.vr-meta idx="{k}"}}', 'meta', ':::', '']
                    done = True
                    continue
                out.append(ln)
            if not done:
                die(f'{rel}: no level-1 heading to anchor the ADR')
            parts.append('\n'.join(out))
    expected = len(sizes)
    text = '\n\n'.join(p.strip('\n') for p in parts) + '\n'
    work = TMP / f'doc{index:02d}'
    work.mkdir(parents=True, exist_ok=True)
    (work / 'src.md').write_text(text, encoding='utf-8')

    first = sources[0]
    last_change = git('log', '-1', '--format=%h', '--', *sources) or 'uncommitted'
    dirty = git('status', '--porcelain', '--', *sources)
    head_txt = head + (' (with uncommitted changes)' if dirty else '')
    if doc['kind'] == 'adr':
        src_label = f'{ADR_DIR}/ (README.md, then {Path(sources[1]).name[:7]} to {Path(sources[-1]).name[:7]})'
        subtitle = 'Index and all architecture decision records in one file'
    else:
        src_label = first
        subtitle = ''
    cover_lines = [
        f'Source: {src_label}',
        f'Source commit: {head_txt}; last change to the source: {last_change}',
        f'Build date: {BUILD_DATE}',
        f'Status: {status or "not stated in the source"}',
        'Generated from the Markdown source by scripts/docs-export/build.sh. '
        'Edit the source, not this file.',
    ]
    doc_map = {}
    adr_ids = {}
    for d in all_docs:
        for s in d['sources']:
            doc_map[s] = d['out']
    if doc['kind'] == 'adr':
        for s in sources:
            n = re.match(r'ADR-(\d+)', Path(s).name)
            adr_ids[s] = 'adr-' + n.group(1) if n else 'adr-index'
    manifest = {
        'srcdir': str(Path(first).parent),
        'self_out': doc['out'],
        'self_sources': sources,
        'docs': doc_map,
        'adr_ids': adr_ids,
        'meta': metas,
        'images': images,
        'kind': doc['kind'],
        'cover': {'title': title, 'subtitle': subtitle, 'lines': cover_lines,
                  'kicker': 'vuretro — baseline document'},
    }
    (work / 'manifest.json').write_text(json.dumps(manifest, ensure_ascii=False, indent=1), encoding='utf-8')
    header = f'vuretro — {title}'
    subprocess.run([PANDOC, '-o', str(work / 'ref-default.docx'), '--print-default-data-file',
                    'reference.docx'], check=True)
    subprocess.run([sys.executable, str(REF / 'make_ref.py'), str(work / 'ref-default.docx'),
                    str(work / 'reference.docx'), '--header', header, '--lang', 'en-US',
                    '--page-label', 'Page ', '--page-sep', ' of '], check=True, stdout=subprocess.DEVNULL)
    r = subprocess.run([PANDOC, str(work / 'src.md'), '-f', READER, '-t', 'docx',
                        f'--reference-doc={work / "reference.docx"}', f'--resource-path={REPO}',
                        f'--lua-filter={HERE / "export.lua"}', f'--lua-filter={REF / "refdoc.lua"}',
                        '-M', f'vr-manifest={work / "manifest.json"}', '-M', 'lang=en-US',
                        '--syntax-highlighting=none', '-o', str(work / 'raw.docx')],
                       capture_output=True, text=True)
    if r.returncode != 0:
        print(r.stderr.rstrip())
        die(f'pandoc failed for {first}: {pandoc_reason(r.stderr)}')
    for line in r.stderr.splitlines():
        print('  pandoc: ' + line)
    r = subprocess.run([sys.executable, str(REF / 'post.py'), str(work / 'raw.docx'), str(work / 'out.docx'),
                        '--title', title, '--creator', 'vuretro docs export',
                        '--expect-drawings', str(expected), '--picture-sizes', ','.join(sizes),
                        '--drop-custom', 'vr-',
                        '--strip-prefix', str(TMP / 'img') + '/'], capture_output=True, text=True)
    if r.returncode != 0:
        die(f'post-processing failed for {first}: {r.stderr.strip() or r.stdout.strip()}')
    post_note = r.stdout.strip().replace('\n', '; ')
    print(f'{doc["out"]}: {referenced} image reference(s), {expected} picture(s); {post_note}')
    for rel, e in images.items():
        print(f'  image {rel}: {e["note"]}')
    return {'out': doc['out'], 'file': work / 'out.docx', 'title': title, 'source': src_label,
            'last': last_change, 'status': status or 'not stated', 'refs': referenced,
            'pictures': expected}


def write_readme(results, head):
    rows = []
    for r in results:
        rows.append(f'| {r["title"]} | [{r["out"]}]({r["out"]}) | `{r["source"]}` | {r["last"]} | '
                    f'{r["status"]} | {r["refs"]} / {r["pictures"]} |')
    text = f'''---
id: BASELINE-DOCX-INDEX
status: generated
date: {BUILD_DATE}
author-role: engineer
sources: scripts/docs-export/build.sh (generated file; do not edit by hand)
links: docs/presentation/README.md; scripts/docs-reference/
---
# Baseline documents in Word format

Generated by `scripts/docs-export/build.sh` from the Markdown sources at commit {head} on {BUILD_DATE}.
The Markdown files stay the source of truth; rebuild after a change instead of editing a `.docx`.
"Last change" is the last commit that touched the source; "Images" is image references in the
source / pictures embedded (a tall diagram is split into parts, so the second number can be larger).

| Document | Word file | Source | Last change | Status | Images |
|---|---|---|---|---|---|
''' + '\n'.join(rows) + f'''

Rebuild from the repository root: `scripts/docs-export/build.sh` (needs pandoc 3.x, rsvg-convert,
python3 and git; nothing else). Build date and commit: {BUILD_DATE}, {head}.
'''
    (TMP / 'README.md').write_text(text, encoding='utf-8')


def main():
    head = git('rev-parse', '--short', 'HEAD')
    docs = doc_list()
    results = [build_doc(d, i, head, docs) for i, d in enumerate(docs)]
    write_readme(results, head)
    # every document built: replace the outputs
    produced = set()
    for r in results:
        dst = OUT / r['out']
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(r['file'], dst)
        produced.add(dst.resolve())
    shutil.copyfile(TMP / 'README.md', OUT / 'README.md')
    for old in OUT.rglob('*.docx'):
        if old.resolve() not in produced:
            print(f'removing stale export {old.relative_to(REPO)}')
            old.unlink()
    total = sum((OUT / r['out']).stat().st_size for r in results)
    print(f'{len(results)} documents written to {OUT.relative_to(REPO)} ({total / 1e6:.1f} MB)')


if __name__ == '__main__':
    main()
