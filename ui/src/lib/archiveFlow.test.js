// WIZ-ARCHIVE 5b-1b (tech-design 11g and 11h): the calls behind the archive path of the wizard: C2, C3, C7, C8.
import test from 'node:test';
import assert from 'node:assert/strict';
import { archiveFlow } from './archiveFlow.js';
import { newArchive, archiveReducer, NONE_OF_THESE } from './pcarchive.js';
import { PLAN_BIG, PLAN_SMALL, OUT_GAME, OUT_INSTALLER, OUT_ASK } from './pcarchive.fixtures.js';

const EDITOR = 'Game/Editor.exe';
const later = () => {
  const d = {};
  d.promise = new Promise((ok, no) => Object.assign(d, { ok, no }));
  return d;
};
const settle = () => new Promise((r) => setTimeout(r, 0));

/** A wizard without its page: the real reducer and flow, and a backend that answers what the test says. */
function wizard(answers = {}) {
  const calls = [];
  const call = (name, dflt) => (...args) => {
    calls.push([name, ...args]);
    const a = answers[name];
    return Promise.resolve(typeof a === 'function' ? a(...args) : a ?? dflt);
  };
  const w = { arc: newArchive(), placed: [], calls, boxes: [] };
  w.dispatch = (ev) => (w.arc = archiveReducer(w.arc, ev));
  w.flow = archiveFlow({
    api: {
      inspectPcArchive: call('inspect', PLAN_BIG), unpackPcArchive: call('unpack', OUT_ASK),
      resolvePcArchive: call('resolve', { ...OUT_GAME, program_rel: EDITOR }), discardPcArchive: call('discard'),
      cancelPcArchive: call('cancel'),
    },
    state: () => w.arc, dispatch: w.dispatch, placed: (a, plan) => w.placed.push({ ...a, plan }),
    confirmStop: () => { const box = later(); w.boxes.push(box); return box.promise; },
  });
  w.named = (name) => calls.filter(([n]) => n === name);
  return w;
}
const asked = async (answers) => {
  const w = wizard(answers);
  await w.flow.take('/a/one.zip');
  assert.equal(w.arc.phase, 'asking');
  return w;
};

test('a file is looked into, unpacked and handed over once', async () => {
  const w = wizard({ unpack: OUT_INSTALLER });
  await w.flow.take('/a/one.zip');
  assert.deepEqual(w.calls, [['inspect', '/a/one.zip'], ['unpack', '/a/one.zip', PLAN_BIG.name]]);
  assert.equal(w.placed.length, 1);
  assert.equal(w.placed[0].pick, OUT_INSTALLER.rel);
  assert.equal(w.placed[0].plan, PLAN_BIG);
});

test('the answer sends the job and the chosen row, and its result is handed over like any other', async () => {
  const w = await asked();
  assert.equal(w.placed.length, 0, 'nothing is handed over while the question is open');
  w.dispatch({ type: 'choose', choice: EDITOR });
  await w.flow.answer();
  assert.deepEqual(w.named('resolve'), [['resolve', OUT_ASK.job, EDITOR]]);
  assert.equal(w.arc.phase, 'placed');
  assert.deepEqual(w.placed.map((p) => p.pick), [EDITOR]);
  assert.equal(w.named('discard').length, 0);
});

test('C7: a second Next while the answer is on its way sends nothing', async () => {
  const reply = later();
  const w = await asked({ resolve: () => reply.promise });
  const first = w.flow.answer();
  await w.flow.answer();
  assert.equal(w.named('resolve').length, 1);
  reply.ok(OUT_GAME);
  await first;
  assert.equal(w.placed.length, 1);
});

test('C7: after busy the same answer can be sent again; another failure ends the question', async () => {
  let n = 0;
  const w = await asked({ resolve: () => (++n === 1 ? Promise.reject({ kind: 'busy' }) : OUT_GAME) });
  await w.flow.answer();
  assert.equal(w.arc.phase, 'asking');
  assert.equal(w.named('discard').length, 0);
  await w.flow.answer();
  assert.equal(w.arc.phase, 'placed');
  assert.equal(w.placed.length, 1);

  const f = await asked({ resolve: () => Promise.reject({ kind: 'disk_full' }) });
  await f.flow.answer();
  assert.equal(f.arc.phase, 'failed');
  assert.equal(f.placed.length, 0);
  f.flow.release();
  assert.equal(f.named('discard').length, 0, 'the job has ended with the failure');
});

test('C3: "None of these" discards the job once and answers nothing', async () => {
  const w = await asked();
  w.dispatch({ type: 'choose', choice: NONE_OF_THESE });
  await w.flow.answer();
  w.flow.release(); // and then the wizard is closed
  assert.deepEqual(w.named('discard'), [['discard', OUT_ASK.job]]);
  assert.equal(w.named('resolve').length, 0);
});

test('C2: leaving discards the job once, from the question, during the answer and from a result; never twice', async () => {
  const open = await asked();
  open.flow.release();
  open.flow.release();
  assert.deepEqual(open.named('discard'), [['discard', OUT_ASK.job]]);
  assert.equal(open.arc.phase, 'idle');

  const reply = later();
  const during = await asked({ resolve: () => reply.promise });
  const answer = during.flow.answer();
  during.flow.release();
  reply.ok(OUT_GAME);
  await answer;
  assert.equal(during.named('discard').length, 1);
  assert.equal(during.arc.phase, 'idle');
  assert.equal(during.placed.length, 0, 'the late answer is dropped');

  const found = wizard({ unpack: OUT_GAME });
  await found.flow.take('/a/one.zip');
  found.flow.release();
  assert.deepEqual(found.named('discard'), [['discard', OUT_GAME.job]]);
});

test('C2: a new file while an answer is on its way: the late answer does not touch the new file', async () => {
  const reply = later();
  let unpacks = 0;
  const w = await asked({ resolve: () => reply.promise, unpack: () => (unpacks++ ? OUT_INSTALLER : OUT_ASK) });
  const answer = w.flow.answer();
  w.flow.release();
  await w.flow.take('/a/two.zip');
  reply.ok(OUT_GAME);
  await answer;
  assert.equal(w.arc.outcome.kind, 'installer');
  assert.equal(w.placed.length, 1);
});

test('files that arrive after the person has left are discarded, once', async () => {
  const unpacked = later();
  const w = wizard({ unpack: () => unpacked.promise });
  const taking = w.flow.take('/a/one.zip');
  await settle();
  w.dispatch({ type: 'cancel' });
  unpacked.ok(OUT_ASK);
  await taking;
  w.flow.release();
  assert.equal(w.named('discard').length, 1);
  assert.equal(w.placed.length, 0);
});

test('C8: a new file waits for the last discard, also in a new wizard; the card shows already; leaving does not wait', async () => {
  const gone = later();
  const w = await asked({ discard: () => gone.promise });
  assert.equal(w.flow.release(), undefined, 'nothing to wait for: the wizard closes at once');
  const next = wizard({ inspect: PLAN_SMALL }); // the wizard was closed and opened again
  const taking = next.flow.take('/a/two.zip');
  await settle();
  assert.equal(next.named('inspect').length, 0);
  assert.equal(next.arc.phase, 'listing');
  gone.ok();
  await taking;
  assert.equal(next.named('inspect').length, 1);
});

test('C8: it waits after an orphan and after a discard that fails, and for every one that still runs', async () => {
  const unpacked = later();
  const slow = later();
  const w = wizard({ unpack: () => unpacked.promise, discard: () => slow.promise });
  const taking = w.flow.take('/a/one.zip');
  await settle();
  w.dispatch({ type: 'cancel' });
  unpacked.ok(OUT_ASK);
  await taking;
  const second = await Promise.race([asked({ discard: () => Promise.reject('no') }), settle()]);
  assert.equal(second, undefined, 'the orphan is still being removed');
  const next = wizard();
  const later2 = next.flow.take('/a/two.zip');
  await settle();
  assert.equal(next.named('inspect').length, 0);
  slow.no('it could not be removed');
  await later2;
  assert.equal(next.named('inspect').length, 1, 'a failure does not stop the next file');
});

test('C8: a pick that is cancelled or left during the wait calls nothing', async () => {
  for (const leave of [(w) => w.dispatch({ type: 'cancel' }), (w) => w.flow.release()]) {
    const gone = later();
    const old = await asked({ discard: () => gone.promise });
    old.flow.release();
    const w = wizard();
    const taking = w.flow.take('/a/two.zip');
    await settle();
    leave(w);
    gone.ok();
    await taking;
    assert.deepEqual(w.calls, []);
    assert.equal(w.arc.phase, 'idle');
  }
});

// ---- "Stop unpacking?" (from 2 GB) and an unpack that ends behind it ------------------------------------------

/** A big archive that is being unpacked, with the box open; `unpacked` ends the unpack. */
async function boxOpen() {
  const unpacked = later();
  const w = wizard({ unpack: () => unpacked.promise });
  const taking = w.flow.take('/a/one.zip');
  await settle();
  const cancelling = w.flow.cancel();
  await settle();
  assert.equal(w.boxes.length, 1);
  return { w, unpacked, box: w.boxes[0], done: () => Promise.all([taking, cancelling]) };
}

for (const [what, outcome] of [['a question', OUT_ASK], ['a result', OUT_GAME]]) {
  test(`the unpack ends with ${what} behind the box: nothing changes there until the box is answered`, async () => {
    const { w, unpacked, box, done } = await boxOpen();
    unpacked.ok(outcome);
    await settle();
    assert.equal(w.arc.phase, 'unpacking');
    assert.equal(w.placed.length, 0);
    box.ok(false);
    await done();
    assert.equal(w.arc.phase, outcome === OUT_ASK ? 'asking' : 'placed', '"Keep unpacking" shows what came');
    assert.equal(w.placed.length, outcome === OUT_ASK ? 0 : 1);
    assert.equal(w.named('discard').length, 0);
    assert.equal(w.named('cancel').length, 0);
  });

  test(`"Stop and delete" after the unpack has ended with ${what}: the job is discarded once, as after a cancel`, async () => {
    const { w, unpacked, box, done } = await boxOpen();
    unpacked.ok(outcome);
    await settle();
    box.ok(true);
    await done();
    assert.equal(w.arc.phase, 'cancelled');
    assert.equal(w.placed.length, 0);
    w.flow.release(); // and then the wizard is closed
    assert.deepEqual(w.named('discard'), [['discard', outcome.job]]);
  });
}

test('"Stop and delete" while it still unpacks stops the job; a failure behind the box is shown after either answer', async () => {
  const run = await boxOpen();
  run.box.ok(true);
  await settle();
  assert.equal(run.w.arc.phase, 'stopping');
  assert.equal(run.w.named('cancel').length, 1);
  run.unpacked.no({ kind: 'cancelled' });
  await run.done();
  assert.equal(run.w.arc.phase, 'cancelled');
  assert.equal(run.w.named('discard').length, 0, 'the backend removed the files itself');

  for (const stop of [true, false]) {
    const f = await boxOpen();
    f.unpacked.no({ kind: 'disk_full' });
    await settle();
    assert.equal(f.w.arc.phase, 'unpacking');
    f.box.ok(stop);
    await f.done();
    assert.equal(f.w.arc.phase, 'failed');
  }
});

test('one box at a time: Escape or B that reaches the wizard with the box open asks nothing more', async () => {
  const { w, unpacked, box, done } = await boxOpen();
  await w.flow.cancel();
  assert.equal(w.boxes.length, 1);
  box.ok(false);
  unpacked.ok(OUT_GAME);
  await done();
  assert.equal(w.arc.phase, 'placed');
});

test('the wizard goes away with the box open: the files that came are discarded once, whatever the answer', async () => {
  for (const stop of [true, false]) {
    const { w, unpacked, box, done } = await boxOpen();
    w.flow.release();
    unpacked.ok(OUT_ASK);
    box.ok(stop);
    await done();
    assert.equal(w.named('discard').length, 1);
    assert.equal(w.arc.phase, 'idle');
  }
});

test('a small archive is stopped without a question, and the look inside is only dropped', async () => {
  const w = wizard({ inspect: PLAN_SMALL, unpack: () => new Promise(() => {}) });
  w.flow.take('/a/one.zip');
  await settle();
  await w.flow.cancel();
  assert.equal(w.arc.phase, 'stopping');
  assert.equal(w.named('cancel').length, 1);
  const l = wizard({ inspect: () => new Promise(() => {}) });
  l.flow.take('/a/one.zip');
  await settle();
  await l.flow.cancel();
  assert.equal(l.arc.phase, 'idle');
  assert.equal(l.named('cancel').length + w.boxes.length + l.boxes.length, 0);
});
