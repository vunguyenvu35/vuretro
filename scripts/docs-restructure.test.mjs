// Tests of scripts/docs-restructure.mjs (mapping, link rewriting) and scripts/docs-linkcheck.mjs (DOC-14).
import test from 'node:test';
import assert from 'node:assert/strict';
import { mapPath, roleOfReport, rewriteText } from './docs-restructure.mjs';
import { checkText, checkReportPlacement, checkNoLoss } from './docs-linkcheck.mjs';

test('mapPath: single files and folders', () => {
  const cases = {
    'docs/context.md': 'docs/00-overview/context.md',
    'docs/dev/PLAN.md': 'docs/00-overview/PLAN.md',
    'docs/dev/ARCHITECTURE.md': 'docs/02-architecture/ARCHITECTURE.md',
    'docs/dev/UI.md': 'docs/03-design/UI.md',
    'docs/dev/DEVELOPMENT.md': 'docs/08-implementation/DEVELOPMENT.md',
    'docs/guide/USAGE.md': 'docs/09-user-guide/USAGE.md',
    'docs/work/adr/ADR-001-date-added-field.md': 'docs/02-architecture/adr/ADR-001-date-added-field.md',
    'docs/work/backlog.md': 'docs/04-wbs/backlog.md',
    'docs/work/process.md': 'docs/06-governance/process.md',
    'docs/work/risks.md': 'docs/06-governance/risks.md',
    'docs/work/decisions/CD-001.md': 'docs/06-governance/decisions/CD-001.md',
    'docs/work/design/UI-09/real/a.png': 'docs/03-design/UI-09/real/a.png',
    'docs/work/design/': 'docs/03-design/',
    'spec/ui-09-home.md': 'docs/01-business-analysis/spec/ui-09-home.md',
    'docs/README.md': 'docs/README.md',
    'docs/bios/README.md': 'docs/bios/README.md',
    'docs/assets/brand/logo.png': 'docs/assets/brand/logo.png',
    'docs/03-design/UI.md': 'docs/03-design/UI.md', // idempotent
  };
  for (const [a, b] of Object.entries(cases)) assert.equal(mapPath(a), b, a);
});

test('mapPath: templates go to the home of the role that uses them', () => {
  assert.equal(mapPath('docs/work/templates/screen-spec.md'), 'docs/03-design/templates/screen-spec.md');
  assert.equal(mapPath('docs/work/templates/test-report.md'), 'docs/05-quality/templates/test-report.md');
  assert.equal(mapPath('docs/work/templates/handoff-report.md'), 'docs/08-implementation/templates/handoff-report.md');
  assert.equal(mapPath('docs/work/templates/change-request.md'), 'docs/01-business-analysis/templates/change-request.md');
  assert.equal(mapPath('docs/work/templates/adr.md'), 'docs/06-governance/templates/adr.md');
});

test('roleOfReport: front matter, then Role line, then file-name type', () => {
  assert.deepEqual(roleOfReport('2026-12-07-test-x.md', '---\nid: x\nauthor-role: tester\n---\nRole: tester\n'), { role: 'tester', note: null });
  assert.equal(roleOfReport('2026-12-07-x.md', 'Role: Domain Expert\n').role, 'domain-expert');
  const d = roleOfReport('2026-12-07-DEF-009-set-13.md', 'Owner: Engineer\n');
  assert.equal(d.role, 'tester'); assert.match(d.note, /file-name/);
  assert.equal(roleOfReport('2026-12-07-handoff-a.md', '').role, 'engineer');
  assert.match(roleOfReport('2026-12-07-note.md', '').note, /no role/);
  assert.match(roleOfReport('a.md', '---\nauthor-role: pm\n---\nRole: ba\n').note, /vs/);
});

test('mapPath: reports go to the role folder, by name', () => {
  const roles = new Map([['2026-12-09-plan-x.md', 'pm'], ['2026-12-08-handoff-y-r1.md', 'engineer'], ['2026-12-08-design-z.md', 'designer'], ['2026-12-08-spec-q.md', 'ba'], ['2026-12-08-tech-r.md', 'ta'], ['2026-12-08-dom.md', 'domain-expert']]);
  assert.equal(mapPath('docs/work/reports/2026-12-09-plan-x.md', roles), 'docs/06-governance/reports/pm/2026-12-09-plan-x.md');
  assert.equal(mapPath('docs/work/reports/2026-12-08-handoff-y-r1.md', roles), 'docs/08-implementation/reports/engineer/2026-12-08-handoff-y-r1.md');
  assert.equal(mapPath('docs/work/reports/2026-12-08-design-z.md', roles), 'docs/03-design/reports/designer/2026-12-08-design-z.md');
  assert.equal(mapPath('docs/work/reports/2026-12-08-spec-q.md', roles), 'docs/01-business-analysis/reports/ba/2026-12-08-spec-q.md');
  assert.equal(mapPath('docs/work/reports/2026-12-08-tech-r.md', roles), 'docs/02-architecture/reports/ta/2026-12-08-tech-r.md');
  assert.equal(mapPath('docs/work/reports/2026-12-08-dom.md', roles), 'docs/01-business-analysis/reports/domain-expert/2026-12-08-dom.md');
  assert.equal(mapPath('docs/work/reports/2026-12-07-DEF-001-a.md'), 'docs/05-quality/reports/tester/2026-12-07-DEF-001-a.md');
  assert.equal(mapPath('docs/work/reports/.gitkeep'), 'docs/06-governance/reports/main/.gitkeep');
});

const roles = new Map([['2026-12-07-test-a.md', 'tester']]);
const exists = (p) => ['docs/work/templates/adr.md', 'docs/work/design/UI-09'].includes(p);

test('rewriteText: relative links, anchors, directory links, from a file that moves', () => {
  const src = 'See [process](process.md#gates), [adr](adr/README.md), [guide](../guide/USAGE.md), [rep](reports/2026-12-07-test-a.md), [d](design/UI-09/) and [web](https://x.y/docs/work/a.md).\n';
  const out = rewriteText(src, 'docs/work/backlog.md', roles, exists);
  assert.equal(out, 'See [process](../06-governance/process.md#gates), [adr](../02-architecture/adr/README.md), [guide](../09-user-guide/USAGE.md), [rep](../05-quality/reports/tester/2026-12-07-test-a.md), [d](../03-design/UI-09/) and [web](https://x.y/docs/work/a.md).\n');
});

test('rewriteText: a link from a file that does not move but whose target does', () => {
  assert.equal(rewriteText('[u](docs/guide/USAGE.md) [t](docs/dev/UI.md#x)', 'README.md', roles), '[u](docs/09-user-guide/USAGE.md) [t](docs/03-design/UI.md#x)');
  assert.equal(rewriteText('[c](../docs/context.md)', 'spec/a.md', roles), '[c](../../00-overview/context.md)');
});

test('rewriteText: backtick and plain paths, front matter, placeholders, agents', () => {
  const src = '---\nlinks: docs/work/backlog.md, spec/ui-09-home.md\n---\nRead `docs/dev/ARCHITECTURE.md`, `docs/work/design/<ITEM>/tech-design.md`, docs/work/process.md. The `spec/` folder.\n';
  const out = rewriteText(src, '.claude/agents/ta.md', roles);
  assert.equal(out, '---\nlinks: docs/04-wbs/backlog.md, docs/01-business-analysis/spec/ui-09-home.md\n---\nRead `docs/02-architecture/ARCHITECTURE.md`, `docs/03-design/<ITEM>/tech-design.md`, docs/06-governance/process.md. The `docs/01-business-analysis/spec/` folder.\n');
  assert.equal(rewriteText('`docs/work/reports/2026-12-07-test-a.md`', 'AGENT.md', roles), '`docs/05-quality/reports/tester/2026-12-07-test-a.md`');
});

test('rewriteText: a backtick path relative to the file is re-expressed; an unknown one is left', () => {
  const out = rewriteText('Use `templates/adr.md` and `nothing/here.md`.', 'docs/work/process.md', roles, exists);
  assert.equal(out, 'Use `templates/adr.md` and `nothing/here.md`.');
});

test('rewriteText is idempotent', () => {
  const src = '[a](../dev/UI.md) `docs/work/backlog.md` docs/guide/USAGE.md';
  const once = rewriteText(src, 'docs/work/process.md', roles, () => true);
  assert.equal(rewriteText(once, 'docs/06-governance/process.md', roles, () => false), once);
});

const files = ['docs/README.md', 'docs/03-design/UI.md', 'docs/09-user-guide/USAGE.md', 'AGENT.md', 'docs/06-governance/reports/pm/a.md'];
const tree = { files: new Set(files), dirs: new Set(['docs', 'docs/03-design', 'docs/09-user-guide', 'docs/06-governance', 'docs/06-governance/reports', 'docs/06-governance/reports/pm']) };

test('checkText: good links and paths pass, broken ones are listed', () => {
  assert.deepEqual(checkText('[a](03-design/UI.md#x) [b](../AGENT.md) `docs/09-user-guide/` docs/03-design/<ITEM>/x.md docs/06-governance/reports/<role>/YYYY-MM-DD-x.md [w](https://a.b/c)', 'docs/README.md', tree), []);
  const bad = checkText('[a](dev/UI.md) `docs/work/process.md` [ok](#top)', 'docs/README.md', tree);
  assert.deepEqual(bad.map((p) => p.ref), ['dev/UI.md', 'docs/work/process.md']);
});

test('checkText: ignored local folders docs/bios and docs/rooms are accepted', () => {
  assert.deepEqual(checkText('`docs/bios/x.bin` docs/rooms/', 'AGENT.md', tree), []);
});

test('checkReportPlacement: only role folders of the right home', () => {
  assert.deepEqual(checkReportPlacement(['docs/05-quality/reports/tester/x.md', 'docs/08-implementation/reports/engineer/y.md', 'docs/06-governance/reports/main/.gitkeep', 'docs/a.md']), []);
  const p = checkReportPlacement(['docs/work/reports/x.md', 'docs/05-quality/reports/x.md', 'docs/05-quality/reports/pm/x.md']);
  assert.equal(p.length, 3);
});

test('checkNoLoss: every old path stays or maps to one new path', () => {
  const before = ['docs/context.md', 'docs/dev/UI.md', 'docs/README.md'];
  assert.deepEqual(checkNoLoss(before, ['docs/00-overview/context.md', 'docs/03-design/UI.md', 'docs/README.md'], new Map()), []);
  assert.equal(checkNoLoss(before, ['docs/00-overview/context.md', 'docs/README.md'], new Map()).length, 1);
  assert.equal(checkNoLoss(['docs/a.md', 'docs/context.md', 'docs/00-overview/context.md'], ['docs/a.md', 'docs/00-overview/context.md'], new Map()).length, 1);
});

test('a report not on disk is placed by the role in its name; ":line" and "#anchor" suffixes stay', () => {
  assert.equal(roleOfReport('2026-12-09-ba-UI-31-update-toast.md', '').role, 'ba');
  assert.equal(mapPath('docs/work/reports/2026-12-09-designer-UI-31-x.md'), 'docs/03-design/reports/designer/2026-12-09-designer-UI-31-x.md');
  const out = rewriteText('see docs/work/process.md:77, docs/dev/UI.md#a and docs/work/backlog.md.', 'AGENT.md', roles);
  assert.equal(out, 'see docs/06-governance/process.md:77, docs/03-design/UI.md#a and docs/04-wbs/backlog.md.');
});

test('checkText: line suffixes, anchors, planned names and CD-NNN placeholders are not errors', () => {
  assert.deepEqual(checkText('docs/03-design/UI.md:14 docs/03-design/UI.md#x docs/06-governance/CD-NNN.md', 'AGENT.md', tree), []);
});

// DEF-001 (DOC-14): a merge can leave a report in the wrong role folder (Git's directory-rename detection)
import { misplacedReports, planMoves } from './docs-restructure.mjs';
import { checkReportRoles } from './docs-linkcheck.mjs';

const content = {
  'docs/05-quality/reports/tester/2026-12-09-ba-UI-31.md': '---\nauthor-role: ba\n---\nRole: ba\n',
  'docs/05-quality/reports/tester/2026-12-09-test-x.md': '---\nauthor-role: tester\n---\nRole: tester\n',
  'docs/05-quality/reports/tester/2026-12-09-DEF-001-y.md': 'no role line\n',
  'docs/06-governance/reports/pm/2026-12-09-note.md': 'nothing about a role\n',
  'docs/06-governance/reports/main/.gitkeep': '',
  'docs/work/reports/2026-12-09-designer-UI-31.md': '---\nauthor-role: designer\n---\n',
  'docs/context.md': 'x',
};
const read = (f) => content[f] ?? '';

test('misplacedReports: a report whose folder is not the home of its role; no evidence means keep', () => {
  const m = misplacedReports(Object.keys(content), read);
  assert.deepEqual([...m], [['docs/05-quality/reports/tester/2026-12-09-ba-UI-31.md', 'docs/01-business-analysis/reports/ba/2026-12-09-ba-UI-31.md']]);
});

test('planMoves: old-layout files and misplaced reports both move; a second run moves nothing', () => {
  const files = Object.keys(content);
  const { plan, extra } = planMoves(files, read);
  const asObj = Object.fromEntries(plan);
  assert.equal(asObj['docs/05-quality/reports/tester/2026-12-09-ba-UI-31.md'], 'docs/01-business-analysis/reports/ba/2026-12-09-ba-UI-31.md');
  assert.equal(asObj['docs/work/reports/2026-12-09-designer-UI-31.md'], 'docs/03-design/reports/designer/2026-12-09-designer-UI-31.md');
  assert.equal(asObj['docs/context.md'], 'docs/00-overview/context.md');
  assert.equal(plan.length, 3); assert.equal(extra.size, 1);
  const after = files.map((f) => asObj[f] ?? f);
  const content2 = Object.fromEntries(files.map((f) => [asObj[f] ?? f, content[f]]));
  assert.deepEqual(planMoves(after, (f) => content2[f] ?? '').plan, []);
});

test('rewriteText follows a relocated report', () => {
  const roles = new Map(); roles.extra = new Map([['docs/05-quality/reports/tester/a-ba.md', 'docs/01-business-analysis/reports/ba/a-ba.md']]);
  assert.equal(rewriteText('see `docs/05-quality/reports/tester/a-ba.md`', 'AGENT.md', roles), 'see `docs/01-business-analysis/reports/ba/a-ba.md`');
});

test('checkReportRoles: the link check fails on a misplaced report', () => {
  const p = checkReportRoles(Object.keys(content).filter((f) => !f.startsWith('docs/work') && f !== 'docs/context.md'), read);
  assert.equal(p.length, 1); assert.match(p[0].problem, /01-business-analysis\/reports\/ba/);
});

test('checkText: a missing report inside an existing role folder is not allowed by the placeholder rule', () => {
  const t = { files: new Set(['docs/README.md']), dirs: new Set(['docs']) };
  assert.equal(checkText('`docs/01-business-analysis/reports/ba/2026-12-09-nope.md`', 'AGENT.md', t).length, 1);
  assert.deepEqual(checkText('`docs/01-business-analysis/reports/ba/<date>-x.md`', 'AGENT.md', t), []);
});
