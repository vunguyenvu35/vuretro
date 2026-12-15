// BASE-RETRY UI (screen spec docs/03-design/BASE-RETRY/screen-spec.md): the reason mapping, when the
// notice is read, the menu item, the footnotes and the status lines. Pure logic and server-side renders.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'vite';
import { gameMenuItems } from './gameMenu.js';
import { stepText } from './launchcard.js';
import { reasonKey, REASON_TEXT, noticeAfterSetup, isAgainLine, retryRefusedText } from './baseRetry.js';

const S = {
  title: 'Some Windows components were not added',
  download: 'A helper tool could not be downloaded. Check your connection.',
  checksum: 'The helper tool we downloaded failed its safety check, so it was not used.',
  component: 'A Windows component could not be added.',
  timeout: 'A Windows component took too long and was stopped.',
  howto: 'The game starts without them. To try again, use "Retry Windows components" in the game\'s menu.',
  s3: 'The first time can take a few minutes.',
  s4: 'Trying the Windows components again. This can take a few minutes.',
  busy: 'Close the game first, then try again.',
};

// VW-BR-27
test('the cause mapping and its priority', () => {
  assert.equal(reasonKey(['tool-download']), 'tool-download');
  assert.equal(reasonKey(['tool-refused']), 'tool-checksum');
  assert.equal(reasonKey(['timeout']), 'timeout');
  assert.equal(reasonKey(['verb']), 'component');
  for (const odd of [[], undefined, [''], ['mystery'], [null]]) assert.equal(reasonKey(odd), 'component');
  assert.equal(reasonKey(['verb', 'tool-refused']), 'tool-checksum');
  assert.equal(reasonKey(['verb', 'timeout']), 'timeout');
  assert.equal(reasonKey(['timeout', 'tool-download', 'verb']), 'tool-download');
  assert.equal(reasonKey(['tool-download', 'tool-refused']), 'tool-checksum');
  assert.equal(REASON_TEXT['tool-download'], S.download);
  assert.equal(REASON_TEXT['tool-checksum'], S.checksum);
  assert.equal(REASON_TEXT.timeout, S.timeout);
  assert.equal(REASON_TEXT.component, S.component);
});

// VW-BR-28
test('a list of only verb causes never reads as a tool problem', () => {
  const text = REASON_TEXT[reasonKey(['verb', 'verb'])];
  assert.doesNotMatch(text, /downloaded|helper tool|safety check/);
});

// VW-BR-30 and the rule "read once, after a setup whose card was shown and ran a base step"
test('the status is read only after a shown setup that ran a base step', async () => {
  let reads = 0;
  const status = async () => {
    reads++;
    return { failed: [{ verb: 'vcrun2015', cause: 'tool-refused' }], log: true };
  };
  const base = { path: '/g.iso', readStatus: status };
  assert.equal(await noticeAfterSetup({ ...base, payload: { baseStep: false }, cardShown: true }), null);
  assert.equal(await noticeAfterSetup({ ...base, payload: { baseStep: true }, cardShown: false }), null);
  assert.equal(await noticeAfterSetup({ ...base, payload: undefined, cardShown: true }), null);
  assert.equal(await noticeAfterSetup({ ...base, payload: { baseStep: true }, cardShown: true, path: null }), null);
  assert.equal(reads, 0);
  const got = await noticeAfterSetup({ ...base, payload: { baseStep: true }, cardShown: true });
  assert.deepEqual(got, { failed: true, reason: 'tool-checksum' });
  assert.equal(reads, 1);
});

test('nothing failed after the retry gives no notice and clears the flag (VW-BR-29); an error in the read gives none', async () => {
  const got = await noticeAfterSetup({ payload: { baseStep: true }, cardShown: true, path: '/g', readStatus: async () => ({ failed: [], log: false }) });
  assert.deepEqual(got, { failed: false, reason: null });
  const bad = await noticeAfterSetup({ payload: { baseStep: true }, cardShown: true, path: '/g', readStatus: async () => { throw new Error('x'); } });
  assert.equal(bad, null);
});

test('the busy answer reads as the exact toast text, other errors as they are', () => {
  assert.equal(retryRefusedText('this game is already being set up: wait for it to finish'), S.busy);
  assert.equal(retryRefusedText('boom'), 'boom');
});

test('the again line is told apart', () => {
  assert.equal(isAgainLine('Trying the Windows components again'), true);
  assert.equal(isAgainLine('Installing corefonts (winetricks)'), false);
  assert.equal(isAgainLine(null), false);
});

// VW-BR-22, 23 and the raw "Not adding" line
test('the status lines: the helper tool, the again line, the skip line is the generic one', () => {
  assert.equal(stepText('Getting the helper tool (cabextract)'), 'Getting a helper tool for Windows components');
  assert.equal(stepText('cabextract for winetricks'), 'Getting a helper tool for Windows components');
  assert.equal(stepText('Installing corefonts (winetricks)'), 'Installing fonts');
  // the skip line is fixed text with no keyword: row 7, the generic status
  assert.equal(stepText('Skipping the Windows components'), 'Getting things ready');
  assert.doesNotMatch(stepText('Trying the Windows components again'), /again|cabextract/i);
});

// VW-BR-1..3, 6, 8
const game = (extra = {}) => ({ path: '/roms/a.iso', title: 'A', system: 'windows', favorite: false, blocked: null, imported: true, ...extra });
const calls = [];
const actions = new Proxy({}, { get: (_, n) => (...a) => calls.push([n, ...a]) });
const labels = (items) => items.map((i) => (i.separator ? '---' : i.label));

test('the menu item sits after the settings item and before Wine tools, only with a recorded failure', () => {
  for (const opts of [{}, { home: true }]) {
    const none = labels(gameMenuItems(game(), actions, opts));
    assert.ok(!none.includes('Retry Windows components'));
    const items = gameMenuItems(game(), actions, { ...opts, baseFailed: true });
    const l = labels(items);
    assert.equal(l.indexOf('Retry Windows components'), l.indexOf('Program and Windows settings…') + 1);
    assert.equal(l.indexOf('Wine tools'), l.indexOf('Retry Windows components') + 1);
  }
  const console = labels(gameMenuItems(game({ system: 'snes' }), actions, { baseFailed: true }));
  assert.ok(!console.includes('Retry Windows components'));
});

test('the item is disabled while a game is set up or runs, and calls the action once', () => {
  const find = (items) => items.find((i) => i.label === 'Retry Windows components');
  assert.equal(find(gameMenuItems(game(), actions, { baseFailed: true, busy: true })).disabled, true);
  const item = find(gameMenuItems(game(), actions, { baseFailed: true }));
  assert.equal(!!item.disabled, false);
  assert.equal(item.danger, undefined);
  assert.equal(item.hint, undefined);
  calls.length = 0;
  item.action();
  assert.deepEqual(calls, [['pcRetryBase', game()]]);
});

// render: the card
async function draw(state) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const { app } = await vite.ssrLoadModule('/src/lib/store.svelte.js');
    const Banner = (await vite.ssrLoadModule('/src/components/DownloadBanner.svelte')).default;
    Object.assign(app, { preparing: null, downloading: null, baseNotice: null, retrying: false }, state);
    return render(Banner, { props: {} }).body;
  } finally {
    await vite.close();
  }
}
const text = (h) => h.replace(/<!--[\s\S]*?-->/g, '').replace(/<[^>]+>/g, '|').replace(/\|+/g, '|');

// VW-BR-20, 21
test('the footnote never talks about later starts; the retry has its own (S3, S4)', async () => {
  const normal = await draw({ preparing: 'Installing corefonts (winetricks)' });
  assert.match(normal, new RegExp(`class="[^"]*note[^"]*"[^>]*>${S.s3.replace('.', '\\.')}<`));
  assert.doesNotMatch(text(normal), /at once|after that/);
  const again = await draw({ preparing: 'Installing corefonts (winetricks)', retrying: true });
  assert.match(again, new RegExp(`class="[^"]*note[^"]*"[^>]*>${S.s4.replace('.', '\\.')}<`));
  assert.doesNotMatch(text(again), /at once|after that/);
});

// VW-BR-9, 15, 18, 28
test('the notice: title, one reason, how-to, nothing else; status role, dismiss button', async () => {
  const cases = { 'tool-download': S.download, 'tool-checksum': S.checksum, timeout: S.timeout, component: S.component };
  for (const [reason, line] of Object.entries(cases)) {
    const html = await draw({ baseNotice: { reason } });
    const t = text(html);
    assert.ok(t.includes(S.title), t);
    assert.ok(t.includes(line), t);
    assert.ok(t.includes(S.howto.replace(/"/g, '"')) || t.includes(S.howto.replace(/'/g, '&#39;')), t);
    assert.doesNotMatch(t, /cabextract|sha|[0-9a-f]{64}|going on without it|\//i);
    assert.match(html, /role="status"/);
    assert.match(html, /aria-live="polite"/);
    assert.doesNotMatch(html, /role="alert"|aria-modal/);
    assert.match(html, /aria-label="Dismiss"/);
    assert.match(html, /<svg/, 'the triangle is beside the title');
    assert.doesNotMatch(html, /progressbar/);
  }
  const unknown = await draw({ baseNotice: { reason: 'mystery' } });
  assert.ok(text(unknown).includes(S.component));
  const linux = text(await draw({ baseNotice: { reason: reasonKey(['verb']) } }));
  assert.doesNotMatch(linux, /downloaded|helper tool|safety check/);
});

test('no notice without a recorded one, and the setup card wins while a setup runs', async () => {
  assert.doesNotMatch(text(await draw({})), /Some Windows components/);
  const both = text(await draw({ preparing: 'Installing fonts', baseNotice: { reason: 'component' } }));
  assert.doesNotMatch(both, /Some Windows components/);
});
