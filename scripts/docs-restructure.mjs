#!/usr/bin/env node
// docs-restructure.mjs (DOC-14): move the old docs layout (docs/work, docs/dev, docs/guide, spec/) into the numbered
// layout (docs/00-overview ... docs/09-user-guide) with `git mv`, then rewrite every link and path reference.
// Re-runnable: files already in the new layout map to themselves, so after `git merge main` on a branch that
// still adds files in the old layout, run it again and only those files move.
//
//   node scripts/docs-restructure.mjs --dry-run   # print the plan, change nothing
//   node scripts/docs-restructure.mjs             # git mv + rewrite links (moves are staged, rewrites are not)
//
// Also relocates a report that sits in the wrong role folder (front matter author-role, else Role: line, else name; no
// evidence means it stays): Git's rename detection puts new reports of a branch into the folder of their neighbours.
//
// Recipe for a branch that has files in the old layout (tested on UI-31 and UI-32 in scratch worktrees):
//   git merge main                      # NOT -X no-renames: that gives modify/delete conflicts on every edited moved file
//   (resolve content conflicts by hand; the old-layout and misplaced new reports show as "added in HEAD" conflicts: git add them as they are)
//   node scripts/docs-restructure.mjs   # moves and relocates them, rewrites links
//   node scripts/docs-linkcheck.mjs --before <merge-base of the branch and main before DOC-14>
//
// Then check: node scripts/docs-linkcheck.mjs [--before <rev>]. The mapping rules are in mapPath() below.
// No dependency: node and git only.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const posix = path.posix;
export const ROLES = ['ba', 'domain-expert', 'ta', 'designer', 'tester', 'pm', 'main', 'engineer'];
export const ROLE_HOME = {
  ba: 'docs/01-business-analysis/reports/ba', 'domain-expert': 'docs/01-business-analysis/reports/domain-expert',
  ta: 'docs/02-architecture/reports/ta', designer: 'docs/03-design/reports/designer',
  tester: 'docs/05-quality/reports/tester', pm: 'docs/06-governance/reports/pm', main: 'docs/06-governance/reports/main',
  engineer: 'docs/08-implementation/reports/engineer',
};
const ALIASES = { 'business-analyst': 'ba', 'business analyst': 'ba', 'technical-architect': 'ta', 'tech-architect': 'ta', 'domain expert': 'domain-expert', 'product-manager': 'pm', 'project-manager': 'pm', qa: 'tester' };
const TEMPLATE_HOME = {
  'change-request.md': 'docs/01-business-analysis/templates', 'screen-spec.md': 'docs/03-design/templates',
  'test-report.md': 'docs/05-quality/templates', 'defect-report.md': 'docs/05-quality/templates',
  'handoff-report.md': 'docs/08-implementation/templates', 'implementation-plan.md': 'docs/08-implementation/templates',
};
const FIXED_FILES = {
  'docs/context.md': 'docs/00-overview/context.md', 'docs/dev/PLAN.md': 'docs/00-overview/PLAN.md',
  'docs/dev/ARCHITECTURE.md': 'docs/02-architecture/ARCHITECTURE.md', 'docs/dev/UI.md': 'docs/03-design/UI.md',
  'docs/dev/DEVELOPMENT.md': 'docs/08-implementation/DEVELOPMENT.md', 'docs/work/backlog.md': 'docs/04-wbs/backlog.md',
  'docs/work/process.md': 'docs/06-governance/process.md', 'docs/work/risks.md': 'docs/06-governance/risks.md',
};
const PREFIXES = [
  ['docs/guide', 'docs/09-user-guide'], ['docs/work/adr', 'docs/02-architecture/adr'],
  ['docs/work/decisions', 'docs/06-governance/decisions'], ['docs/work/design', 'docs/03-design'],
  ['spec', 'docs/01-business-analysis/spec'],
];

// The role of a report: front matter `author-role`, else the first `Role:` line, else the file-name type.
export function roleOfReport(name, content = '') {
  const norm = (v) => { const x = v.trim().toLowerCase(); return ALIASES[x] ?? x; };
  const fm = /^---\n([\s\S]*?)\n---/.exec(content);
  const fmRole = fm && /^author-role:\s*([^\n#]+)/m.exec(fm[1]);
  const lineRole = /^Role:\s*([^\n(]+)/m.exec(content);
  const typeRole = /^\d{4}-\d{2}-\d{2}-(DEF|handoff|test)\b/.exec(name);
  const roleInName = /^\d{4}-\d{2}-\d{2}-(ba|designer|ta|pm|domain-expert)-/.exec(name); // a report named by its role, e.g. 2026-12-09-ba-UI-31-x.md
  const byType = typeRole ? { DEF: 'tester', handoff: 'engineer', test: 'tester' }[typeRole[1]] : roleInName ? roleInName[1] : null;
  const a = fmRole ? norm(fmRole[1]) : null;
  const b = lineRole ? norm(lineRole[1]) : null;
  let role, note = null;
  if (a && ROLES.includes(a)) { role = a; if (b && b !== a) note = `front matter ${a} vs Role line ${b}`; }
  else if (b && ROLES.includes(b)) role = b;
  else if (byType) { role = byType; note = 'by file-name type'; }
  else { role = 'main'; note = 'no role found, put in main'; }
  return { role, note };
}

// roles: Map file-name -> role (built before the move, see buildRoles). mapPath works on any path string,
// existing or not, a directory (with or without a trailing slash) or a file; unknown paths map to themselves.
export function mapPath(p, roles = new Map()) {
  if (!p) return p;
  if (roles.extra?.has(p)) return roles.extra.get(p);
  const slash = p.endsWith('/') ? '/' : '';
  const q = slash ? p.slice(0, -1) : p;
  if (FIXED_FILES[q]) return FIXED_FILES[q] + slash;
  let m = /^docs\/work\/templates\/([^/]+)$/.exec(q);
  if (m) return `${TEMPLATE_HOME[m[1]] ?? 'docs/06-governance/templates'}/${m[1]}${slash}`;
  m = /^docs\/work\/reports\/([^/]+)$/.exec(q);
  if (m) {
    const name = m[1];
    const role = name === '.gitkeep' ? 'main' : roles.get(name) ?? roleOfReport(name).role;
    return `${ROLE_HOME[role]}/${name}${slash}`;
  }
  for (const [from, to] of PREFIXES) {
    if (q === from) return to + slash;
    if (q.startsWith(from + '/')) return to + q.slice(from.length) + slash;
  }
  return p;
}

export function buildRoles(files, read) {
  const roles = new Map(); const notes = [];
  for (const f of files) {
    const m = /^docs\/work\/reports\/([^/]+)$/.exec(f);
    if (!m || m[1] === '.gitkeep') continue;
    const { role, note } = roleOfReport(m[1], read(f));
    roles.set(m[1], role);
    if (note) notes.push({ file: f, role, note });
  }
  return { roles, notes };
}

const PLACED = /^docs\/\d\d-[^/]+\/reports\/[^/]+\/([^/]+)$/;
// Reports already under docs/<NN>/reports/<role>/ whose folder is not the home of their role (front matter, Role line,
// name). A merge can leave them there: Git's directory-rename detection moves a new report into the folder of its
// neighbours. With no evidence of a role the report stays where it is. Returns Map old -> new.
export function misplacedReports(files, read) {
  const out = new Map();
  for (const f of files) {
    const m = PLACED.exec(f);
    if (!m || m[1] === '.gitkeep') continue;
    const { role, note } = roleOfReport(m[1], read(f));
    if (note === 'no role found, put in main') continue;
    const target = `${ROLE_HOME[role]}/${m[1]}`;
    if (target !== f) out.set(f, target);
  }
  return out;
}

// All moves: the old layout by the mapping rules, then misplaced reports. Returns { plan: [[old, new]], roles, notes, extra }.
export function planMoves(files, read) {
  const { roles, notes } = buildRoles(files, read);
  const extra = misplacedReports(files, read);
  roles.extra = extra;
  const plan = files.map((f) => [f, mapPath(f, roles)]).filter(([a, b]) => a !== b);
  return { plan, roles, notes, extra };
}

const BIN = /\.(png|jpe?g|gif|webp|ico|icns|woff2?|ttf|7z|zip|pdf)$/i;
export const isBinaryName = (f) => BIN.test(f);
// Records of the old layout (the plan and this item's handoff) are kept verbatim and not link-checked.
export const isExempt = (f) => /(^|\/)(scripts\/docs-(restructure|linkcheck)(\.test)?\.mjs|[^/]*docs-restructure[^/]*\.md|[^/]*handoff-DOC-14[^/]*\.md)$/.test(f);

const mapDirOrFile = (p, roles) => mapPath(p, roles);

// Rewrite the links and path references of one file. oldFile = where the file was, so relative links resolve as
// the author meant; they are re-expressed from the file's new place. exists(oldPath) tells whether a path existed.
export function rewriteText(text, oldFile, roles, exists = () => false) {
  const newFile = mapPath(oldFile, roles);
  const oldDir = posix.dirname(oldFile); const newDir = posix.dirname(newFile);
  const moved = oldFile !== newFile;
  const relocate = (target) => {
    const slash = target.endsWith('/') ? '/' : '';
    const resolved = posix.normalize(posix.join(oldDir, target));
    if (resolved.startsWith('..')) return null;
    const mapped = mapDirOrFile(resolved, roles);
    if (mapped === resolved && !moved) return null;
    const rel = posix.relative(newDir, mapped.replace(/\/$/, '')) || '.';
    return rel + (slash && rel !== '.' ? slash : '');
  };
  // 1. Markdown links and reference definitions
  const link = (target) => {
    if (/^([a-z][a-z0-9+.-]*:|#|\/)/i.test(target)) return target;
    const m = /^([^#?]*)([#?].*)?$/.exec(target);
    if (!m[1]) return target;
    const r = relocate(m[1]);
    return r === null ? target : r + (m[2] ?? '');
  };
  text = text.replace(/(\]\()([^)\s]+)((?:\s+"[^"]*")?\))/g, (_, a, t, c) => a + link(t) + c);
  text = text.replace(/^(\[[^\]\n]+\]:\s*)(\S+)/gm, (_, a, t) => a + link(t));
  // 2. backtick paths relative to the file, when they named an existing path
  text = text.replace(/`([^`\n\s]+\/[^`\n\s]*)`/g, (all, c) => {
    if (/^(docs|spec)\//.test(c) || /^[a-z][a-z0-9+.-]*:/i.test(c) || c.startsWith('/')) return all;
    const cand = posix.normalize(posix.join(oldDir, c.replace(/\/$/, '')));
    if (cand.startsWith('..') || !exists(cand)) return all;
    const r = relocate(c);
    return r === null ? all : '`' + r + '`';
  });
  // 3. repo-root paths in prose, front matter and backticks
  text = text.replace(/(?<![\w.\-/])((?:docs|spec)\/[^\s`'"()[\]<>,;|*{}$]*)/g, (all, tok) => {
    // keep a trailing "." or "," and a ":line" or "#anchor" suffix out of the path
    const trail = /(?:[#:]\d*[\w-]*|[.:!?])*$/.exec(tok)?.[0] ?? '';
    const core = trail ? tok.slice(0, -trail.length) : tok;
    return mapDirOrFile(core, roles) + trail;
  });
  return text;
}

function git(args, opts = {}) { return execFileSync('git', args, { encoding: 'utf8', maxBuffer: 1 << 28, ...opts }); }

function main(argv) {
  const dry = argv.includes('--dry-run');
  const root = git(['rev-parse', '--show-toplevel']).trim();
  process.chdir(root);
  const files = git(['ls-files']).split('\n').filter(Boolean);
  const { plan, roles, notes, extra } = planMoves(files, (f) => { try { return fs.readFileSync(f, 'utf8'); } catch { return ''; } });
  for (const [a, b] of extra) console.log(`misplaced report: ${a} -> ${b}`);
  const targets = new Map();
  for (const [a, b] of plan) { if (targets.has(b) || files.includes(b)) throw new Error(`collision: ${a} -> ${b}`); targets.set(b, a); }
  const perFolder = {};
  for (const [, b] of plan) { const k = b.split('/').slice(0, 2).join('/'); perFolder[k] = (perFolder[k] ?? 0) + 1; }
  console.log(`moves: ${plan.length}`); console.log(JSON.stringify(perFolder, null, 1));
  console.log('ambiguous report roles:'); for (const n of notes) console.log(`  ${n.file} -> ${n.role} (${n.note})`);
  if (dry) return;
  for (const [a, b] of plan) { fs.mkdirSync(path.dirname(b), { recursive: true }); git(['mv', '--', a, b]); }
  // links: every text file, at its new place; the old place is known from the plan
  const oldOf = new Map(plan.map(([a, b]) => [b, a]));
  const oldSet = new Set(files); const oldDirs = new Set();
  for (const f of files) for (let d = posix.dirname(f); d !== '.' && !oldDirs.has(d); d = posix.dirname(d)) oldDirs.add(d);
  const exists = (p) => oldSet.has(p) || oldDirs.has(p);
  const changed = [];
  for (const cur of git(['ls-files']).split('\n').filter(Boolean)) {
    if (isBinaryName(cur) || isExempt(cur)) continue;
    const buf = fs.readFileSync(cur); if (buf.includes(0)) continue;
    const before = buf.toString('utf8');
    const after = rewriteText(before, oldOf.get(cur) ?? cur, roles, exists);
    if (after !== before) { fs.writeFileSync(cur, after); changed.push(cur); }
  }
  console.log(`rewrote links in ${changed.length} files`); for (const c of changed) console.log('  ' + c);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
