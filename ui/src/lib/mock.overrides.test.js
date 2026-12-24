// DEF-GAME-SETTINGS: the sample data applies every setting a system or a game can override, as the backend does
// (crates/settings/src/scoped.rs), so each switch can be tried in a browser.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mock } from './mock.js';
import { OVERRIDABLE_FIELDS } from './settingsTabs.js';

const scopes = {
  game: { get: () => mock.get_game_override({ path: '/r/a.sfc' }), other: () => mock.get_game_override({ path: '/r/b.sfc' }), set: (overrides) => mock.set_game_override({ path: '/r/a.sfc', overrides }) },
  system: { get: () => mock.get_scoped_settings({ system: 'snes' }), other: () => mock.get_scoped_settings({ system: 'gba' }), set: (overrides) => mock.set_system_override({ system: 'snes', overrides }) },
};

for (const [name, s] of Object.entries(scopes)) {
  test(`every setting of one ${name} can be changed, stays, and can be inherited again`, async () => {
    const start = await s.get();
    assert.deepEqual(Object.keys(start.overridden).sort(), [...OVERRIDABLE_FIELDS].sort());
    for (const f of OVERRIDABLE_FIELDS) {
      const was = start.effective[f];
      const value = typeof was === 'boolean' ? !was : was + 1;
      await s.set({ ...start.overridden, [f]: value });
      const now = await s.get();
      assert.equal(now.effective[f], value, `${f} applies`);
      assert.equal(now.inherited[f], was, `${f} still says what it would inherit`);
      assert.deepEqual(Object.keys(now.overridden).filter((k) => now.overridden[k] != null), [f], `only ${f} is customised`);
      assert.equal((await s.other()).effective[f], was, `${f} of another ${name} is untouched`);
      await s.set({ ...now.overridden, [f]: null });
      assert.deepEqual(await s.get(), start, `${f} is inherited again`);
    }
  });
}
