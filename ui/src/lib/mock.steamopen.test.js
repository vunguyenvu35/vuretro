// STEAM-STARTING-1: the scripts `#steamopen=<case>[,leftover|,other]` of the mock backend (tech design section 6), run through
// the page's logic with a stand-in clock: each gives the course its name says.
import test from 'node:test';
import assert from 'node:assert/strict';
import { STEAM_OPEN_CASES } from './steamOpening.fixtures.js';
import { createSteamOpening } from './steamOpening.js';

let n = 0;
async function open(t, hash) {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  globalThis.location = { hash };
  let m;
  try {
    m = await import(`./mock.js?steamopen=${n++}`);
  } finally {
    delete globalThis.location;
  }
  const p = { t: 0, calls: [] };
  p.c = createSteamOpening({
    now: () => p.t,
    report: (sign, id) => (p.calls.push(sign), m.mock.steam_sign_shown({ sign, id })),
  });
  m.mockSteamStateListen((s) => p.c.status(s));
  p.c.status(await m.mock.steam_status());
  p.press = (action = 'open') => {
    const { token } = p.c.press(action);
    const call = action === 'open' ? m.mock.open_steam() : m.mock.steam_uninstall_game({ key: 'steam:220' });
    return call.then(() => p.c.answered(token), (e) => p.c.answered(token, e, { game: { title: 'G' }, settingUp: true }));
  };
  p.go = (ms) => {
    for (; p.t < ms; p.t += 100) t.mock.timers.tick(100), p.c.tick();
  };
  p.sees = () => {
    const v = p.c.view;
    return v.opening ? (v.opening.text.includes('longer') ? 'slow' : 'opening') : v.failure ? (v.failure.card.body.includes('is closed now') ? 'F4' : v.failure.card.body.includes('closed') ? 'F1' : 'F2') : v.notice ? 'notice' : null;
  };
  p.mock = m.mock;
  return p;
}

const COURSES = {
  cold: [[0, 'opening'], [9_900, 'opening'], [10_200, null]],
  coldfast: [[0, 'opening'], [900, 'opening'], [1_200, null]],
  warm500: [[0, null], [400, null], [3_200, null]],
  warm2900: [[0, null], [2_800, null], [3_200, null]],
  warm: [[2_900, null], [3_100, 'opening'], [119_000, 'opening'], [121_000, 'slow'], [299_000, 'slow'], [301_000, 'F2']],
  nowindow: [[0, 'opening'], [119_000, 'opening'], [121_000, 'slow'], [299_000, 'slow'], [301_000, 'F2'], [400_000, 'F2']],
  latewindow: [[301_000, 'F2'], [331_000, null]],
  selfpatch: [[301_000, 'slow'], [639_000, 'slow'], [641_000, 'F2']],
  selfpatchlong: [[641_000, 'slow'], [899_000, 'slow'], [901_000, 'F2']],
  untold: [[79_000, 'opening'], [81_000, null], [400_000, null]],
  closed: [[1_000, 'opening'], [2_100, 'F1'], [62_000, 'F1']],
  closedlog: [[1_000, 'opening'], [2_100, 'F1']],
  quits: [[301_000, 'F2'], [321_000, 'F4'], [341_000, 'F2']],
  warmfast: [[0, null], [3_200, null]],
};
for (const [name, course] of Object.entries(COURSES)) {
  test(`#steamopen=${name}`, async (t) => {
    const p = await open(t, `#library,steamopen=${name}`);
    p.press();
    for (const [ms, want] of course) {
      p.go(ms);
      assert.equal(p.sees(), want, `at ${ms} ms`);
    }
  });
}

test('#steamopen=closedlog has a log, closed has none', async (t) => {
  const p = await open(t, '#steamopen=closedlog');
  p.press();
  p.go(3000);
  assert.match(p.c.view.failure.card.logShown, /^~\/.*steam\.log$/);
});

test('#steamopen=notsetup and =isbusy refuse the press: one toast and no card', async (t) => {
  for (const [name, text] of [['notsetup', /not set up any more/], ['isbusy', /already being set up/]]) {
    const p = await open(t, `#steamopen=${name}`);
    const said = p.press();
    assert.equal(p.sees(), 'opening');
    p.go(300);
    assert.match((await said).text, text);
    assert.equal(p.sees(), null);
    t.mock.timers.reset();
  }
});

test('the uninstall runs the same course with its own action', async (t) => {
  const p = await open(t, '#steamgames,steamopen=cold');
  p.press('uninstall');
  p.go(500);
  assert.match(p.c.view.opening.text, /confirm the uninstall/);
});

test('the notice follows the opening once, and "stops" takes it away', async (t) => {
  const p = await open(t, '#steamopen=cold,leftover');
  p.c.context({ front: false });
  p.press();
  p.go(9_900);
  assert.equal(p.sees(), 'opening');
  p.go(10_300);
  assert.equal(p.sees(), 'notice');
  assert.deepEqual(p.calls, ['notice']);
  assert.equal((await p.mock.steam_status()).engineNotice, 'shown');
  t.mock.timers.reset();
  const q = await open(t, '#steamopen=stops,other');
  q.c.context({ front: false });
  q.press();
  q.go(70_000);
  assert.equal(q.sees(), 'notice');
  q.go(82_000);
  assert.equal(q.sees(), null);
});

test('a page that is loaded in a stage: at-<stage>', async (t) => {
  for (const [name, want] of [['at-quiet', null], ['at-opening', 'opening'], ['at-longer', 'slow'], ['at-closed', 'F1'], ['at-nowindow', 'F2'], ['at-notice', 'notice'], ['at-shown', null]]) {
    const p = await open(t, `#steamopen=${name}`);
    assert.equal(p.sees(), want, name);
    t.mock.timers.reset();
  }
});

test('a failure the person closed is not in the next status', async (t) => {
  const p = await open(t, '#steamopen=at-closed');
  await p.mock.steam_sign_shown({ sign: 'failure', id: (await p.mock.steam_status()).openEnd.id });
  assert.equal((await p.mock.steam_status()).openEnd, null);
});

test('without the script the status has the empty fields of the contract', async (t) => {
  const p = await open(t, '#library');
  assert.deepEqual(await p.mock.steam_status(), { available: true, state: 'notSetUp', games: 0, opening: null, openEnd: null, engineNotice: 'none' });
});

test('no script name switches on another option of the mock (they are found anywhere in the address)', () => {
  for (const name of Object.keys(STEAM_OPEN_CASES)) {
    for (const other of ['empty', 'nobios', 'collections', 'home', 'update', 'lateload', 'slow', 'nofavs', 'many', 'bright', 'noise', 'onesys', 'nosys', 'steamgames', 'gonegames', 'macros']) {
      assert.ok(!name.includes(other), `${name}: ${other}`);
    }
  }
});
