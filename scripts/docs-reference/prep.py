#!/usr/bin/env python3
"""Make render-safe temp copies of the reference document's Markdown sources:
strip leading `Role:` lines and the YAML front matter, drop standalone `Role:`
lines, put blank lines around pipe tables and escape pipes inside inline code
in table rows. Content is unchanged.

Usage: prep.py <repo-root> <out-dir>   (writes <out-dir>/00.md ... 09.md)
"""
import re
import sys
from pathlib import Path

REPO = Path(sys.argv[1])
OUT = Path(sys.argv[2])
SOURCES = [
    'docs/06-governance/reports/pm/2026-12-23-reference-front.md',
    'docs/06-governance/reports/pm/2026-12-23-reference-ch1-overview.md',
    'docs/01-business-analysis/reports/ba/2026-12-23-reference-ch2-requirements.md',
    'docs/01-business-analysis/reports/domain-expert/2026-12-23-reference-ch3-domain.md',
    'docs/02-architecture/reports/ta/2026-12-23-reference-ch4-architecture.md',
    'docs/03-design/reports/designer/2026-12-23-reference-ch5-design.md',
    'docs/05-quality/reports/tester/2026-12-23-reference-ch6-quality.md',
    'docs/08-implementation/reports/engineer/2026-12-23-reference-ch7-implementation.md',
    'docs/06-governance/reports/pm/2026-12-23-reference-ch8-governance.md',
    'docs/06-governance/reports/pm/2026-12-23-reference-appendix-a.md',
]
ROLE = re.compile(r'^Role:\s*[a-z-]+\s*$')

OUT.mkdir(parents=True, exist_ok=True)
for i, rel in enumerate(SOURCES):
    lines = (REPO / rel).read_text(encoding='utf-8').split('\n')
    # drop leading blank / Role lines, then the YAML front matter
    while lines and (not lines[0].strip() or ROLE.match(lines[0])):
        lines.pop(0)
    if lines and lines[0].strip() == '---':
        end = next(j for j in range(1, len(lines)) if lines[j].strip() == '---')
        lines = lines[end + 1:]
    in_code = False
    out = []
    removed = 0
    for ln in lines:
        if ln.startswith('```'):
            in_code = not in_code
        if not in_code and ROLE.match(ln):
            removed += 1
            continue
        out.append(ln)
    # blank lines around pipe tables (outside code)
    fixed, in_code, added, escaped = [], False, 0, 0
    for ln in out:
        if ln.startswith('```'):
            in_code = not in_code
        is_row = not in_code and ln.lstrip().startswith('|')
        prev = fixed[-1] if fixed else ''
        if is_row and prev.strip() and not prev.lstrip().startswith('|'):
            fixed.append(''); added += 1
        if not in_code and not is_row and ln.strip() and prev.lstrip().startswith('|') and not ln.startswith('```'):
            fixed.append(''); added += 1
        if is_row and '`' in ln:
            new = re.sub(r'`[^`]*`', lambda m: re.sub(r'(?<!\\)\|', r'\\|', m.group(0)), ln)
            if new != ln:
                escaped += 1
                ln = new
        fixed.append(ln)
    text = '\n'.join(fixed).strip('\n') + '\n'
    (OUT / f'{i:02d}.md').write_text(text, encoding='utf-8')
    print(f'{Path(rel).name}: role lines removed={removed}, blank lines added={added}, '
          f'table rows with pipes escaped in code={escaped}')
