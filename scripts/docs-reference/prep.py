#!/usr/bin/env python3
"""Make render-safe temp copies of the reference document's Markdown sources:
strip leading `Role:` lines and the YAML front matter, drop standalone `Role:`
lines, put blank lines around pipe tables and escape pipes inside inline code
in table rows. Content is unchanged.

Usage: prep.py <repo-root> <out-dir>   (writes <out-dir>/00.md ... 09.md)

The functions below are shared with scripts/docs-export/export.py.
"""
import re
import sys
from pathlib import Path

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


def split_front(lines):
    """Drop leading blank / Role lines, then split off the YAML front matter.
    Returns (front_matter_lines or None, body_lines)."""
    lines = list(lines)
    while lines and (not lines[0].strip() or ROLE.match(lines[0])):
        lines.pop(0)
    if lines and lines[0].strip() == '---':
        end = next(j for j in range(1, len(lines)) if lines[j].strip() == '---')
        return lines[1:end], lines[end + 1:]
    return None, lines


def code_mask(lines):
    """For each line, True when it belongs to a fenced code block (``` or ~~~,
    the fence lines included)."""
    mask, fence = [], None
    for ln in lines:
        m = re.match(r' {0,3}(`{3,}|~{3,})(.*)$', ln)
        if fence is None:
            if m and not (m.group(1)[0] == '`' and '`' in m.group(2)):
                fence = m.group(1)
            mask.append(fence is not None)
        else:
            mask.append(True)
            if m and m.group(1).startswith(fence) and not m.group(2).strip():
                fence = None
    return mask


def drop_role_lines(lines):
    """Drop standalone `Role:` lines outside code fences. Returns (lines, removed)."""
    out = []
    removed = 0
    for ln, in_code in zip(lines, code_mask(lines)):
        if not in_code and ROLE.match(ln):
            removed += 1
            continue
        out.append(ln)
    return out, removed


def fix_tables(lines):
    """Blank lines around pipe tables (outside code) and `\\|` for pipes inside
    inline code in table rows. Returns (lines, added, escaped)."""
    fixed, added, escaped = [], 0, 0
    for ln, in_code in zip(lines, code_mask(lines)):
        is_row = not in_code and ln.lstrip().startswith('|')
        prev = fixed[-1] if fixed else ''
        if is_row and prev.strip() and not prev.lstrip().startswith('|'):
            fixed.append(''); added += 1
        if not in_code and not is_row and ln.strip() and prev.lstrip().startswith('|'):
            fixed.append(''); added += 1
        if is_row and '`' in ln:
            new = re.sub(r'`[^`]*`', lambda m: re.sub(r'(?<!\\)\|', r'\\|', m.group(0)), ln)
            if new != ln:
                escaped += 1
                ln = new
        fixed.append(ln)
    return fixed, added, escaped


def main(repo, out):
    out.mkdir(parents=True, exist_ok=True)
    for i, rel in enumerate(SOURCES):
        _, lines = split_front((repo / rel).read_text(encoding='utf-8').split('\n'))
        lines, removed = drop_role_lines(lines)
        fixed, added, escaped = fix_tables(lines)
        text = '\n'.join(fixed).strip('\n') + '\n'
        (out / f'{i:02d}.md').write_text(text, encoding='utf-8')
        print(f'{Path(rel).name}: role lines removed={removed}, blank lines added={added}, '
              f'table rows with pipes escaped in code={escaped}')


if __name__ == '__main__':
    main(Path(sys.argv[1]), Path(sys.argv[2]))
