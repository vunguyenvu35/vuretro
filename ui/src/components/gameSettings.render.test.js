// DEF-015: "Settings for this game" in the Library details panel; DEF-018, DEF-019: "Applies to" on Settings and Controls,
// and no key bindings, macros or cheats in the details of a Windows game (docs/03-design/SET-13/screen-spec.md, section 9).
// Library is drawn on the server side of Vite (no DOM), so the rows themselves, which wait for the loaded values, and the
// measures are checked on a render of the real page.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'vite';

const system = (id, more = {}) => ({ id, name: id, core: 'x', core_choices: [], extensions: [], bios: [], ...more });
const game = (sys, path, more = {}) => ({ system: sys, title: `Title of ${path}`, original_title: path, path, size: 1, last_played: 0, play_secs: 0, favorite: false, blocked: null, imported: true, added: 0, tags: [], ...more });
const overview = {
  systems: [system('snes'), system('neogeo', { coin_op: true }), system('windows')],
  games: [game('snes', '/r/a.sfc'), game('neogeo', '/r/b.zip'), game('windows', '/r/c.zip'), game('windows', 'steam:1', { source: 'steam', imported: false })],
};

async function panels(paths) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const { app } = await vite.ssrLoadModule('/src/lib/store.svelte.js');
    const Library = (await vite.ssrLoadModule('/src/components/Library.svelte')).default;
    app.overview = overview;
    return paths.map((p) => {
      app.selected = p;
      const html = render(Library, { props: {} }).body;
      return html.slice(html.indexOf('<aside class="detail'));
    });
  } finally {
    await vite.close();
  }
}

const count = (html, s) => html.split(s).length - 1;

test('T-GSET-12 / T-GSET-13 / T-GSET-13a: a console game has the closed section once; a Windows game and a Steam game have none', async () => {
  const [snes, neogeo, windows, steam] = await panels(overview.games.map((g) => g.path));
  for (const html of [snes, neogeo, windows, steam]) assert.match(html, /^<aside class="detail/, 'the panel is drawn');
  for (const html of [snes, neogeo]) {
    assert.equal(count(html, 'Settings for this game'), 1);
    assert.match(html, /<details class="gset[^"]*"(?![^>]*\bopen\b)[^>]*>/);
  }
  for (const html of [windows, steam]) {
    assert.equal(count(html, 'Settings for this game'), 0);
    assert.equal(count(html, 'class="gset'), 0);
  }
});

test('T-CWN-10 / T-CWN-11 / T-CWN-13 / T-CWN-21: key bindings, macros and cheats are in the details of a console game once, and not in those of a Windows or Steam game', async () => {
  const [snes, neogeo, windows, steam] = await panels(overview.games.map((g) => g.path));
  for (const s of ['Key bindings for this game…', '>Macros</div>', 'Macros for this game…', '>Cheats']) {
    for (const html of [snes, neogeo]) assert.equal(count(html, s), 1, s);
    for (const html of [windows, steam]) assert.equal(count(html, s), 0, s);
  }
});

test('T-SCP-4 / T-SCP-5 / T-SCP-11 / T-CWN-3 / T-CWN-24 / T-CWN-26 / T-GONE-1 / T-GONE-2: with a Windows choice, or a game that is gone, Settings and Controls read "All games", without a note, and leave the choice alone', async () => {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const { app } = await vite.ssrLoadModule('/src/lib/store.svelte.js');
    const Settings = (await vite.ssrLoadModule('/src/components/Settings.svelte')).default;
    const Controls = (await vite.ssrLoadModule('/src/components/Controls.svelte')).default;
    app.overview = overview;
    const choice = (C) => render(C, { props: {} }).body.match(/aria-label="Settings apply to"[^>]*>[\s\S]*?<span class="val[^>]*>([^<]*)</)?.[1];
    const note = () => render(Controls, { props: {} }).body.includes('class="scopenote');
    const NOTE = 'Windows games use the controls set inside the game.';
    const hint = () => render(Controls, { props: {} }).body.match(/<span class="hint[^>]*>([^<]*)</)?.[1];
    for (const scope of ['', 'windows', 'game:steam:1', 'game:/r/gone.sfc']) {
      app.scope = scope;
      assert.equal(hint(), `Each system can have its own buttons: a NES pad and a PlayStation pad are not alike. ${NOTE}`, `T-CWN-24, "${scope}"`);
      for (const tab of ['display', 'gameplay', 'sound']) {
        app.settingsTab = tab;
        assert.equal(count(render(Settings, { props: {} }).body, NOTE), 0, 'T-CWN-26: never on Settings');
      }
    }
    for (const scope of ['snes', 'game:/r/a.sfc']) {
      app.scope = scope;
      assert.equal(hint(), 'Each system can have its own buttons: a NES pad and a PlayStation pad are not alike.', scope);
    }
    for (const tab of ['display', 'gameplay', 'sound']) {
      app.settingsTab = tab;
      // the editor of one system or game says "Loading…" until its values are there, which is all the time here
      const scoped = () => render(Settings, { props: {} }).body.includes('Loading…');
      for (const scope of ['windows', 'game:/r/c.zip', 'game:steam:1', 'game:/r/gone.sfc', 'game:steam:404']) {
        app.scope = scope;
        assert.equal(choice(Settings), 'All games', `${tab}, ${scope}`);
        assert.equal(scoped(), false, `the rows are those of All games too, ${tab}, ${scope}`);
        assert.equal(choice(Controls), 'All games', scope);
        assert.equal(note(), false, `no note on Controls, ${scope}`);
        assert.equal(app.scope, scope, 'opening a page does not change the choice');
      }
      for (const [scope, label] of [['snes', 'snes'], ['game:/r/a.sfc', 'Title of /r/a.sfc']]) {
        app.scope = scope;
        assert.equal(choice(Settings), label);
        assert.equal(scoped(), true, `the rows are those of ${label}`);
        assert.equal(choice(Controls), label);
        assert.equal(note(), true, 'T-CWN-6: a console choice keeps its note');
      }
    }
  } finally {
    await vite.close();
  }
});
