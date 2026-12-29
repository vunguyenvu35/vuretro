// Tests of the additions to gamepadNav.js for Home (UI-09 W2): the shoulder buttons, the optional
// onCommand hook and the [inert] filter. gamepadNav.test.js is not touched; these use a small fake
// browser so the real startGamepadNav loop runs under node:test.
import test, { beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readShoulders, readPad, startGamepadNav, holdMessage, scrollMessage } from './gamepadNav.js';

const pad = (pressed = [], axes = [0, 0]) => ({ buttons: Array.from({ length: 16 }, (_, i) => ({ pressed: pressed.includes(i) })), axes });
const LB = 4;
const RB = 5;
const RIGHT = 15;
const A = 0;
const B = 1;

test('UI-09-R78: readShoulders reads buttons 4 (LB) and 5 (RB) of a standard pad', () => {
  assert.deepEqual(readShoulders(pad()), { lb: false, rb: false });
  assert.deepEqual(readShoulders(pad([LB])), { lb: true, rb: false });
  assert.deepEqual(readShoulders(pad([RB])), { lb: false, rb: true });
  assert.deepEqual(readShoulders(pad([LB, RB])), { lb: true, rb: true });
  assert.deepEqual(readShoulders({ buttons: [], axes: [] }), { lb: false, rb: false }, 'a pad with fewer buttons');
});

test('latent trap: readPad does not report the shoulders (they must never go through move())', () => {
  assert.deepEqual(Object.keys(readPad(pad([LB, RB]))).sort(), ['a', 'b', 'down', 'left', 'right', 'up']);
  assert.equal(Object.values(readPad(pad([LB, RB]))).some(Boolean), false);
});

// ---- a fake browser -------------------------------------------------------------------------
const saved = {};
let env;

function setGlobal(name, value) {
  if (!(name in saved)) saved[name] = Object.getOwnPropertyDescriptor(globalThis, name);
  Object.defineProperty(globalThis, name, { value, configurable: true, writable: true });
}

function el(name, x, { inert = false } = {}) {
  return {
    name,
    inert,
    clicks: 0,
    r: { x, y: 0, width: 10, height: 10 },
    getBoundingClientRect() {
      return this.r;
    },
    focus() {
      env.doc.activeElement = this;
    },
    click() {
      this.clicks++;
    },
    scrollIntoView() {},
    closest(sel) {
      return sel === '[inert]' && this.inert ? this : null;
    },
  };
}

beforeEach(() => {
  env = { pad: null, queries: 0, events: [], rafs: [], elements: [], modals: [] };
  env.doc = {
    activeElement: null,
    documentElement: { dataset: {} },
    querySelectorAll: (sel) => (sel === '[aria-modal="true"]' ? env.modals : (env.queries++, env.elements)),
    dispatchEvent: (e) => env.events.push(e),
  };
  setGlobal('window', { addEventListener() {}, removeEventListener() {} });
  setGlobal('navigator', { getGamepads: () => (env.pad ? [null, env.pad] : [null]) });
  setGlobal('document', env.doc);
  setGlobal('getComputedStyle', () => ({ visibility: 'visible' }));
  setGlobal('KeyboardEvent', class { constructor(type, init) { this.type = type; Object.assign(this, init); } });
  setGlobal('requestAnimationFrame', (fn) => (env.rafs.push(fn), env.rafs.length));
  setGlobal('cancelAnimationFrame', () => { env.rafs.length = 0; env.stopped = true; });
});

afterEach(() => {
  for (const [name, d] of Object.entries(saved)) {
    if (d) Object.defineProperty(globalThis, name, d);
    else delete globalThis[name];
    delete saved[name];
  }
});

/** Run one animation frame at time `t` with `buttons` held. */
function frame(t, buttons) {
  env.pad = buttons ? pad(buttons) : null;
  const fn = env.rafs.pop();
  assert.ok(fn, 'the loop is running');
  fn(t);
}

test('without hooks the existing behaviour is unchanged: Right moves the focus to the neighbour, A clicks, B sends Escape', () => {
  const [a, b] = [el('a', 0), el('b', 20)];
  env.elements = [a, b];
  env.doc.activeElement = a;
  startGamepadNav(() => false);
  frame(0, [RIGHT]);
  assert.equal(env.doc.activeElement, b);
  frame(10, []);
  frame(20, [A]);
  assert.equal(b.clicks, 1);
  frame(30, []);
  frame(40, [B]);
  assert.equal(env.events.length, 1);
  assert.equal(env.events[0].key, 'Escape');
  assert.equal(env.doc.documentElement.dataset.input, 'pad');
});

test('without hooks the shoulder buttons do nothing at all (they never reach move())', () => {
  const [a, b] = [el('a', 0), el('b', 20)];
  env.elements = [a, b];
  env.doc.activeElement = a;
  startGamepadNav(() => false);
  frame(0, [LB]);
  frame(10, [RB]);
  frame(20, [LB, RB]);
  assert.equal(env.doc.activeElement, a, 'the focus did not move right');
  assert.equal(env.queries, 0, 'no focus search was made');
  assert.equal(env.doc.documentElement.dataset.input, undefined);
});

test('UI-09-R78: with a hook LB and RB are reported once per press, with no repeat while held', () => {
  const got = [];
  startGamepadNav(() => false, { onCommand: (c) => (got.push(c), true) });
  frame(0, [RB]);
  for (let t = 16; t < 2500; t += 16) frame(t, [RB]); // held for 2.5 s
  assert.deepEqual(got, ['rb']);
  frame(2600, []);
  frame(2616, [LB]);
  frame(2632, [LB, RB]);
  assert.deepEqual(got, ['rb', 'lb', 'rb']);
});

test('a hook that consumes a direction stops the geometric move, and the repeat keeps the existing 380 / 110 ms rhythm', () => {
  const [a, b] = [el('a', 0), el('b', 20)];
  env.elements = [a, b];
  env.doc.activeElement = a;
  const at = [];
  startGamepadNav(() => false, { onCommand: (c) => (c === 'right' ? (at.push(env.t), true) : false) });
  for (let t = 1000; t <= 1700; t += 10) {
    env.t = t;
    frame(t, [RIGHT]);
  }
  assert.equal(env.doc.activeElement, a, 'move() was not used');
  assert.deepEqual(at, [1000, 1380, 1490, 1600, 1710 > 1700 ? undefined : 1710].filter((x) => x !== undefined));
  assert.equal(env.doc.documentElement.dataset.input, 'pad', 'the pad is the last input even when the hook took the key');
});

test('UI-09-R48: after release nothing is queued', () => {
  const got = [];
  startGamepadNav(() => false, { onCommand: (c) => (got.push(c), true) });
  frame(0, [RIGHT]);
  frame(400, [RIGHT]);
  const n = got.length;
  frame(410, []);
  for (let t = 420; t < 1000; t += 16) frame(t, []);
  assert.equal(got.length, n);
});

test('a hook that returns false lets the existing move happen', () => {
  const [a, b] = [el('a', 0), el('b', 20)];
  env.elements = [a, b];
  env.doc.activeElement = a;
  const seen = [];
  startGamepadNav(() => false, { onCommand: (c) => (seen.push(c), false) });
  frame(0, [RIGHT]);
  assert.deepEqual(seen, ['right']);
  assert.equal(env.doc.activeElement, b);
});

test('the hook sees A and B first; when it declines, A clicks and B sends Escape as before', () => {
  const a = el('a', 0);
  env.elements = [a];
  env.doc.activeElement = a;
  const seen = [];
  startGamepadNav(() => false, { onCommand: (c) => (seen.push(c), c === 'a') });
  frame(0, [A]);
  assert.equal(a.clicks, 0, 'consumed');
  frame(10, []);
  frame(20, [B]);
  assert.deepEqual(seen, ['a', 'b']);
  assert.equal(env.events.length, 1);
});

test('the hook is not called while navigation is paused (a dialog, a capture, a game)', () => {
  const got = [];
  let paused = true;
  startGamepadNav(() => paused, { onCommand: (c) => (got.push(c), true) });
  frame(0, [LB, RIGHT]);
  frame(16, []);
  assert.deepEqual(got, []);
  paused = false;
  frame(32, [LB]);
  assert.deepEqual(got, ['lb']);
});

test('UI-09-R51: elements inside an [inert] subtree are never picked', () => {
  const [a, mid, c] = [el('a', 0), el('mid', 20, { inert: true }), el('c', 40)];
  env.elements = [a, mid, c];
  env.doc.activeElement = a;
  startGamepadNav(() => false);
  frame(0, [RIGHT]);
  assert.equal(env.doc.activeElement, c, 'skipped the inert one');
});

test('with nothing inert the candidates are as before', () => {
  const [a, mid, c] = [el('a', 0), el('mid', 20), el('c', 40)];
  env.elements = [a, mid, c];
  env.doc.activeElement = a;
  startGamepadNav(() => false);
  frame(0, [RIGHT]);
  assert.equal(env.doc.activeElement, mid);
});

test('the stop function still stops the loop', () => {
  const stop = startGamepadNav(() => false, { onCommand: () => true });
  stop();
  assert.equal(env.stopped, true);
});

test('startGamepadNav still works with the paused argument alone and with no argument', () => {
  startGamepadNav();
  assert.equal(env.rafs.length, 1);
  startGamepadNav(() => false);
  assert.equal(env.rafs.length, 2);
});

// ---- the message of a question that is too long (BACKUP-SYSTEM-1 screen spec, 3c "Fit", VBK-21b) ----------------------
const UP = 12;
const DOWN = 13;
const message = (scrollHeight, clientHeight = 200) => ({ scrollHeight, clientHeight, scrollTop: 0 });

test('VBK-21b: Up and Down on the pad scroll a long message by 63 px a press; the focus and Home get nothing', () => {
  const [a, b] = [el('a', 0), el('b', 20)];
  env.elements = [a, b];
  env.doc.activeElement = a;
  const got = [];
  const long = message(900);
  holdMessage(long);
  try {
    startGamepadNav(() => false, { onCommand: (c) => (got.push(c), false) });
    frame(0, [DOWN]);
    assert.equal(long.scrollTop, 63);
    frame(10, []);
    frame(20, [DOWN]);
    assert.equal(long.scrollTop, 126);
    frame(30, []);
    frame(40, [UP]);
    assert.equal(long.scrollTop, 63);
    assert.equal(env.doc.activeElement, a);
    assert.deepEqual([got, env.queries], [[], 0]);
    assert.equal(env.doc.documentElement.dataset.input, 'pad');
    frame(50, []);
    frame(60, [RIGHT]);
    assert.equal(env.doc.activeElement, b, 'Right does what it did');
    frame(70, []);
    frame(80, [A]);
    assert.equal(b.clicks, 1);
    assert.deepEqual(got, ['right', 'a']);
  } finally {
    holdMessage(null);
  }
});

test('VBK-21c: a message that fits, or none, takes no command', () => {
  for (const m of [message(200), null]) {
    holdMessage(m);
    assert.equal(scrollMessage('down'), false);
    assert.equal(scrollMessage('up'), false);
    if (m) assert.equal(m.scrollTop, 0);
  }
  holdMessage(message(900));
  for (const other of ['left', 'right', 'a', 'b', 'lb']) assert.equal(scrollMessage(other), false, other);
  holdMessage(null);
});

// ---- PAD-CONFIRM-BEHIND-1: while a dialog is open the pad stays inside it --------------------------------------------
const LEFT = 14;
const modal = (role, ...inside) => ({ role, matches: (sel) => sel === `[role="${role}"]`, contains: (e) => inside.includes(e) });
const place = (e, x, y) => ((e.r = { x, y, width: 10, height: 10 }), e);

/** Two buttons of a dialog, side by side, with a control of the page on every side, nearer than the other button. */
function dialogOverPage(role) {
  const [no, yes] = [place(el('no', 0), 100, 100), place(el('yes', 0), 160, 100)];
  const page = [[100, 80], [100, 120], [80, 100], [120, 100], [160, 80], [160, 120], [180, 100]].map(([x, y], i) => place(el(`page ${i}`, 0), x, y));
  env.elements = [...page, no, yes];
  env.modals = [modal(role, no, yes)];
  env.doc.activeElement = no;
  return { no, yes, page };
}
let clock = 0;
const tap = (buttons) => {
  frame((clock += 1000), buttons);
  frame((clock += 10), []);
};
/** The stick instead of buttons. */
const tilt = (axes) => {
  env.pad = pad([], axes);
  env.rafs.pop()((clock += 1000));
  frame((clock += 10), []);
};

/** The dialogs that open over a page, by the role that their own source gives them. */
const DIALOGS = ['ConfirmDialog', 'Modal', 'SteamDialog', 'CoreOptions', 'PcWizard', 'home/RenameDialog'];
for (const name of DIALOGS) {
  test(`PAD-CONFIRM-BEHIND-1: ${name}: no direction leaves it, and A presses only what is in it`, () => {
    const source = readFileSync(new URL(`../components/${name}.svelte`, import.meta.url), 'utf8');
    const role = /role="((?:alert)?dialog)" aria-modal="true"/.exec(source)?.[1];
    assert.ok(role, 'it says that it is modal');
    const { no, yes, page } = dialogOverPage(role);
    startGamepadNav(() => false);
    for (const go of [() => tap([UP]), () => tap([DOWN]), () => tap([LEFT]), () => tilt([0, -1]), () => tilt([0, 1]), () => tilt([-1, 0])]) {
      go();
      assert.equal(env.doc.activeElement, no);
    }
    tap([RIGHT]);
    assert.equal(env.doc.activeElement, yes);
    for (const go of [() => tap([UP]), () => tap([DOWN]), () => tap([RIGHT]), () => tilt([1, 0])]) {
      go();
      assert.equal(env.doc.activeElement, yes);
    }
    tap([A]);
    tilt([-1, 0]);
    assert.equal(env.doc.activeElement, no);
    assert.equal(yes.clicks, 1);

    // the focus is behind it, for whatever reason: A presses nothing, a direction brings it in
    env.doc.activeElement = page[0];
    tap([A]);
    assert.equal(page[0].clicks, 0);
    tap([DOWN]);
    assert.equal(env.doc.activeElement, no);

    // closed: as before
    env.modals = [];
    env.elements = page;
    env.doc.activeElement = page[0];
    tap([DOWN]);
    assert.equal(env.doc.activeElement, page[1]);
    tap([A]);
    assert.equal(page[1].clicks, 1);
  });
}

test('PAD-CONFIRM-BEHIND-1: a question over another dialog has the pad, wherever it stands in the page', () => {
  const { no, yes, page } = dialogOverPage('alertdialog');
  const [question] = env.modals;
  env.modals = [question, modal('dialog', ...page)];
  startGamepadNav(() => false);
  tap([DOWN]);
  assert.equal(env.doc.activeElement, no);
  tap([RIGHT]);
  assert.equal(env.doc.activeElement, yes);
  env.modals = [modal('dialog', ...page)];
  tap([UP]);
  assert.ok(page.includes(env.doc.activeElement), 'the other one has it again');
});
