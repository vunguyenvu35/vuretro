// The logic of the archive path of the Windows-game wizard, with no UI in it: how a chosen file is
// routed, the states of the unpack (a reducer), and every sentence the person reads about it. The
// words are the Designer's (docs/03-design/WIZ-ARCHIVE/screen-spec.md, T01..T90, quoted by number);
// the commands and the payloads are the 4a contract (docs/03-design/WIZ-ARCHIVE/tech-design.md, 6).
import { installerText } from './pcwizard.js';
import { formatBytes } from './layout.js';

const ELLIPSIS = '…';

// ---- sizes -----------------------------------------------------------------------------------

/** Bytes as GB with one decimal ("17.6"), the figure of every space message. */
export const gbText = (bytes) => (Number(bytes) / 1e9).toFixed(1);

/** A size for a card: GB with one decimal from 1 GB, else whole MB, and KB for a small file. */
export function sizeText(bytes) {
  if (bytes < 1e6) return formatBytes(bytes);
  return bytes >= 1e9 ? `${gbText(bytes)} GB` : `${(bytes / 1e6).toFixed(0)} MB`;
}

const count = (n) => Number(n).toLocaleString('en-US');
const baseName = (p) => String(p ?? '').split(/[\\/]/).pop();

// ---- the picker and the route (REQ-WIZA-01, 03) --------------------------------------------------

/** `zip`, `7z` or `rar` from the last extension of a path, else null. */
export function archiveExt(path) {
  const m = /\.(zip|7z|rar)$/i.exec(String(path ?? ''));
  return m ? m[1].toLowerCase() : null;
}

/** `archive` when the file is an archive of a format the build offers (`archive_formats`), else
 *  `installer`: the way the wizard always went. */
export function routeFor(path, formats = []) {
  const ext = archiveExt(path);
  return ext && (formats ?? []).includes(ext) ? 'archive' : 'installer';
}

/** The file chooser: archives are offered only with the switch (T01, T02); without it the old chooser. */
export function pickerOptions(formats = []) {
  const list = Array.isArray(formats) ? formats : [];
  if (!list.length) {
    return { title: 'Choose the installer or the disc image of the game', filterName: 'Installer or disc image', extensions: ['exe', 'msi', 'iso'] };
  }
  return { title: 'Choose an installer, disc image or archive', filterName: 'Installer, disc image or archive', extensions: ['exe', 'msi', 'iso', ...list] };
}

// ---- the states of the unpack ----------------------------------------------------------------------
// idle > listing > unpacking > (stopping >) placed | failed | cancelled, and when the archive holds more than
// one thing: unpacking > asking > placed | failed | declined. In `asking` no job runs: the unpacked files wait
// (`outcome.job`), `choice` is the chosen row, and `resolving` says that an answer is on its way.

/** The value of the last row of the question (a path inside an archive is never empty). */
export const NONE_OF_THESE = '';

export function newArchive() {
  return { phase: 'idle', seq: 0, file: '', format: '', plan: null, progress: null, outcome: null, issue: null, orphan: null, choice: null, resolving: false };
}

/** The job is working (the footer says Cancel unpacking, Back and Next are off, the file button is off). */
export const isBusy = (s) => s.phase === 'listing' || s.phase === 'unpacking' || s.phase === 'stopping';

/** The job whose unpacked files wait for the person (the question is open, or a result is shown), else null:
 *  who leaves then discards it. */
export const heldJob = (s) => (s.phase === 'asking' || s.phase === 'placed' ? s.outcome.job : null);

/** What the footer's Cancel does now: `none`, `ignore` (drop the reply of the short list call),
 *  `cancel` (stop at once), `confirm` (ask first: from 2 GB, Q-D1). */
export function cancelAction(s) {
  if (s.phase === 'listing') return 'ignore';
  if (s.phase === 'unpacking') return s.plan?.long_wait ? 'confirm' : 'cancel';
  return 'none';
}

/** The reducer. Events: `pick {file}`, `planned {plan, seq}`, `progress {p}`, `outcome {outcome, seq}`,
 *  `failed {issue, seq}`, `choose {choice}`, `answer`, `cancel`, `reset`. A reply carries the `seq` of the pick it answers; an
 *  older one is dropped. */
export function archiveReducer(s, ev) {
  switch (ev.type) {
    case 'pick':
      return { ...newArchive(), phase: 'listing', seq: s.seq + 1, file: ev.file, format: archiveExt(ev.file) ?? '' };
    case 'planned':
      if (s.phase !== 'listing' || ev.seq !== s.seq) return s;
      return { ...s, phase: 'unpacking', plan: ev.plan, format: ev.plan.format ?? s.format };
    case 'progress': {
      if (s.phase !== 'unpacking' && s.phase !== 'stopping') return s;
      if (ev.p.phase === 'checking') return s; // the check is not unpacking: a full bar would flash
      const prev = s.progress;
      if (prev && ev.p.bytes_done < prev.bytes_done) return s;
      return { ...s, progress: ev.p };
    }
    case 'cancel':
      if (s.phase === 'listing') return { ...newArchive(), seq: s.seq };
      if (s.phase === 'unpacking') return { ...s, phase: 'stopping' };
      return s;
    case 'outcome': {
      if (ev.seq !== s.seq) return s;
      if (s.phase === 'stopping') return { ...s, phase: 'cancelled', orphan: ev.outcome.job ?? null };
      if (s.phase !== 'unpacking' && !s.resolving) return s;
      if (ev.outcome.kind === 'ask') {
        const { choices } = ev.outcome;
        const first = choices.find((c) => c.preselected) ?? choices[0];
        return { ...s, phase: 'asking', outcome: ev.outcome, issue: null, choice: first?.rel ?? NONE_OF_THESE, resolving: false };
      }
      return { ...s, phase: 'placed', outcome: ev.outcome, resolving: false };
    }
    case 'failed': {
      if (ev.seq !== s.seq || !(isBusy(s) || s.resolving)) return s;
      // another install runs: the question stays open and can be answered again
      if (s.resolving && ev.issue?.kind === 'busy') return { ...s, issue: ev.issue, resolving: false };
      if (ev.issue && ev.issue.kind === 'cancelled') return { ...s, phase: 'cancelled', issue: null, resolving: false };
      return { ...s, phase: 'failed', issue: ev.issue, resolving: false };
    }
    case 'choose': {
      if (s.phase !== 'asking' || s.resolving) return s;
      const known = ev.choice === NONE_OF_THESE || s.outcome.choices.some((c) => c.rel === ev.choice);
      return known ? { ...s, choice: ev.choice } : s;
    }
    case 'answer':
      if (s.phase !== 'asking' || s.resolving) return s;
      if (s.choice === NONE_OF_THESE) return { ...s, phase: 'declined', outcome: null, issue: null, orphan: s.outcome.job };
      return { ...s, issue: null, resolving: true };
    case 'reset':
      return { ...newArchive(), seq: s.seq };
    default:
      return s;
  }
}

// ---- the working card (S2, S3: T10..T17, T60, T84) -------------------------------------------------

/** T12: "6.1 GB of 17.6 GB · 7,204 of 18,773 files"; without byte counts "{a} files unpacked". No percentage. */
export function progressText(p) {
  if (!p) return '';
  const files = p.files_total > 0 ? `${count(p.files_done)} of ${count(p.files_total)} files` : `${count(p.files_done)} files unpacked`;
  return typeof p.bytes_total === 'number' && p.bytes_total > 0 ? `${gbText(p.bytes_done)} GB of ${gbText(p.bytes_total)} GB · ${files}` : files;
}

/** The bar's fill, 0 to 1, only when the app has real byte counts (REQ-WIZA-23); else null: no bar. */
export function barFraction(p) {
  if (!p || typeof p.bytes_total !== 'number' || !(p.bytes_total > 0)) return null;
  return Math.max(0, Math.min(1, p.bytes_done / p.bytes_total));
}

/** Everything the working card shows (null when no job runs). */
export function workingView(s) {
  if (!isBusy(s)) return null;
  const file = baseName(s.file);
  const stopping = s.phase === 'stopping';
  const stopText = stopping
    ? (s.format === 'rar' ? 'Stopping… a rar archive can take a moment to stop. The partial files are then deleted.' : `Stopping and deleting the partial files${ELLIPSIS}`)
    : null;
  const listing = s.phase === 'listing';
  return {
    file,
    title: stopping ? stopText : listing ? `Looking inside ${file}${ELLIPSIS}` : `Unpacking ${file}${ELLIPSIS}`,
    stopText,
    stopping,
    listing,
    bytes: listing || !s.progress ? null : progressText(s.progress),
    fraction: listing ? null : barFraction(s.progress),
    longWait: s.plan?.long_wait ? 'This can take a long time for a big game. Do not close the app. You can cancel.' : null,
    assumed: s.plan?.size_assumed ? `The size could not be read; about ${gbText(s.plan.space.needed)} GB is assumed` : null,
    moved: s.plan?.moved_staging ? "The game\u2019s folder cannot be moved to the library from here, so vuretro unpacks beside the library instead." : null,
    cancelLabel: 'Cancel unpacking',
  };
}

// ---- the question (S8: T40..T43) ---------------------------------------------------------------------

const KIND_TEXT = { installer: 'Installer', program: 'Game program', disc: 'Disc image' };

/** Everything the question shows (null when none is open). `locked`: an answer is on its way. `notice`: the
 *  answer met another install; only the title of `busy`, because the file need not be chosen again. */
export function askView(s) {
  if (s.phase !== 'asking') return null;
  return {
    legend: 'vuretro found more than one thing it could use. Which one is the game?',
    rows: s.outcome.choices.map((c) => ({ value: c.rel, path: c.rel, line2: `${KIND_TEXT[c.what]} · ${sizeText(c.size)}` })),
    none: { value: NONE_OF_THESE, label: 'None of these' },
    choice: s.choice,
    locked: s.resolving,
    notice: s.issue ? issueText(s.issue).title : null,
  };
}

/** The note after a cancel (T18) or after "None of these" (T43), else null. */
export function infoNote(s) {
  if (s.phase === 'cancelled') return 'Unpacking was cancelled. The partial files were deleted.';
  if (s.phase === 'declined') return 'Nothing was added. The unpacked files were deleted.';
  return null;
}

// ---- the result card (S5..S7: T30..T35) and the tight-space block (T22) -------------------------------------

/** The card of what was found: bold lead, the path inside the archive, a muted line. */
export function resultView(s) {
  if (s.phase !== 'placed' || !s.outcome) return null;
  const size = sizeText(s.plan.unpacked_bytes);
  const o = s.outcome;
  if (o.kind === 'installer') return { kind: 'installer', lead: 'Installer found', path: o.rel, line3: `${size} unpacked · ${installerText(o.info)}` };
  if (o.kind === 'disc') return { kind: 'disc', lead: 'Disc image found', path: o.rel, line3: `${size} unpacked · It is added like a disc image you choose yourself.` };
  return { kind: 'game', lead: 'Installed game found', path: o.program_rel, line3: `${size} unpacked · vuretro adds this folder as a game. No installer is run.` };
}

/** REQ-WIZA-35: the block for an installer or a disc when the room left after unpacking is less than
 *  the unpacked size (a game that came installed is moved, so it needs no second copy). */
export function tightView(s) {
  const r = resultView(s);
  const t = s.plan?.space?.warn_after_unpack;
  if (!r || !t || r.kind === 'game') return null;
  return {
    lead: 'Not much free space.',
    body: `The unpacked game takes ${gbText(t.unpacked)} GB and ${gbText(t.free_after)} GB are free. The installer needs room for the installed copy too, so it may fail. You can go on or stop.`,
  };
}

/** The primary button of Requirements: Continue while the tight-space block shows (VW44). */
export const nextLabel = (s) => (tightView(s) ? 'Continue' : 'Next');

// ---- failures (S9, S10: T20..T24, T50..T59, T85..T90) ------------------------------------------------------

// The backend names the disc format with a plain token (`mdf`, `mds`, `bin+cue`, `cue`, `chd`);
// the words of T86 are ".mdf" and ".bin and .cue". A text already written that way is kept.
const DISC_FORMATS = { 'bin+cue': '.bin and .cue' };
const discFormat = (ext) => {
  const e = String(ext ?? '');
  if (e in DISC_FORMATS) return DISC_FORMATS[e];
  return /^[a-z0-9]+$/i.test(e) ? `.${e}` : e;
};
// RULE-WIZA-22 / T86 line 3: the names cannot tell a PC disc from a console disc, except for
// .mdf and .mds, which are PC only. A fixed function of the token (tech-design 11d, 3).
const CONSOLE_POSSIBLE = ['bin+cue', '.bin and .cue', 'cue', '.cue', 'chd', '.chd'];
const discHint = (ext) => (CONSOLE_POSSIBLE.includes(String(ext ?? '')) ? 'If it is a console game, add it with Add games in the library.' : null);

const GENERIC = 'This archive could not be added';
const GENERIC_BODY = 'Nothing was added. Choose the file again, or try another one.';

/** The words for an issue: `{ title, body }`, or null for `cancelled` (not an error). `ctx.format` is the
 *  format of the chosen file, for the kinds that do not carry one. A string (an older install failure) is the body under the T91 title. */
export function issueText(issue, ctx = {}) {
  if (issue == null) return { title: GENERIC, body: GENERIC_BODY };
  if (typeof issue === 'string') return { title: GENERIC, body: issue }; // R4: an old plain text is the body
  const out = (title, body) => ({ title, body });
  const fmt = issue.format || ctx.format || 'archive';
  const nothing = 'Nothing was changed.';
  const deleted = 'Nothing was added and the partial files were deleted.';
  switch (issue.kind) {
    case 'cancelled':
      return null;
    case 'not_readable':
    case 'corrupt':
      return out(`This file cannot be read as a ${fmt} archive`, `It may be damaged or not finished downloading. ${nothing}`);
    case 'protected':
      return out(`This ${fmt} archive is protected with a password`, `vuretro cannot unpack it yet. ${nothing}`);
    case 'split':
      return out('This archive is in several parts', `Join them first (not supported yet). ${nothing}`);
    case 'nested':
      return out('This archive holds another archive', `Unpack the inner one first (not supported yet). ${nothing}`);
    case 'no_windows_program':
      return out('No Windows program was found inside this archive', issue.console_hint ? 'It looks like a console game: add it with Add games in the library.' : 'There is no .exe or .msi in it, so there is nothing to add.');
    case 'name_in_use':
      return out(`A game named \u201c${issue.name}\u201d is there already`, `${nothing} Rename or remove that game in the library, then choose the file again.`);
    case 'not_enough_space':
      return out('Not enough free space', `About ${gbText(issue.needed)} GB are needed, ${gbText(issue.free)} GB are free on ${issue.volume || 'this disk'}. Free up some space and choose the file again.`);
    case 'too_many_entries':
      return out('This archive holds too many files', `It has more than 500,000 files, which vuretro does not unpack. ${nothing}`);
    case 'unsupported_format':
      return out(`${fmt} archives are not supported in this version of vuretro`, `The file itself is fine. Unpack it with another program and choose the game\u2019s installer. ${nothing}`);
    case 'no_game_program':
      return out(issue.only_helpers ? 'The archive unpacked, but it holds no game program: only setup helpers' : 'The archive unpacked, but it holds no game program', 'Nothing was added and the unpacked files were deleted.');
    case 'unsupported_disc': {
      const t = out(`This archive holds a disc image (${discFormat(issue.ext)})`, `Only .iso disc images can be added for now. Convert it to an .iso and choose that file. ${nothing}`);
      const hint = discHint(issue.ext);
      return hint ? { ...t, hint } : t;
    }
    case 'larger_than_declared':
      return out('The archive is larger than it says', 'It holds more data than its list shows, so unpacking was stopped and the partial files were deleted.');
    case 'disk_full':
      return out('The disk is full', 'Unpacking stopped and the partial files were deleted. Free up some space and choose the file again.');
    case 'unsafe_name':
      return out('This archive has file names that are not safe', `Some files would be written outside the game\u2019s folder, so nothing was unpacked. First one: \u201c${issue.name}\u201d. Use it only if you trust where it came from.`);
    case 'name_collision':
      return out('The archive has two files that differ only in letter case', 'This disk cannot keep both, so nothing was added.');
    case 'cannot_move':
      return out('The unpacked files could not be moved into the library', 'Nothing was added and the unpacked files were deleted. Free up some space or check the disk, then choose the file again.');
    case 'io':
      // T89: the system text is for the log only (R3); the page never shows it
      return out('A disk problem stopped the work', 'Nothing was added and the partial files were deleted. Check the disk, then choose the file again.');
    case 'busy':
      return out('Another install is still running', 'Wait for it to finish, then choose the file again.');
    default:
      return out(GENERIC, GENERIC_BODY);
  }
}

// ---- hand-over to the install step (REQ-WIZA-13) -----------------------------------------------------------------

/** What the Install step needs from a placed result: the `job` and `pick` of `install_pc_archive`, the installer
 *  record the wizard keeps (for a game that came installed, a made-up one), the proposed name and the wait text. */
export function archiveInstall(s) {
  if (s.phase !== 'placed' || !s.outcome) return null;
  const o = s.outcome;
  const installer = o.kind === 'game'
    ? { file: s.plan.file, name: o.name, kind: 'unknown', silent: false, size: s.plan.unpacked_bytes, preinstalled: true }
    : o.info;
  return {
    job: o.job,
    pick: o.kind === 'game' ? o.program_rel : o.rel,
    installer,
    name: o.kind === 'game' ? o.name : s.plan.name,
    longWait: !!s.plan.long_wait,
  };
}

/** T82: the line of the Summary after an archive; the archive is never touched (no size, R8). */
export function summaryLine(s) {
  const file = s.plan?.file ?? s.file;
  if (!file) return null;
  return `The archive is still at ${file}. You can delete it now to free the space.`;
}
