// Draws the screens of the wizard on the server side of Vite, with the state they start in. A
// build does not catch what only fails when a screen is drawn (a list that is not there yet...),
// and a screen that fails to draw is a dialog that does not open.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'vite';

const text = (html) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();

async function draw(configs) {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    // Svelte is loaded through Vite too: the component and `render` must be the same copy of it
    const { render } = await vite.ssrLoadModule('svelte/server');
    const store = await vite.ssrLoadModule('/src/lib/store.svelte.js');
    const Wizard = (await vite.ssrLoadModule('/src/components/PcWizard.svelte')).default;
    return configs.map((cfg) => {
      store.app.pcWizard = cfg;
      return { cfg, html: render(Wizard, { props: {} }).body };
    });
  } finally {
    await vite.close();
  }
}

test('the wizard and the settings of a game draw before anything has been loaded from the backend', async () => {
  const [install, settings] = await draw([
    { mode: 'install' },
    { mode: 'settings', game: { path: '/roms/pc/Game.pcgame', title: 'Game' } },
  ]);
  assert.match(text(install.html), /Add a Windows game/);
  assert.match(text(install.html), /Introduction/);
  // the settings open on the Advanced step, with the choices that make a window the right size
  const t = text(settings.html);
  assert.match(t, /Game settings/);
  assert.match(t, /Program that Play starts/);
  assert.match(t, /Window size/);
  assert.match(t, /Keep the proportions/);
});
