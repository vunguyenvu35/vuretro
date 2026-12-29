// WIZ-ARCHIVE 3b-D: About says which action failed, drawn on the server side of Vite (no DOM) with the mock backend.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'vite';

const UNPACKING = 'An archive is still being unpacked. Install the update when it is done.';
const fails = (text) => async () => {
  throw text;
};

test('About names the action that failed, whatever the error says, and offers the check again', async () => {
  const vite = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const { mock } = await vite.ssrLoadModule('/src/lib/mock.js');
    const { update, checkForUpdate, installUpdate } = await vite.ssrLoadModule('/src/lib/update.svelte.js');
    const About = (await vite.ssrLoadModule('/src/components/AboutDialog.svelte')).default;
    const draw = () => render(About, { props: {} }).body;
    const checkButton = /<button(?![^>]*disabled)[^>]*>Check for updates<\/button>/;
    const found = async () => ({ version: '9.9.9', notes: '' });

    mock.check_update = fails('no network');
    await checkForUpdate();
    assert.match(draw(), /Could not check: no network/);
    assert.match(draw(), checkButton);

    // the same text for both actions: only the action decides the words before it
    for (const error of [UNPACKING, 'no network']) {
      mock.check_update = found;
      await checkForUpdate();
      assert.equal(update.status, 'available', 'the check can be made again after a failure');
      mock.install_update = fails(error);
      await installUpdate();
      assert.ok(draw().includes(`Could not install: ${error}`), draw());
      assert.doesNotMatch(draw(), /Could not check/);
      assert.match(draw(), checkButton);
    }

    // a check that fails after a failed install is a failed check again
    mock.check_update = fails('no network');
    await checkForUpdate();
    assert.match(draw(), /Could not check: no network/);
    assert.doesNotMatch(draw(), /Could not install/);
  } finally {
    await vite.close();
  }
});
