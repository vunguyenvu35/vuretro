import test from 'node:test';
import assert from 'node:assert/strict';
import {
  archiveExt, routeFor, pickerOptions, newArchive, archiveReducer, isBusy, cancelAction,
  workingView, progressText, barFraction, resultView, tightView, nextLabel, issueText, archiveInstall,
  summaryLine, sizeText, gbText, askView, infoNote, NONE_OF_THESE, heldJob,
} from './pcarchive.js';
import {
  PLAN_BIG, PLAN_SMALL, PLAN_RAR, PLAN_TIGHT, PLAN_ASSUMED, PLAN_MOVED, OUT_GAME, OUT_INSTALLER, OUT_DISC, OUT_ASK,
  PROGRESS_HALF, PROGRESS_NO_BYTES, ISSUES,
} from './pcarchive.fixtures.js';

const run = (...events) => events.reduce((s, e) => archiveReducer(s, e), newArchive());
const working = (plan = PLAN_BIG) => run({ type: 'pick', file: plan.file }, { type: 'planned', plan, seq: 1 });
const placed = (outcome, plan = PLAN_BIG) => archiveReducer(working(plan), { type: 'outcome', outcome, seq: 1 });

// ---- REQ-WIZA-01/03: the picker and the route ---------------------------------------------------

test('an archive is routed by its extension, only when the build offers the format (REQ-WIZA-03)', () => {
  assert.equal(archiveExt('/a/B.ZIP'), 'zip');
  assert.equal(archiveExt('C:\\x\\y.7z'), '7z');
  assert.equal(archiveExt('/a/setup.exe'), null);
  assert.equal(archiveExt('/a/game.tar.zip.exe'), null);
  assert.equal(routeFor('/a/g.zip', ['zip', '7z', 'rar']), 'archive');
  assert.equal(routeFor('/a/g.rar', ['zip', '7z']), 'installer', 'a format the build does not offer is not routed as an archive');
  assert.equal(routeFor('/a/g.zip', []), 'installer', 'the switch off: everything goes the old way');
  assert.equal(routeFor('/a/setup.exe', ['zip']), 'installer');
  assert.equal(routeFor('/a/game.iso', ['zip']), 'installer');
});

test('the picker lists exe, msi, iso, and the archive formats only behind archive_formats (T01, T02)', () => {
  const off = pickerOptions([]);
  assert.deepEqual(off.extensions, ['exe', 'msi', 'iso']);
  assert.equal(off.title, 'Choose the installer or the disc image of the game');
  const on = pickerOptions(['zip', '7z', 'rar']);
  assert.deepEqual(on.extensions, ['exe', 'msi', 'iso', 'zip', '7z', 'rar']);
  assert.equal(on.title, 'Choose an installer, disc image or archive');
  assert.equal(on.filterName, 'Installer, disc image or archive');
  assert.deepEqual(pickerOptions(['zip']).extensions, ['exe', 'msi', 'iso', 'zip']);
});

// ---- the reducer ---------------------------------------------------------------------------------

test('idle, then listing, then unpacking, then a placed result', () => {
  const s0 = newArchive();
  assert.equal(s0.phase, 'idle');
  const s1 = archiveReducer(s0, { type: 'pick', file: '/Downloads/Sample Arena Tournament.zip' });
  assert.equal(s1.phase, 'listing');
  assert.equal(s1.format, 'zip');
  assert.ok(isBusy(s1));
  const s2 = archiveReducer(s1, { type: 'planned', plan: PLAN_BIG, seq: s1.seq });
  assert.equal(s2.phase, 'unpacking');
  assert.ok(isBusy(s2));
  const s3 = archiveReducer(s2, { type: 'outcome', outcome: OUT_GAME, seq: s2.seq });
  assert.equal(s3.phase, 'placed');
  assert.ok(!isBusy(s3));
  assert.equal(s3.outcome.kind, 'game');
});

test('a progress report of the phase checking is ignored: no full bar flashes before the result', () => {
  let s = archiveReducer(working(PLAN_BIG), { type: 'progress', p: PROGRESS_HALF });
  const before = s.progress;
  s = archiveReducer(s, { type: 'progress', p: { ...PROGRESS_HALF, phase: 'checking', job: 'j1', files_done: 18773, bytes_done: 17.6e9 } });
  assert.equal(s.progress, before, 'the unpacking figures stay');
  assert.equal(barFraction(s.progress) < 1, true);
  // with nothing shown yet it still shows nothing
  const fresh = archiveReducer(working(PLAN_BIG), { type: 'progress', p: { ...PROGRESS_HALF, phase: 'checking', job: 'j1', bytes_done: 17.6e9 } });
  assert.equal(fresh.progress, null);
});

test('unsupported_disc is T86: the format in the title, two lines, and a third only for a console-possible disc (R10, VW47, VW49)', () => {
  const body = 'Only .iso disc images can be added for now. Convert it to an .iso and choose that file. Nothing was changed.';
  const hint = 'If it is a console game, add it with Add games in the library.';
  for (const [ext, shown, withHint] of [['mdf', '.mdf', false], ['mds', '.mds', false], ['bin+cue', '.bin and .cue', true], ['cue', '.cue', true], ['chd', '.chd', true]]) {
    const t = issueText({ kind: 'unsupported_disc', ext });
    assert.equal(t.title, `This archive holds a disc image (${shown})`, ext);
    assert.equal(t.body, body, ext);
    assert.equal(t.hint ?? null, withHint ? hint : null, ext);
    const all = JSON.stringify(t);
    assert.equal(all.includes('Add games'), withHint, ext + ' Add games');
    assert.doesNotMatch(all, /\+|\[object|undefined| a (mdf|mds|cue|chd)/, ext);
  }
  // a text already written that way is kept, and keeps its hint rule
  const w = issueText({ kind: 'unsupported_disc', ext: '.bin and .cue' });
  assert.equal(w.title, 'This archive holds a disc image (.bin and .cue)');
  assert.equal(w.hint, hint);
  // other kinds carry no third line
  assert.equal('hint' in issueText({ kind: 'busy' }), false);
});

test('progress is kept only while unpacking and never goes backwards in bytes', () => {
  let s = working();
  s = archiveReducer(s, { type: 'progress', p: PROGRESS_HALF });
  assert.equal(s.progress.bytes_done, 6.1e9);
  s = archiveReducer(s, { type: 'progress', p: { ...PROGRESS_HALF, bytes_done: 5e9 } });
  assert.equal(s.progress.bytes_done, 6.1e9, 'a late smaller report is dropped');
  const idle = archiveReducer(newArchive(), { type: 'progress', p: PROGRESS_HALF });
  assert.equal(idle.progress, null, 'a report with no job running is ignored');
});

test('a stale reply (another file was chosen since) is ignored', () => {
  const s1 = run({ type: 'pick', file: '/a/one.zip' });
  const s2 = archiveReducer(archiveReducer(s1, { type: 'cancel' }), { type: 'pick', file: '/a/two.zip' });
  const late = archiveReducer(s2, { type: 'planned', plan: PLAN_BIG, seq: s1.seq });
  assert.equal(late.phase, 'listing');
  assert.equal(late.file, '/a/two.zip');
});

test('a result is shown for each outcome', () => {
  assert.equal(placed(OUT_GAME).phase, 'placed');
  assert.equal(placed(OUT_INSTALLER).phase, 'placed');
  assert.equal(placed(OUT_DISC).phase, 'placed');
});

test('every failure ends in failed with the issue; cancelled is not an error', () => {
  for (const [issue] of ISSUES) {
    const s = archiveReducer(working(), { type: 'failed', issue, seq: 1 });
    assert.equal(s.phase, 'failed', issue.kind);
    assert.deepEqual(s.issue, issue);
  }
  const c = archiveReducer(working(), { type: 'failed', issue: { kind: 'cancelled' }, seq: 1 });
  assert.equal(c.phase, 'cancelled');
  assert.equal(c.issue, null);
  const listing = archiveReducer(run({ type: 'pick', file: '/a/x.zip' }), { type: 'failed', issue: { kind: 'not_readable', format: 'zip' }, seq: 1 });
  assert.equal(listing.phase, 'failed');
});

test('a string failure (an older install error) is kept as text', () => {
  const s = archiveReducer(working(), { type: 'failed', issue: 'Something old', seq: 1 });
  assert.equal(s.phase, 'failed');
  assert.deepEqual(issueText(s.issue), { title: 'This archive could not be added', body: 'Something old' }, 'R4: an old plain string is the body under the T91 title');
});

test('reset goes back to idle and keeps the counter', () => {
  const s = archiveReducer(placed(OUT_GAME), { type: 'reset' });
  assert.equal(s.phase, 'idle');
  assert.equal(s.outcome, null);
  assert.equal(s.seq, 1);
});

// ---- cancel (T16, T17, T84, REQ-WIZA-41, Q-D1) -------------------------------------------------------

test('cancel below 2 GB cancels at once, from 2 GB it asks first (S4)', () => {
  assert.equal(cancelAction(working(PLAN_SMALL)), 'cancel');
  assert.equal(cancelAction(working(PLAN_BIG)), 'confirm');
  assert.equal(cancelAction(run({ type: 'pick', file: '/a.zip' })), 'ignore', 'while the list is read the reply is just dropped');
  assert.equal(cancelAction(newArchive()), 'none');
  assert.equal(cancelAction(placed(OUT_GAME)), 'none');
});

test('stopping: the card says T17, a rar says T84, the footer is disabled', () => {
  const zip = archiveReducer(working(PLAN_BIG), { type: 'cancel' });
  assert.equal(zip.phase, 'stopping');
  assert.equal(cancelAction(zip), 'none');
  assert.equal(workingView(zip).stopText, 'Stopping and deleting the partial files\u2026');
  const rar = archiveReducer(working(PLAN_RAR), { type: 'cancel' });
  assert.equal(workingView(rar).stopText, 'Stopping\u2026 a rar archive can take a moment to stop. The partial files are then deleted.');
  assert.ok(isBusy(zip));
  const done = archiveReducer(zip, { type: 'failed', issue: { kind: 'cancelled' }, seq: 1 });
  assert.equal(done.phase, 'cancelled');
});

test('cancel of a listing returns to idle', () => {
  const s = archiveReducer(run({ type: 'pick', file: '/a.zip' }), { type: 'cancel' });
  assert.equal(s.phase, 'idle');
});

// ---- the working card (T10..T15, T60, VW7..VW12) ------------------------------------------------------

test('the card says what it does: reading, then unpacking, with the file name (T10, T11)', () => {
  const l = workingView(run({ type: 'pick', file: '/Downloads/Sample Arena Tournament.zip' }));
  assert.equal(l.title, 'Looking inside Sample Arena Tournament.zip\u2026');
  assert.equal(l.fraction, null);
  const u = workingView(working());
  assert.equal(u.title, 'Unpacking Sample Arena Tournament.zip\u2026');
  assert.equal(u.file, 'Sample Arena Tournament.zip');
  assert.equal(workingView(run({ type: 'pick', file: 'C:\\x\\Win Game.zip' })).file, 'Win Game.zip');
});

test('the bytes line says GB and files, and the bar follows the bytes (T12, VW8)', () => {
  assert.equal(progressText(PROGRESS_HALF), '6.1 GB of 17.6 GB \u00b7 7,204 of 18,773 files');
  assert.ok(Math.abs(barFraction(PROGRESS_HALF) - 6.1 / 17.6) < 1e-9);
  assert.equal(progressText(PROGRESS_NO_BYTES), '12 files unpacked');
  assert.equal(barFraction(PROGRESS_NO_BYTES), null);
  assert.equal(barFraction({ ...PROGRESS_HALF, bytes_total: 0 }), null);
  assert.equal(barFraction({ ...PROGRESS_HALF, bytes_done: 20e9 }), 1, 'never past full');
  assert.equal(progressText({ ...PROGRESS_HALF, files_total: 0 }), '6.1 GB of 17.6 GB \u00b7 7,204 files unpacked');
});

test('no percentage and no "almost" anywhere in the card (REQ-WIZA-23, VW9)', () => {
  let s = archiveReducer(working(PLAN_BIG), { type: 'progress', p: PROGRESS_HALF });
  const v = workingView(s);
  const all = JSON.stringify(v);
  assert.doesNotMatch(all, /%|almost/i);
  assert.ok(v.fraction > 0 && v.fraction < 1);
});

test('the long-wait sentence is there from 2 GB and absent below (T13, T14, VW12)', () => {
  assert.equal(workingView(working(PLAN_BIG)).longWait, 'This can take a long time for a big game. Do not close the app. You can cancel.');
  assert.equal(workingView(working(PLAN_SMALL)).longWait, null);
});

test('a size that could not be read says so, and a folder beside the library says why (T15, T60)', () => {
  assert.equal(workingView(working(PLAN_ASSUMED)).assumed, 'The size could not be read; about 9.0 GB is assumed');
  assert.equal(workingView(working(PLAN_BIG)).assumed, null);
  assert.equal(workingView(working(PLAN_MOVED)).moved, 'The game\u2019s folder cannot be moved to the library from here, so vuretro unpacks beside the library instead.');
  assert.equal(workingView(working(PLAN_BIG)).moved, null);
});

test('the footer says Cancel unpacking while the archive stage runs (T16)', () => {
  assert.equal(workingView(working()).cancelLabel, 'Cancel unpacking');
});

test('sizes are written with one decimal in GB (REQ-WIZA-20)', () => {
  assert.equal(gbText(17.6e9), '17.6');
  assert.equal(sizeText(17.6e9), '17.6 GB');
  assert.equal(sizeText(123e6), '123 MB');
});

// ---- result cards (T30..T35, T22, VW17..VW19, VW44) ------------------------------------------------------

test('installed game result (T32, T33)', () => {
  const v = resultView(placed(OUT_GAME));
  assert.equal(v.lead, 'Installed game found');
  assert.equal(v.path, 'SampleArena.exe');
  assert.equal(v.line3, '17.6 GB unpacked \u00b7 vuretro adds this folder as a game. No installer is run.');
});

test('installer result (T30, T31) uses the installer kind text', () => {
  const v = resultView(placed(OUT_INSTALLER));
  assert.equal(v.lead, 'Installer found');
  assert.equal(v.path, 'Installer Pack/Setup.exe');
  assert.equal(v.line3, '17.6 GB unpacked \u00b7 Inno Setup. It can be run without questions.');
});

test('disc image result (T34, T35)', () => {
  const v = resultView(placed(OUT_DISC));
  assert.equal(v.lead, 'Disc image found');
  assert.equal(v.path, 'game.iso');
  assert.equal(v.line3, '17.6 GB unpacked \u00b7 It is added like a disc image you choose yourself.');
});

test('the result path of an installed game inside a folder is the folder and the program', () => {
  const v = resultView(placed({ ...OUT_GAME, root_rel: 'Game', program_rel: 'Game/bin/game.exe' }));
  assert.equal(v.path, 'Game/bin/game.exe');
});

test('no result view before there is a result', () => {
  assert.equal(resultView(newArchive()), null);
  assert.equal(resultView(working()), null);
});

test('tight space: the block shows for installer and disc only, and Next reads Continue (REQ-WIZA-35, T22, VW19, VW44)', () => {
  const tight = placed(OUT_INSTALLER, PLAN_TIGHT);
  const t = tightView(tight);
  assert.equal(t.lead, 'Not much free space.');
  assert.equal(t.body, 'The unpacked game takes 17.6 GB and 10.4 GB are free. The installer needs room for the installed copy too, so it may fail. You can go on or stop.');
  assert.equal(nextLabel(tight), 'Continue');
  assert.ok(tightView(placed(OUT_DISC, PLAN_TIGHT)));
  assert.equal(tightView(placed(OUT_GAME, PLAN_TIGHT)), null, 'a game that came installed is moved, not installed: no warning');
  const roomy = placed(OUT_INSTALLER, PLAN_BIG);
  assert.equal(tightView(roomy), null);
  assert.equal(nextLabel(roomy), 'Next');
  assert.equal(nextLabel(newArchive()), 'Next');
});

// ---- failures (T20..T24, T50..T59, T85..T90, VW29, VW30, VW47) ------------------------------------------------

test('every issue kind has the title and the body of the screen spec', () => {
  for (const [issue, title, body] of ISSUES) {
    const t = issueText(issue, { format: 'zip' });
    assert.equal(t.title, title, issue.kind + ' title');
    assert.equal(t.body, body, issue.kind + ' body');
    assert.doesNotMatch(`${t.title} ${t.body}`, /\[object Object\]|undefined/, issue.kind);
  }
});

test('titles never use the word failed or error (screen spec, notes)', () => {
  for (const [issue] of ISSUES) assert.doesNotMatch(issueText(issue, { format: 'zip' }).title, /failed|error/i);
});

test('io shows no system text at all (T89, R3): no reason line, the detail is for the log', () => {
  const t = issueText({ kind: 'io', detail: 'No space left on device (os error 28) /Users/x/secret' });
  assert.deepEqual(Object.keys(t).sort(), ['body', 'title']);
  assert.doesNotMatch(JSON.stringify(t), /os error|secret|No space left/);
  const temp = issueText({ kind: 'io', detail: 'not available in this build yet' });
  assert.equal(temp.title, 'A disk problem stopped the work');
  assert.doesNotMatch(JSON.stringify(temp), /not available/);
});

test('corrupt uses the format of the file that was chosen (T50)', () => {
  assert.equal(issueText({ kind: 'corrupt', detail: 'x' }, { format: '7z' }).title, 'This file cannot be read as a 7z archive');
});

test('cancelled has no error text', () => {
  assert.equal(issueText({ kind: 'cancelled' }), null);
});

test('an unknown kind or a bare object never shows [object Object]', () => {
  const t = issueText({ kind: 'from_the_future' });
  assert.doesNotMatch(`${t.title} ${t.body}`, /\[object Object\]/);
  assert.equal(t.title, 'This archive could not be added');
  assert.equal(t.body, 'Nothing was added. Choose the file again, or try another one.');
  const e = issueText(new Error('boom'));
  assert.doesNotMatch(`${e.title} ${e.body}`, /\[object Object\]/);
  assert.equal(e.title, 'This archive could not be added');
  assert.deepEqual(issueText({}), { title: 'This archive could not be added', body: 'Nothing was added. Choose the file again, or try another one.' });
});

test('the space figures round to one decimal and a missing volume does not print undefined (T21)', () => {
  const t = issueText({ kind: 'not_enough_space', needed: 2.25e9, free: 1e9, volume: '' });
  assert.equal(t.body, 'About 2.3 GB are needed, 1.0 GB are free on this disk. Free up some space and choose the file again.');
});

// ---- install wiring (REQ-WIZA-13, tech-design 6) ---------------------------------------------------------------

test('what the Install step sends to install_pc_archive: the job and the rel of the outcome', () => {
  assert.deepEqual(
    { job: archiveInstall(placed(OUT_INSTALLER)).job, pick: archiveInstall(placed(OUT_INSTALLER)).pick },
    { job: OUT_INSTALLER.job, pick: 'Installer Pack/Setup.exe' },
  );
  assert.equal(archiveInstall(placed(OUT_DISC)).pick, 'game.iso');
  assert.equal(archiveInstall(placed(OUT_GAME)).pick, 'SampleArena.exe', 'for a game, the program');
  assert.equal(archiveInstall(newArchive()), null);
});

test('the wizard gets the installer info: the staged file for an installer, a made-up record for a game', () => {
  const inst = archiveInstall(placed(OUT_INSTALLER));
  assert.equal(inst.installer.name, 'Installer Pack');
  assert.equal(inst.installer.kind, 'inno');
  assert.equal(inst.name, 'Sample Arena Tournament', 'the proposed name comes from the archive, not from Setup.exe');
  const game = archiveInstall(placed(OUT_GAME));
  assert.equal(game.installer.name, 'Sample Arena Tournament');
  assert.equal(game.installer.file, PLAN_BIG.file);
  assert.equal(game.installer.preinstalled, true);
  assert.equal(game.longWait, true);
  assert.equal(archiveInstall(placed(OUT_GAME, PLAN_SMALL)).longWait, false);
});

test('the summary line names the archive, has no size, and says it is untouched (T82, R8, REQ-WIZA-46)', () => {
  assert.equal(
    summaryLine(placed(OUT_GAME)),
    'The archive is still at /Downloads/Sample Arena Tournament.zip. You can delete it now to free the space.',
  );
  assert.equal(summaryLine(newArchive()), null);
});

// ---- round 2: DEF-WIZA5A-01 (the characters of the spec table), DEF-WIZA5A-02 (stale replies) ------------

// Literal strings of docs/03-design/WIZ-ARCHIVE/screen-spec.md section 6 (rulings R1..R5 of 8b): typographic
// apostrophes and double quotes. The table is the authority; if the Designer changes it, change them here.
test('T56, T58, T60, T87 use the characters of the spec table (curly quotes, R1)', () => {
  assert.equal(
    issueText({ kind: 'unsafe_name', name: 'x' }).body,
    'Some files would be written outside the game\u2019s folder, so nothing was unpacked. First one: \u201cx\u201d. Use it only if you trust where it came from.',
  );
  const n = issueText({ kind: 'name_in_use', name: 'Foo' });
  assert.equal(n.title, 'A game named \u201cFoo\u201d is there already');
  assert.equal(n.body, 'Nothing was changed. Rename or remove that game in the library, then choose the file again.');
  assert.equal(
    workingView(working(PLAN_MOVED)).moved,
    'The game\u2019s folder cannot be moved to the library from here, so vuretro unpacks beside the library instead.',
  );
  assert.equal(
    issueText({ kind: 'unsupported_format', format: 'rar' }).body,
    'The file itself is fine. Unpack it with another program and choose the game\u2019s installer. Nothing was changed.',
  );
});

test('no string of the archive path has a straight apostrophe or a straight double quote (R1)', async () => {
  const { readFile } = await import('node:fs/promises');
  const strings = [];
  for (const [issue] of ISSUES) {
    const t = issueText(issue, { format: 'zip' });
    strings.push(t.title, t.body);
  }
  strings.push(workingView(working(PLAN_MOVED)).moved, workingView(working(PLAN_ASSUMED)).assumed, workingView(working(PLAN_BIG)).longWait);
  for (const s of strings) assert.doesNotMatch(s, /['"]/, s);
  const wizard = await readFile(new URL('../components/PcWizard.svelte', import.meta.url), 'utf8');
  const t62 = wizard.match(/The Windows runtimes could not be added[^<]*/)[0];
  assert.equal(t62, 'The Windows runtimes could not be added. The game is added anyway; you can try again from the game\u2019s settings.');
  const t03 = wizard.match(/<p>Choose the game.s installer[^<]*(?:<code>[^<]*<\/code>[^<]*)*<\/p>/)[0];
  assert.match(t03, /Choose the game\u2019s installer/);
});

test('a stale outcome or a stale failure (the reply of an older pick) leaves the new job alone', () => {
  const one = run({ type: 'pick', file: '/a/one.zip' });
  const two = [{ type: 'cancel' }, { type: 'pick', file: '/a/two.zip' }, { type: 'planned', plan: PLAN_SMALL, seq: 2 }].reduce(archiveReducer, one);
  assert.equal(two.phase, 'unpacking');
  const lateOutcome = archiveReducer(two, { type: 'outcome', outcome: OUT_GAME, seq: one.seq });
  assert.equal(lateOutcome.phase, 'unpacking');
  assert.equal(lateOutcome.outcome, null);
  assert.equal(lateOutcome.plan, PLAN_SMALL);
  const lateFail = archiveReducer(two, { type: 'failed', issue: { kind: 'disk_full' }, seq: one.seq });
  assert.equal(lateFail.phase, 'unpacking');
  assert.equal(lateFail.issue, null);
  const lateCancelled = archiveReducer(two, { type: 'failed', issue: { kind: 'cancelled' }, seq: one.seq });
  assert.equal(lateCancelled.phase, 'unpacking');
  // and a reply when no job is running changes nothing
  assert.equal(archiveReducer(newArchive(), { type: 'failed', issue: { kind: 'disk_full' }, seq: 0 }).phase, 'idle');
  const placedNow = placed(OUT_GAME);
  assert.equal(archiveReducer(placedNow, { type: 'failed', issue: { kind: 'disk_full' }, seq: 1 }).phase, 'placed');
});

// ---- step 5b: which of these is the game (S8, T40..T43; tech-design 11g and 11h, C1, C5, C7) -----------------

const then = (s, ...events) => events.reduce(archiveReducer, s);
const EDITOR = 'Game/Editor.exe';
const asking = () => placed(OUT_ASK);
const answering = (choice = EDITOR) => then(asking(), { type: 'choose', choice }, { type: 'answer' });

test('C1: the outcome ask opens the question with its first row chosen; nothing runs and nothing is found yet', () => {
  const s = asking();
  assert.equal(s.phase, 'asking');
  assert.equal(s.choice, 'Installer Pack/Setup.exe');
  assert.equal(s.resolving, false);
  assert.equal(s.outcome.job, OUT_ASK.job, 'the job is known, so that leaving can discard it');
  assert.equal(s.orphan, null);
  assert.equal(isBusy(s), false);
  assert.equal(cancelAction(s), 'none', 'no unpack runs: Cancel leaves the wizard, it does not stop an unpack');
  assert.equal(workingView(s), null);
  assert.equal(resultView(s), null);
  assert.equal(archiveInstall(s), null);
  assert.equal(nextLabel(s), 'Next');
});

test('C1: the row the app marked is chosen, wherever it stands', () => {
  const choices = OUT_ASK.choices.map((c, i) => ({ ...c, preselected: i === 1 }));
  assert.equal(placed({ ...OUT_ASK, choices }).choice, 'Game/SampleArena.exe');
  assert.equal(placed({ ...OUT_ASK, choices: choices.map((c) => ({ ...c, preselected: false })) }).choice, 'Installer Pack/Setup.exe');
});

test('C1: a row or "None of these" can be chosen; a path that is no row, or a choice with no question, changes nothing', () => {
  const s = then(asking(), { type: 'choose', choice: EDITOR });
  assert.equal(s.choice, EDITOR);
  assert.equal(then(s, { type: 'choose', choice: NONE_OF_THESE }).choice, NONE_OF_THESE);
  assert.equal(then(s, { type: 'choose', choice: '../evil.exe' }), s);
  assert.equal(then(working(), { type: 'choose', choice: EDITOR }).choice, null);
});

test('C1: an answer waits for its reply, and the reply is the usual result', () => {
  const s = answering();
  assert.equal(s.phase, 'asking');
  assert.equal(s.resolving, true);
  assert.equal(s.choice, EDITOR);
  const done = then(s, { type: 'outcome', outcome: { ...OUT_GAME, program_rel: EDITOR }, seq: 1 });
  assert.equal(done.phase, 'placed');
  assert.equal(done.resolving, false);
  assert.equal(resultView(done).path, EDITOR);
  assert.equal(archiveInstall(done).pick, EDITOR);
  // the block for little space is seen after an answer too (T22)
  const tight = then(placed(OUT_ASK, PLAN_TIGHT), { type: 'answer' }, { type: 'outcome', outcome: OUT_INSTALLER, seq: 1 });
  assert.ok(tightView(tight));
  assert.equal(nextLabel(tight), 'Continue');
});

test('C1: while the answer is on its way the question is shut: no other row, no second answer', () => {
  const s = answering();
  assert.equal(then(s, { type: 'choose', choice: NONE_OF_THESE }), s);
  assert.equal(then(s, { type: 'answer' }), s);
});

test('C1: "None of these" ends in declined, with the job to discard, and is not a cancel', () => {
  const s = then(asking(), { type: 'choose', choice: NONE_OF_THESE }, { type: 'answer' });
  assert.equal(s.phase, 'declined');
  assert.equal(s.orphan, OUT_ASK.job);
  assert.equal(s.outcome, null);
  assert.equal(isBusy(s), false);
  assert.equal(archiveInstall(s), null);
  assert.equal(then(s, { type: 'pick', file: '/a/two.zip' }).orphan, null);
});

test('C1: reset closes the question, and a late reply to it is dropped, also after a new pick', () => {
  const left = then(answering(), { type: 'reset' });
  assert.equal(left.phase, 'idle');
  assert.equal(left.choice, null);
  assert.equal(left.resolving, false);
  for (const s of [left, then(left, { type: 'pick', file: '/a/two.zip' }, { type: 'planned', plan: PLAN_SMALL, seq: 2 })]) {
    assert.equal(then(s, { type: 'outcome', outcome: OUT_GAME, seq: 1 }), s);
    assert.equal(then(s, { type: 'failed', issue: { kind: 'disk_full' }, seq: 1 }), s);
  }
  // the question of a second file is not answered by the reply to the first
  const second = then(left, { type: 'pick', file: '/a/two.zip' }, { type: 'planned', plan: PLAN_SMALL, seq: 2 }, { type: 'outcome', outcome: OUT_ASK, seq: 2 }, { type: 'answer' });
  assert.equal(second.phase, 'asking');
  assert.equal(then(second, { type: 'outcome', outcome: OUT_GAME, seq: 1 }), second);
  assert.equal(then(second, { type: 'failed', issue: { kind: 'busy' }, seq: 1 }), second);
});

test('C1: an ask that comes after a cancel is cancelled, with the job to discard', () => {
  const s = then(working(), { type: 'cancel' }, { type: 'outcome', outcome: OUT_ASK, seq: 1 });
  assert.equal(s.phase, 'cancelled');
  assert.equal(s.orphan, OUT_ASK.job);
});

test('C7: busy keeps the question and its choice and can be answered again; every other failure ends it', () => {
  const busy = then(answering(), { type: 'failed', issue: { kind: 'busy' }, seq: 1 });
  assert.equal(busy.phase, 'asking');
  assert.equal(busy.choice, EDITOR);
  assert.equal(busy.resolving, false);
  assert.equal(busy.outcome.job, OUT_ASK.job);
  assert.equal(askView(busy).notice, 'Another install is still running');
  assert.doesNotMatch(JSON.stringify(askView(busy)), /choose the file again/i, 'untrue here: the question is still open');
  const again = then(busy, { type: 'answer' });
  assert.equal(again.resolving, true);
  assert.equal(askView(again).notice, null, 'the new answer takes the old notice away');
  assert.equal(then(again, { type: 'outcome', outcome: OUT_GAME, seq: 1 }).phase, 'placed');
  for (const [issue] of ISSUES.filter(([i]) => i.kind !== 'busy')) {
    const s = then(answering(), { type: 'failed', issue, seq: 1 });
    assert.equal(s.phase, 'failed', issue.kind);
    assert.deepEqual(s.issue, issue);
    assert.equal(s.resolving, false);
  }
});

test('the words of the question: the legend, a line for each kind with its size, and the last row (T40..T42, VW20, VW23)', () => {
  const v = askView(asking());
  assert.equal(v.legend, 'vuretro found more than one thing it could use. Which one is the game?');
  assert.deepEqual(v.rows, [
    { value: 'Installer Pack/Setup.exe', path: 'Installer Pack/Setup.exe', line2: 'Installer \u00b7 1.2 GB' },
    { value: 'Game/SampleArena.exe', path: 'Game/SampleArena.exe', line2: 'Game program \u00b7 48 MB' },
    { value: EDITOR, path: EDITOR, line2: 'Game program \u00b7 12 MB' },
  ]);
  assert.deepEqual(v.none, { value: NONE_OF_THESE, label: 'None of these' });
  assert.equal(v.choice, 'Installer Pack/Setup.exe');
  assert.equal(v.locked, false);
  assert.equal(v.notice, null);
  assert.equal(askView(answering()).locked, true);
  const disc = placed({ ...OUT_ASK, choices: [{ rel: 'game.iso', size: 4.7e9, what: 'disc', preselected: true }] });
  assert.equal(askView(disc).rows[0].line2, 'Disc image \u00b7 4.7 GB');
  for (const s of [newArchive(), working(), placed(OUT_GAME)]) assert.equal(askView(s), null);
});

test('the note after a cancel and after "None of these" (T18, T43)', () => {
  const declined = then(asking(), { type: 'choose', choice: NONE_OF_THESE }, { type: 'answer' });
  assert.equal(infoNote(declined), 'Nothing was added. The unpacked files were deleted.');
  const cancelled = then(working(), { type: 'cancel' }, { type: 'failed', issue: { kind: 'cancelled' }, seq: 1 });
  assert.equal(infoNote(cancelled), 'Unpacking was cancelled. The partial files were deleted.');
  for (const s of [newArchive(), working(), asking(), placed(OUT_GAME)]) assert.equal(infoNote(s), null);
});

test('C5: the assumed size is the figure with the margin, space.needed (REQ-WIZA-32)', () => {
  const plan = { ...PLAN_ASSUMED, unpacked_bytes: 5e9, space: { ...PLAN_ASSUMED.space, needed: 6.5e9 } };
  assert.equal(workingView(working(plan)).assumed, 'The size could not be read; about 6.5 GB is assumed');
});

test('a file under 1 MB is said in KB, never as "0 MB" (T41), by the size rule of the app', () => {
  assert.equal(sizeText(340e3), '340 KB');
  assert.equal(sizeText(12), '1 KB');
  assert.equal(sizeText(1e6), '1 MB');
});

test('a job is held in the question and by a result, and nowhere else (C2)', () => {
  assert.equal(heldJob(asking()), OUT_ASK.job);
  assert.equal(heldJob(answering()), OUT_ASK.job);
  assert.equal(heldJob(placed(OUT_GAME)), OUT_GAME.job);
  for (const s of [newArchive(), working(), then(asking(), { type: 'reset' }), then(asking(), { type: 'choose', choice: NONE_OF_THESE }, { type: 'answer' })]) assert.equal(heldJob(s), null);
});
