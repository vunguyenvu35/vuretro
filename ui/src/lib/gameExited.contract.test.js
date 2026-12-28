// REN-04 (ADR-017): the page and the app speak the same contract at the end of a game. gameExited.contract.json is what the
// real Rust `Exited` says (src-tauri/src/commands/launch.rs makes it and fails when it differs); here the page words it, and
// the words are those of the screen spec (docs/03-design/REN-04/screen-spec.md, section 1).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { cardText, showQuickExit, titleFor } from './quickExit.js';

const contract = JSON.parse(readFileSync(new URL('./gameExited.contract.json', import.meta.url), 'utf8'));
const GAME = '/Users/me/Games/roms/pc/BBTAG.iso';
const GAMES = [{ path: '/roms/pc/other.iso', title: 'Another Game' }, { path: GAME, title: 'BlazBlue' }];

/** What the person sees after `payload`: the texts of the card with the library title, and without one; null: no card. */
function seen(payload, before = null) {
  const state = { quickExit: before, baseNotice: { reason: 'component' } };
  const shown = showQuickExit(state, payload);
  assert.equal(shown, state.quickExit !== before);
  assert.equal(state.baseNotice === null, shown, 'one card at a time');
  return shown ? { card: cardText(state.quickExit, titleFor(state.quickExit, GAMES)), untitled: cardText(state.quickExit, null) } : null;
}

const RETRY = 'vuretro tries again the next time you press Play.';
const OWN = {
  dxvk: ['DXVK could not be added', `Until it is, the game uses Wine's own graphics. ${RETRY}`],
  parts: ['Some graphics parts could not be changed', `Until they are, the game may not run as it should. ${RETRY}`],
  partsLeft: ['Some graphics parts could not be changed', 'The game may not run as it should.'],
};

test('the file has the cases this test knows, and both keys are always there', () => {
  const { about, ...cases } = contract;
  assert.deepEqual(Object.keys(cases).sort(), ['dxvk', 'dxvkAndQuickExit', 'nothing', 'parts', 'partsLeft']);
  for (const [name, p] of Object.entries(cases)) assert.deepEqual(Object.keys(p).sort(), ['graphics', 'quickExit'], name);
});

test('a game that ended with nothing to say shows no card', () => {
  assert.equal(seen(contract.nothing), null);
});

for (const [name, [title, body]] of Object.entries(OWN)) {
  test(`${name}: a card of its own names the game, with no log row and no button (V2, V5, V10)`, () => {
    const { card, untitled } = seen(contract[name]);
    assert.equal(card.title, `BlazBlue: ${title}`);
    assert.equal(card.body, body);
    assert.equal(card.path, '');
    assert.equal(card.openSteam, false);
    assert.equal(untitled.title, title);
    assert.equal(untitled.body, body);
  });
}

test('with a quick exit too: the quick-exit card, with one sentence more at its end (V8)', () => {
  const { card } = seen(contract.dxvkAndQuickExit);
  const { card: plain } = seen({ ...contract.dxvkAndQuickExit, graphics: null });
  assert.equal(card.title, 'BlazBlue closed right after it started');
  assert.deepEqual(card, { ...plain, body: `${plain.body} DXVK could not be added.` });
  assert.ok(card.path, 'the log row is there');
  const parts = seen({ ...contract.dxvkAndQuickExit, graphics: contract.parts.graphics }).card;
  assert.equal(parts.body, `${plain.body} Some graphics parts could not be changed.`);
});

test('a failed Steam message in the place stays, and a quick exit still takes it (V11)', () => {
  const failure = { game: 'steam:570', steamFailure: { title: 'F', body: 'B' }, log: null };
  for (const name of Object.keys(OWN)) assert.equal(seen(contract[name], failure), null, name);
  assert.equal(seen(contract.dxvkAndQuickExit, failure).card.title, 'BlazBlue closed right after it started');
  // an older message of a game does not stay
  assert.equal(seen(contract.parts, { game: GAME, graphics: contract.dxvk.graphics.text }).card.title, `BlazBlue: ${OWN.parts[0]}`);
});

test('a payload with no graphics, or one that is no sentence, says nothing about them', () => {
  for (const graphics of [undefined, null, 'x', {}, { game: GAME }, { game: GAME, text: '' }, { game: GAME, text: 3 }]) {
    assert.equal(seen({ quickExit: null, graphics }), null, JSON.stringify(graphics));
  }
});

// ---- run 2e: the mock of the page (ui-shots) says what the app says ----

/** The mock as the page gets it with this hash. */
async function mockAt(hash) {
  globalThis.location = { hash };
  try {
    return await import(`./mock.js?contract=${encodeURIComponent(hash)}`);
  } finally {
    delete globalThis.location;
  }
}

for (const kind of ['dxvk', 'parts']) {
  test(`the mock's "#quickexit=${kind}" is a Play whose end is the payload of the contract, with the game that was played`, async (t) => {
    const m = await mockAt(`#library,quickexit=${kind}`);
    t.after(() => delete globalThis.mockPlay);
    const [lines, ends] = [[], []];
    m.mockPreparingListen((l) => lines.push(l));
    m.mockPreparedListen(() => lines.push('prepared'));
    m.mockGameExitedListen((p) => ends.push(p));
    let started = false;
    const play = m.mock.launch_game({ path: '/roms/pc/x.zip' }).then(() => (started = true));
    await new Promise((r) => setTimeout(r, 20));
    assert.equal(started, false, 'the set-up card can be looked at');
    // the lines are Rust's, and the sentence is not one of them
    const rust = readFileSync(new URL('../../../crates/library/src/adapters/wine_installer.rs', import.meta.url), 'utf8');
    const back = rust.match(/pub const LINE_PUTTING_BACK: &str = "([^"]+)";/)[1];
    assert.equal(lines[0], 'Starting');
    assert.ok(lines[1].startsWith(`${back} (before: `), lines[1]);
    globalThis.mockPlay.start();
    await play;
    assert.equal(lines.at(-1), 'prepared');
    for (const l of lines) assert.ok(!Object.values(contract).some((c) => c.graphics?.text === l), l);
    assert.deepEqual(ends, [], 'nothing is said while the game is open');
    globalThis.mockPlay.end();
    const want = structuredClone(contract[kind]);
    want.graphics.game = '/roms/pc/x.zip';
    assert.deepEqual(ends, [want]);
  });
}

test("the mock's quick exits have the keys of the contract, and nothing about graphics parts", async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  const kinds = Object.keys((await mockAt('')).MOCK_QUICK_EXITS);
  assert.ok(kinds.length >= 5);
  for (const kind of kinds) {
    const m = await mockAt(`#library,quickexit=${kind}`);
    const ends = [];
    m.mockGameExitedListen((p) => ends.push(p));
    t.mock.timers.tick(600);
    assert.equal(ends.length, 1, kind);
    assert.equal(ends[0].graphics, null, kind);
    assert.deepEqual(Object.keys(ends[0].quickExit).sort(), Object.keys(contract.dxvkAndQuickExit.quickExit).sort(), kind);
  }
});
