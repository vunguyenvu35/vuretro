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

// WIZ-ARCHIVE 5a (T01..T04, REQ-WIZA-01..03): archives are offered only behind `archive_formats`. With
// it off the chooser and the sentence are the old ones; with it on the sentence names zip, 7z, rar and
// unpacking, the button is "Choose a file…", and the old "Add games" pointer is gone.
test('the picker keeps exe, msi and iso without archive_formats, and the Requirements step has the archive words behind it', async () => {
  const { readFile } = await import('node:fs/promises');
  const api = await readFile(new URL('./api.js', import.meta.url), 'utf8');
  const pick = api.match(/async pickInstaller\([^)]*\)[\s\S]*?\n  \},/)[0];
  assert.match(pick, /pickerOptions\(/);
  const { pickerOptions } = await import('./pcarchive.js');
  assert.deepEqual(pickerOptions([]).extensions, ['exe', 'msi', 'iso']);
  const wizard = await readFile(new URL('../components/PcWizard.svelte', import.meta.url), 'utf8');
  const step = text(wizard.match(/step === 'requirements'[\s\S]*?step === 'destination'/)[0]);
  assert.match(step, /\.zip\s*, \.7z\s*or \.rar/);
  assert.match(step, /unpacks an archive first/);
  assert.match(step, /Choose a file/);
  assert.match(step, /Add games/, 'the old sentence stays for a build with archives switched off');
  assert.match(wizard, /archive_formats|archiveFormats/);
  const t03 = text(wizard.match(/<p>Choose the game\u2019s installer[\s\S]*?<\/p>/)[0]);
  assert.match(t03, /Choose the game\u2019s installer .*an archive/);
  assert.match(t03, /A big game needs free disk space of about its unpacked size/);
  assert.doesNotMatch(t03, /Add games in the library|minute/);
});

// WIZ-ARCHIVE 5a round 2: rulings R6, R7, R9 and DEF-WIZA5A-03, read from the source of the component
// (the real page is not drawn at these steps by the server-side test).
test('round 2: no "Archive chosen" line, an install failure of the archive path is a notice block, focus rules, scoped ring', async () => {
  const { readFile } = await import('node:fs/promises');
  const wizard = await readFile(new URL('../components/PcWizard.svelte', import.meta.url), 'utf8');
  assert.doesNotMatch(wizard, /Archive chosen\. Unpacked and looked at/);
  assert.match(wizard, /archiveError/);
  assert.match(wizard, /class="notice error" role="alert"[\s\S]{0,200}archiveError/);
  assert.match(wizard, /class="notice info" role="status"/);
  assert.match(wizard, /class="card working-card"[^>]*tabindex="-1"/);
  assert.doesNotMatch(wizard, /(^|\n)\s*button:focus-visible/);
  assert.match(wizard, /\.btn\.ring:focus-visible/);
  assert.doesNotMatch(wizard, /reason/, 'R3: no system reason line anywhere in the page');
});

// WIZ-ARCHIVE 5b: the note of T18 and T43 comes from lib/pcarchive.js, and the focus goes to the file button
// after "None of these" as after a cancel (R9). Read from the source, like the test above.
test('5b: one info note for a cancel and for "None of these", and the file button has the focus after both', async () => {
  const { readFile } = await import('node:fs/promises');
  const wizard = await readFile(new URL('../components/PcWizard.svelte', import.meta.url), 'utf8');
  assert.match(wizard, /infoNote\(arc\)/);
  assert.match(wizard, /class="notice info" role="status">\{note\}</);
  const focus = wizard.match(/\n[^\n]*fileBtn\?\.focus\(\)/)[0];
  for (const phase of ['failed', 'cancelled', 'declined']) assert.ok(focus.includes(`'${phase}'`), phase);
});

// WIZ-ARCHIVE 5b-1b: the wiring of the question, read from the source; what it does on a page is checked by the
// scenario library:archive-ask of scripts/ui-shots.mjs.
test('5b: the question is a radio list that Next and Enter answer; it is shut while an answer is on its way, and Cancel is not', async () => {
  const { readFile } = await import('node:fs/promises');
  const wizard = await readFile(new URL('../components/PcWizard.svelte', import.meta.url), 'utf8');
  const list = wizard.match(/<fieldset class="ask"[\s\S]*?<\/fieldset>/)[0];
  assert.match(list, /<legend>\{ask\.legend\}/);
  assert.match(wizard, /<\/fieldset>\s*<div class="row"><button[^\n]*>Choose another file/, 'the other button stands under the list (VW28b)');
  assert.match(list, /type="radio"/);
  assert.match(list, /disabled=\{ask\.locked\}/);
  assert.match(wizard, /if \(e\.key !== 'Escape'\) e\.stopPropagation\(\)/, 'the library behind takes Down out of every field (found by library:archive-ask)');
  assert.match(wizard, /canGoNext\(w, \{ asking: arc\.phase === 'asking' \}\)/);
  const button = (label) => wizard.match(new RegExp(`<button[^\\n]*>${label}`))[0];
  assert.match(button('Back'), /disabled=\{shut/);
  assert.match(button("\\{w\\.step === 'install' \\? 'Summary'"), /disabled=\{shut/);
  assert.match(button('Choose another file'), /disabled=\{shut/);
  assert.doesNotMatch(button('\\{busy \\? card'), /shut|resolving/, 'Cancel stays on');
  assert.doesNotMatch(wizard, /await releaseArchive|discardPcArchive/, 'leaving waits for nothing, and only lib/archiveFlow.js discards');
});

test('5b: the page can answer, and the preview answers too', async () => {
  const { readFile } = await import('node:fs/promises');
  const api = await readFile(new URL('./api.js', import.meta.url), 'utf8');
  assert.match(api, /resolvePcArchive: \(job, choice\) => call\('resolve_pc_archive', \{ job, choice \}\)/);
  const { mock } = await import('./mock.js');
  assert.equal((await mock.resolve_pc_archive({ job: 'j', choice: 'a/Setup.exe' })).kind, 'installer');
});

// D-1: while Svelte takes a component down, its state reads as it was before the last change. A discard in `cancel`
// and one at the unmount are then two for one job, so only the unmount does it (counted by library:archive-ask).
test('5b: the unmount of the wizard gives the archive up, and leaving does nothing but close', async () => {
  const { readFile } = await import('node:fs/promises');
  const wizard = await readFile(new URL('../components/PcWizard.svelte', import.meta.url), 'utf8');
  const teardown = wizard.match(/onMount\(\(\) => \{[\s\S]*?\n    return \(\) => \{([\s\S]*?)\n    \};/)[1];
  assert.match(teardown, /^\s*releaseArchive\(\);/m);
  const cancel = wizard.match(/async function cancel\(\) \{([\s\S]*?)\n  \}/)[1];
  assert.match(cancel, /closePcWizard\(\)/);
  assert.doesNotMatch(cancel, /release/i);
});

test('5b: with a box over the wizard nothing in it can be reached, and the focus moves only when the box has gone', async () => {
  const { readFile } = await import('node:fs/promises');
  const wizard = await readFile(new URL('../components/PcWizard.svelte', import.meta.url), 'utf8');
  assert.match(wizard, /<div class="scrim" role="presentation" inert=\{dlg\.open\}>/);
  assert.match(wizard, /const phase = stage;\s*if \(dlg\.open \|\|/);
});
