// WIZ-ARCHIVE S8: what `library:archive-ask` says about a measured list (scripts/ui-shots.archive.mjs).
import test from 'node:test';
import assert from 'node:assert/strict';
import { askProblems, isArchiveScenario } from './ui-shots.archive.mjs';
import { bootUrl, expandScenarios } from './ui-shots.lib.mjs';

const ACCENT = 'rgb(255, 179, 71)';
const row = (i, text) => ({ text, top: 100 + 50 * i, bottom: 144 + 50 * i, height: 44 });
/** A list as the screen spec has it, with one thing changed. */
const list = (change = () => {}) => {
  const m = {
    rows: [...['a', 'b', 'c', 'd', 'e'].map((t, i) => row(i, t)), row(5, 'None of these')],
    checked: [0], focus: 0, nextOn: true, border: ACCENT, accent: ACCENT, outline: `2px ${ACCENT} 2px`,
    list: { left: 305, right: 901 }, column: { left: 305, right: 901 }, over: { x: 0, y: 0 },
    under: 12, explained: false,
    paths: ['x64', 'x86'].map((last) => ({ last, inView: true, start: true, lines: 1 })),
  };
  change(m);
  return m;
};

test('a list as the screen spec has it is fine', () => assert.deepEqual(askProblems(list()), []));

test('each criterion is seen on its own', () => {
  for (const [change, says] of [
    [(m) => m.rows.splice(1, 0, { ...m.rows[1] }), /7 rows.*VW20/],
    [(m) => (m.rows.at(-1).text = 'Other'), /last row is "Other".*VW20/],
    [(m) => (m.rows[2].height = 40), /"c" is 40 px high.*VW21/],
    [(m) => m.rows.slice(3).forEach((r) => ((r.top += 4), (r.bottom += 4))), /gap over "d" is 10 px.*VW22/],
    [(m) => (m.checked = [1]), /VW23/],
    [(m) => (m.checked = []), /VW23/],
    [(m) => (m.nextOn = false), /Next is off.*VW23/],
    [(m) => (m.focus = -1), /focus is on row -1/],
    [(m) => (m.border = 'rgba(0, 0, 0, 0)'), /VW24/],
    [(m) => (m.outline = `3px ${ACCENT} 0px`), /VW25/],
    [(m) => (m.list.right = 880), /VW26/],
    [(m) => (m.over.y = 12), /12 px down/],
    [(m) => (m.under = -40), /VW28b/],
    [(m) => (m.explained = true), /VW28b/],
    [(m) => (m.paths[1].inView = false), /"x86".*VW28c/],
    [(m) => (m.paths[0].start = false), /"x64".*VW28c/],
    [(m) => (m.paths[0].lines = 2), /"x64".*VW28c/],
    [(m) => (m.paths = []), /VW28c/],
  ]) {
    const got = askProblems(list(change));
    assert.ok(got.some((p) => says.test(p)), `${says}: ${got}`);
  }
});

test('the scenario is known and starts the page on the question, with one busy answer', () => {
  const [sc] = expandScenarios(['library:archive-ask']).list;
  assert.ok(isArchiveScenario(sc));
  assert.equal(bootUrl('http://x', sc), 'http://x/#library,archive=ask,busy');
});
