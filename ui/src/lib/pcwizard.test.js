import test from 'node:test';
import assert from 'node:assert/strict';
import {
  newWizard, stepsOf, nextStep, prevStep, canGoNext, canGoBack, nameValid,
  profileFrom, applyProfile, mergeProfile, installerText, sizeValid, sizeOf, normalizeOptions, installWaitText,
} from './pcwizard.js';

test('the agreement is a step until the person has agreed once', () => {
  assert.deepEqual(stepsOf(newWizard()).slice(0, 3), ['intro', 'agreement', 'advanced']);
  assert.ok(!stepsOf(newWizard({ agreed: true })).includes('agreement'));
});

test('the steps go forward and back and end at both ends', () => {
  const w = newWizard();
  assert.equal(prevStep(w), null);
  assert.equal(nextStep(w), 'agreement');
  w.step = 'summary';
  assert.equal(nextStep(w), null);
  assert.equal(prevStep(w), 'install');
});

test('the person cannot go on without agreeing, an installer and a name', () => {
  const w = newWizard();
  w.step = 'agreement';
  assert.equal(canGoNext(w).ok, false);
  w.accepted = true;
  assert.equal(canGoNext(w).ok, true);

  w.step = 'requirements';
  assert.match(canGoNext(w).why, /installer/);
  w.installer = { file: '/x/setup.exe', name: 'Game', kind: 'inno', silent: true, size: 1 };
  assert.equal(canGoNext(w).ok, true);

  w.step = 'destination';
  assert.equal(canGoNext(w).ok, false);
  w.name = '  Game  ';
  assert.equal(canGoNext(w).ok, true);
});

test('an open question about an archive opens the gate of Requirements, and only that one (WIZ-ARCHIVE 5b)', () => {
  const w = newWizard();
  w.step = 'requirements';
  assert.equal(canGoNext(w, { asking: true }).ok, true, 'a row is always chosen, so Next can answer');
  assert.equal(canGoNext(w, { asking: false }).ok, false);
  for (const step of ['agreement', 'destination', 'install']) {
    w.step = step;
    assert.equal(canGoNext(w, { asking: true }).ok, false, step);
  }
});

test('the install step is done only when the game is installed, and Back is shut while it runs', () => {
  const w = newWizard();
  w.step = 'install';
  w.running = true;
  assert.equal(canGoNext(w).ok, false);
  assert.equal(canGoBack(w), false);
  w.running = false;
  w.error = 'it failed';
  assert.equal(canGoNext(w).why, 'it failed');
  assert.equal(canGoBack(w), true, 'after a failure the person can go back and change something');
  w.error = '';
  w.result = { entry: '/roms/pc/Game.pcgame' };
  assert.equal(canGoNext(w).ok, true);
  assert.equal(canGoBack(w), false, 'installed: going back and on would install it twice');
  w.step = 'summary';
  assert.equal(canGoBack(w), false, 'the game is installed: there is no going back to install it again');
});

test('a name needs something in it', () => {
  assert.ok(nameValid('Game'));
  assert.ok(!nameValid('   '));
  assert.ok(!nameValid(''));
  assert.ok(!nameValid(null));
  assert.ok(!nameValid('x'.repeat(121)));
  assert.ok(!nameValid('a\u0000b'));
});

test('the choices make a profile that leaves what was not chosen to the app', () => {
  const w = newWizard();
  w.name = ' Yu-Gi-Oh! ';
  w.windows = 'winxp';
  w.dependencies = ['openal'];
  const p = profileFrom(w);
  assert.equal(p.name, 'Yu-Gi-Oh!');
  assert.equal(p.windows, 'winxp');
  assert.equal(p.window, null);
  assert.equal(p.renderer, null);
  assert.equal(p.engine, null);
  assert.equal(p.host_access, false, 'the files of the person are not shared unless they say so');
  assert.deepEqual(p.dependencies, ['openal']);
  w.dependencies.push('x');
  assert.deepEqual(p.dependencies, ['openal'], 'a copy, not the list of the wizard');
});

test('what the person says the file is goes in the profile of an install, and not in other profiles', () => {
  const w = newWizard();
  assert.equal(profileFrom(w).preinstalled, null, 'no file chosen: nothing to say about it');
  w.installer = { file: '/x/Game.exe', name: 'Game', kind: 'unknown', silent: false, size: 1, preinstalled: true };
  w.preinstalled = true;
  assert.equal(profileFrom(w).preinstalled, true, 'a game that is there already');
  w.preinstalled = false;
  assert.equal(profileFrom(w).preinstalled, false, 'an installer');
  w.mode = 'settings';
  assert.equal(profileFrom(w).preinstalled, null, 'the settings of a game that is installed have no file');
});

test('a kept profile fills the wizard and the choices go back over it without losing the rest', () => {
  const kept = {
    name: 'Game', windows: 'win98', window: 'frame', renderer: null, dependencies: ['openal'],
    overrides: ['quartz=n,b'], env: { WINEMSYNC: '1' }, engine: 'e1', host_access: true,
    installer: { file: '/x/setup.exe', kind: 'inno' }, program: 'C:\\g\\g.exe', notes: 'n',
  };
  const w = applyProfile(newWizard(), kept);
  assert.equal(w.windows, 'win98');
  assert.equal(w.hostAccess, true);
  w.windows = 'winxp';
  const merged = mergeProfile(kept, w);
  assert.equal(merged.windows, 'winxp');
  assert.deepEqual(merged.overrides, ['quartz=n,b']);
  assert.equal(merged.program, 'C:\\g\\g.exe');
  w.program = 'C:\\g\\other.exe';
  assert.equal(mergeProfile(kept, w).program, 'C:\\g\\other.exe', 'the program the person chose goes over the kept one');
  assert.equal(merged.installer.kind, 'inno');
  assert.equal(applyProfile(newWizard(), null).name, '');
});

test('a wizard for the settings of a game has one step', () => {
  const w = newWizard();
  w.mode = 'settings';
  w.step = 'advanced';
  assert.deepEqual(stepsOf(w), ['advanced']);
  assert.equal(nextStep(w), null);
  assert.equal(prevStep(w), null);
});

test('the kind of installer is told in words', () => {
  assert.match(installerText({ kind: 'inno', silent: true }), /Inno Setup.*without questions/);
  assert.match(installerText({ kind: 'unknown', silent: false }), /own window/);
  assert.equal(installerText(null), '');
});

test('Back works on every step before the install, from the second one on', () => {
  const w = newWizard();
  for (const step of ['agreement', 'advanced', 'requirements', 'destination']) {
    w.step = step;
    assert.equal(canGoBack(w), true, step);
  }
  w.step = 'intro';
  assert.equal(canGoBack(w), false, 'nothing before the first step');
  const agreed = newWizard({ agreed: true });
  agreed.step = 'advanced';
  assert.equal(prevStep(agreed), 'intro', 'the Agreement is skipped once it was given');
});

test('a window size is a preset, a size typed in range, or left to the game', () => {
  const w = newWizard();
  assert.equal(sizeOf(w), '', 'nothing chosen');
  w.size = '1024x768';
  assert.equal(sizeOf(w), '1024x768');
  w.size = 'custom';
  w.sizeW = '1366';
  w.sizeH = '768';
  assert.equal(sizeOf(w), '1366x768');
  assert.equal(profileFrom(w).size, '1366x768');
  for (const [a, b] of [['', '768'], ['319', '768'], ['7681', '768'], ['12ab', '768'], ['1024', '-5'], ['10.5', '768']]) {
    w.sizeW = a;
    w.sizeH = b;
    assert.equal(sizeValid(w), false, `${a}x${b}`);
    assert.equal(sizeOf(w), '');
  }
  w.step = 'advanced';
  assert.equal(canGoNext(w).ok, false, 'a size that cannot be used stops the Advanced step');
  assert.match(canGoNext(w).why, /320/);
  w.sizeW = '800';
  w.sizeH = '600';
  assert.equal(canGoNext(w).ok, true);
});

test('keeping the proportions is the default and only the opposite is written', () => {
  const w = newWizard();
  assert.equal(profileFrom(w).keep_aspect, null);
  assert.equal(profileFrom(w).scaling, null);
  w.keepAspect = false;
  w.scaling = 'basic';
  assert.equal(profileFrom(w).keep_aspect, false);
  assert.equal(profileFrom(w).scaling, 'basic');
});

test('a kept size fills the wizard: a preset as it is, another one in the two boxes', () => {
  const presets = ['640x480', '800x600'];
  const a = applyProfile(newWizard(), { size: '800x600', keep_aspect: false, scaling: 'smooth' }, presets);
  assert.equal(a.size, '800x600');
  assert.equal(a.keepAspect, false);
  assert.equal(a.scaling, 'smooth');
  const b = applyProfile(newWizard(), { size: '1366x768' }, presets);
  assert.deepEqual([b.size, b.sizeW, b.sizeH], ['custom', '1366', '768']);
  assert.equal(sizeOf(b), '1366x768');
  const c = applyProfile(newWizard(), {}, presets);
  assert.deepEqual([c.size, c.keepAspect], ['', true]);
  // merging over a kept profile: the person's choice of "the game's own" takes the size away
  const kept = { size: '800x600', name: 'g' };
  const w = applyProfile(newWizard(), kept, presets);
  w.size = '';
  assert.equal(mergeProfile(kept, w).size, null);
});

test('the lists of choices are all there even when the backend sent only some of them', () => {
  const old = normalizeOptions({ windows: [['winxp', 'Windows XP']], window_modes: ['frame'], renderers: ['dxvk'], dependencies: [] });
  assert.deepEqual(old.sizes, [], 'a backend that does not know the sizes: an empty list, not a crash');
  assert.deepEqual(old.scalings, []);
  assert.equal(old.windows.length, 1);
  for (const bad of [null, undefined, {}, { sizes: 'x' }]) {
    const o = normalizeOptions(bad);
    assert.ok(Object.values(o).every(Array.isArray), JSON.stringify(bad));
  }
});

// REQ-WIZA-21 (T70, T71): the Install step promises no minutes; a big game is called a long wait.
test('the Install step text says a long time for a big game and promises no minutes', () => {
  const short = installWaitText(false);
  const long = installWaitText(true);
  assert.equal(
    short,
    'This can take a while, and the window can look still for a while: the installer works in the background. Do not close the app.',
  );
  assert.equal(
    long,
    'This can take a long time for a big game. Do not close the app. You can cancel. The installer works in the background, so the window can look still.',
  );
  assert.equal(installWaitText(undefined), short);
  assert.match(long, /long time/);
  assert.match(long, /cancel/i);
  assert.doesNotMatch(short, /long time/);
  for (const t of [short, long]) assert.doesNotMatch(t, /minute/i);
});

test('the wizard component uses that text and not the old promise of a few minutes', async () => {
  const { readFile } = await import('node:fs/promises');
  const src = await readFile(new URL('../components/PcWizard.svelte', import.meta.url), 'utf8');
  assert.doesNotMatch(src, /This takes a few minutes/);
  assert.match(src, /installWaitText\(/);
});

test('archive_formats is kept by normalizeOptions, and is empty when the backend sends none', () => {
  assert.deepEqual(normalizeOptions({ archive_formats: ['zip', '7z'] }).archive_formats, ['zip', '7z']);
  assert.deepEqual(normalizeOptions(null).archive_formats, []);
  assert.deepEqual(normalizeOptions({ archive_formats: 'zip' }).archive_formats, []);
});

test('a new wizard has no archive error (the notice block of an archive install failure, R6)', () => {
  assert.equal(newWizard().archiveError, null);
});
