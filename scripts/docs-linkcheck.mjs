#!/usr/bin/env node
// docs-linkcheck.mjs (DOC-14): checks the documentation tree. Exit code 1 when something is wrong.
//   1. every Markdown link and every `docs/...`, `spec/...`, `scripts/...`, `.claude/...` path reference resolves
//      (a placeholder such as <ITEM>, YYYY or * cuts the path: the part before it must exist);
//   2. every file under a reports/ folder sits in the role folder of its numbered home (checkReportPlacement);
//   3. with --before <rev>: no file lost, every path of <rev> still exists or moved to exactly one new path.
//   node scripts/docs-linkcheck.mjs [--before main]
// No dependency: node and git only.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { mapPath, buildRoles, ROLE_HOME, isBinaryName, isExempt } from './docs-restructure.mjs';

const posix = path.posix;
const LOCAL_IGNORED = /^docs\/(bios|rooms)(\/|$)/;

function treeOf(files) {
  const dirs = new Set(); for (const f of files) for (let d = posix.dirname(f); d !== '.' && !dirs.has(d); d = posix.dirname(d)) dirs.add(d);
  return { files: new Set(files), dirs };
}
const cutAtPlaceholder = (p) => {
  const segs = p.split('/'); const keep = [];
  for (const s of segs) { if (/[<*{]|YYYY|^NN$/.test(s)) return { path: keep.join('/'), cut: true }; keep.push(s); }
  return { path: keep.join('/'), cut: false };
};

// Returns a list of { file, ref, problem } for one file.
export function checkText(text, file, tree) {
  const out = []; const dir = posix.dirname(file);
  const ok = (p) => { const q = p.replace(/\/$/, ''); return !q || tree.files.has(q) || tree.dirs.has(q) || LOCAL_IGNORED.test(q); };
  for (const m of text.matchAll(/\]\(([^)\s]+)(?:\s+"[^"]*")?\)|^\[[^\]\n]+\]:\s*(\S+)/gm)) {
    const t = m[1] ?? m[2];
    if (/^([a-z][a-z0-9+.-]*:|#|\/)/i.test(t)) continue;
    const p = t.split(/[#?]/)[0]; if (!p) continue;
    const { path: cut } = cutAtPlaceholder(posix.normalize(posix.join(dir, p)));
    if (cut.startsWith('..') || !ok(cut)) out.push({ file, ref: t, problem: 'link does not resolve' });
  }
  for (const m of text.matchAll(/(?<![\w.\-/])((?:docs|spec|scripts|\.claude)\/[^\s`'"()[\]>,;|}$]*)/g)) {
    let tok = m[1].replace(/[.:!?]+$/, ''); if (/^\.claude\/worktrees/.test(tok)) continue;
    const { path: cut } = cutAtPlaceholder(tok);
    if (/^(docs|spec|scripts|\.claude)$/.test(cut) || !ok(cut)) { if (/^(docs|spec|scripts|\.claude)$/.test(cut)) continue; out.push({ file, ref: tok, problem: 'path does not exist' }); }
  }
  return out;
}

// Files under any reports/ folder must be docs/<NN>/reports/<role>/<file> with the role of that numbered home.
export function checkReportPlacement(files) {
  const homes = new Set(Object.values(ROLE_HOME));
  const out = [];
  for (const f of files) {
    if (!/(^|\/)reports\//.test(f)) continue;
    const dir = posix.dirname(f);
    if (!homes.has(dir)) out.push({ file: f, ref: f, problem: 'report outside a role folder' });
  }
  return out;
}

// before/after: lists of tracked paths. Each old path must exist in `after` (unchanged or mapped), mapped once.
export function checkNoLoss(before, after, roles) {
  const out = []; const seen = new Map(); const A = new Set(after);
  for (const f of before) {
    const n = A.has(f) ? f : mapPath(f, roles);
    if (!A.has(n)) out.push({ file: f, ref: n, problem: 'file lost (no such path after)' });
    if (seen.has(n)) out.push({ file: f, ref: n, problem: `two old paths map to one new path (also ${seen.get(n)})` });
    seen.set(n, f);
  }
  return out;
}

const git = (args) => execFileSync('git', args, { encoding: 'utf8', maxBuffer: 1 << 28 });

function main(argv) {
  process.chdir(git(['rev-parse', '--show-toplevel']).trim());
  const files = git(['ls-files']).split('\n').filter(Boolean).filter((f) => fs.existsSync(f));
  const tree = treeOf(files); const problems = [];
  for (const f of files) {
    if (isBinaryName(f) || isExempt(f) || !/\.(md|mjs|js|svelte|rs|toml|json|yml|yaml|sh)$|(^|\/)(Makefile|\.gitignore)$/.test(f)) continue;
    problems.push(...checkText(fs.readFileSync(f, 'utf8'), f, tree));
  }
  problems.push(...checkReportPlacement(files));
  const bi = argv.indexOf('--before');
  if (bi >= 0) {
    const rev = argv[bi + 1]; const before = git(['ls-tree', '-r', '--name-only', rev]).split('\n').filter(Boolean);
    const { roles } = buildRoles(before, (f) => git(['show', `${rev}:${f}`]));
    problems.push(...checkNoLoss(before, files, roles));
  }
  for (const p of problems) console.log(`${p.file}: ${p.problem}: ${p.ref}`);
  console.log(problems.length ? `${problems.length} problem(s)` : 'docs link check: OK');
  process.exitCode = problems.length ? 1 : 0;
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
