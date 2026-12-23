// DEF-RESHOOT-01: the mock backend draws the documentation pictures, so its system cards must say what the registry
// (crates/core/data/systems.json) and the backend (SystemView in crates/core/src/model.rs) say.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const REGISTRY = JSON.parse(readFileSync(new URL('../../../crates/core/data/systems.json', import.meta.url), 'utf8'));
const registry = new Map((Array.isArray(REGISTRY) ? REGISTRY : REGISTRY.systems).map((s) => [s.id, s]));

/** The mock as a page with this `#hash` gets it (it reads the address once, when it is loaded). */
async function mockAt(hash = '') {
  globalThis.location = { hash };
  try {
    return (await import(`./mock.js?at=${encodeURIComponent(hash)}`)).mock;
  } finally {
    delete globalThis.location;
  }
}
const overview = async (hash) => (await mockAt(hash)).get_overview();

for (const hash of ['', '#home', '#home,noise', '#library,nobios', '#home,empty']) {
  test(`the system cards match the registry (${hash || 'no hash'})`, async () => {
    const { systems } = await overview(hash);
    assert.ok(systems.length >= 6);
    for (const s of systems) {
      const r = registry.get(s.id);
      assert.ok(r, `${s.id} is in the registry`);
      const cores = [r.core, ...(r.alt_cores ?? [])];
      assert.equal(s.name, r.name);
      assert.equal(s.core, r.core, `${s.id}: core`);
      assert.deepEqual(s.core_choices.map((c) => c.name), cores, `${s.id}: core choices`);
      assert.equal(s.core_choices[0].installed, s.core_installed, `${s.id}: the chosen core is installed or not, once`);
      assert.deepEqual(s.extensions, r.extensions, `${s.id}: files`);
      assert.deepEqual(s.bios.map((b) => [b.system, b.file, b.required, b.note]), (r.bios ?? []).map((b) => [s.id, b.file, !!b.required, b.note]), `${s.id}: BIOS files`);
      assert.equal(s.bios_ready, s.bios.every((b) => !b.required || b.state === 'ok'), `${s.id}: bios_ready follows the required files (bios_ready in model.rs)`);
      assert.equal(s.hardware, !!r.hardware, `${s.id}: hardware`);
      assert.equal(s.coin_op, !!r.coin_op, `${s.id}: coin_op`);
      assert.equal(s.renderer_ready, !r.hardware, `${s.id}: renderer_ready`);
    }
  });
}

test('a game is blocked for the reason its system gives, and only then', async () => {
  for (const hash of ['', '#home', '#library,nobios', '#home,nobios']) {
    const { systems, games } = await overview(hash);
    for (const g of games) assert.equal(g.blocked, systems.find((s) => s.id === g.system).bios_ready ? null : 'BIOS missing', `${hash}: ${g.title}`);
  }
  assert.ok((await overview('')).games.every((g) => g.blocked === null));
});

test('"#nobios" is the BIOS missing example: Neo Geo, whose BIOS is required', async () => {
  const { systems } = await overview('#library,nobios');
  assert.deepEqual(systems.filter((s) => !s.bios_ready).map((s) => s.id), ['neogeo']);
});

test('the mock uses made-up game names (UI.md); the Road Rash installer is a feature of the app, not a sample game', async () => {
  const source = readFileSync(new URL('./mock.js', import.meta.url), 'utf8').replaceAll('install_road_rash', '');
  assert.doesNotMatch(source, /mega ?man|portal ?2|half-?life|nfs|road.?rash|blaz ?blue|bbcf/i);
  // the archives of the wizard ("#archive=")
  assert.doesNotMatch(readFileSync(new URL('./pcarchive.fixtures.js', import.meta.url), 'utf8'), /blaz ?blue|bbcf/i);
  const wizard = await mockAt('#library,archive');
  assert.equal(await wizard.pick_installer_file(), '/Downloads/Sample Arena Tournament.zip');
  assert.equal((await wizard.inspect_pc_archive({ file: 'x.zip' })).name, 'Sample Arena Tournament');
  const titles = (await overview('')).games.map((g) => g.title);
  assert.ok(titles.includes('Sample Runner'));
  const { MOCK_STEAM_GAMES, MOCK_QUICK_EXITS } = await import('./mock.js');
  assert.deepEqual(MOCK_STEAM_GAMES.map((g) => [g.title, g.original_title]), [['Sample Puzzle Lab', 'Sample Puzzle Lab'], ['Sample Outpost', 'Sample Outpost']]);
  assert.equal(MOCK_QUICK_EXITS.onlinefix.game, '/roms/pc/Sample Runner.zip');
  const long = await overview('#library,quickexit=long');
  assert.equal(long.games.find((g) => g.path === '/roms/pc/Sample Runner.zip').title.length, 95, 'the long title of the quick-exit card stays 95 characters');
  const { items } = await (await mockAt('')).storage_report();
  assert.deepEqual(items.map((i) => i.label), ['sample-tycoon', 'sample-runner', 'Engine copies (made again when a game needs them)', 'sample-rally']);
});
