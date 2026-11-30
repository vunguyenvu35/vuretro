import test from 'node:test';
import assert from 'node:assert/strict';
import {
  newWizard, stepsOf, nextStep, prevStep, canGoNext, canGoBack, nameValid,
  profileFrom, applyProfile, mergeProfile, installerText,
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
