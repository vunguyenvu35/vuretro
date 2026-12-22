// STEAM-1 slice 1: the page's view logic of Steam (no Svelte, no API: tested by node --test).
// Every string is the screen spec's (docs/03-design/STEAM-1/screen-spec.md section 7).

/** The Add games row's label for a `SteamStatus`; `null` when this build has no Steam (2.1). */
export function rowLabel(status) {
  if (!status?.available) return null;
  if (status.state === 'notSetUp' || status.state === 'incomplete') return 'Set up Steam…';
  if (status.state === 'settingUp') return 'Setting up Steam…';
  if (status.state === 'unavailable') return null;
  return 'Open Steam';
}

/** The row's tooltip (SM1t / SM3t). */
export function rowTitle(status) {
  return rowAction(status) === 'open'
    ? 'Install, update and uninstall games in Steam’s window. Installed games appear in your library by themselves.'
    : 'Play your Windows Steam games here. You sign in and install them in Steam’s own window.';
}

/** What the row does: open the dialog, or open Steam. */
export function rowAction(status) {
  return ['notSetUp', 'incomplete', 'settingUp'].includes(status?.state) ? 'dialog' : 'open';
}

/** SS1-SS5: the person's view of the setup. */
export const STEPS = [
  'Preparing a Windows for Steam',
  'Downloading Steam from Valve',
  'Installing Steam',
  'Starting Steam for the first time',
  'Sign in in Steam’s window',
];

/** The person's step (0-3) of a backend step (section 10). */
export function stepIndex(step) {
  return { download: 1, install: 2, firstStart: 3 }[step] ?? 0;
}

/** The detail under the current step: only the percentage the backend sent (SD8-SD10). */
export function stepDetail(step, percent) {
  const has = typeof percent === 'number';
  if (step === 'engine') return has ? `Getting the Windows engine: ${percent} %` : 'Getting the Windows engine';
  if (step === 'download') return has ? `${percent} %` : null;
  if (step === 'firstStart') return 'Steam updates itself first. This can take a few minutes.';
  return null;
}

/** The five rows of a dialog state: `{label, state: done|now|todo|fail, detail, percent}`. */
export function stepRows({ phase, step = null, percent = null, failedAt = 0 }) {
  const at = phase === 'working' ? stepIndex(step) : phase === 'signin' ? 4 : phase === 'ready' ? 5 : phase === 'failed' ? failedAt : -1;
  return STEPS.map((label, i) => {
    let state = i < at ? 'done' : i === at ? (phase === 'failed' ? 'fail' : 'now') : 'todo';
    if (at < 0) state = 'todo';
    const current = phase === 'working' && i === at;
    return {
      label,
      state,
      detail: current ? stepDetail(step, percent) : null,
      percent: current && typeof percent === 'number' ? percent : null,
    };
  });
}

/** The step a failed setup stopped at: by its kind, else the last step the backend reported. */
export function failedStepOf(issue, lastStep) {
  const byKind = { engineDownload: 0, noSpace: 0, installerDownload: 1, installerUnverified: 1, steamDidNotStart: 3, noWindow: 3 }[issue?.kind];
  return byKind ?? stepIndex(lastStep);
}

const MORE = ' The log below may say more.';

/** SF1-SF7: the notice of a failed setup. */
export function failure(issue, formatBytes) {
  const log = !!issue?.log;
  switch (issue?.kind) {
    case 'installerDownload':
      return { title: 'Steam could not be downloaded', line: 'Check the internet connection, then try again.' };
    case 'installerUnverified':
      return {
        title: 'The Steam installer did not pass the safety check',
        line: 'It was not run, and it was deleted. Try again later. If this keeps happening, Vuretro may need an update.',
      };
    case 'engineDownload':
      return { title: 'The Windows engine could not be downloaded', line: 'Check the internet connection, then try again.' };
    case 'steamDidNotStart':
      return { title: 'Steam closed right after it started', line: `Try again; setup picks up where it stopped.${log ? MORE : ''}` };
    case 'noWindow':
      return {
        title: 'Steam’s window did not appear',
        line: log ? 'Steam started but showed no window in time. Try again; the log below may say more.' : 'Steam started but showed no window in time. Try again.',
      };
    case 'noSpace': {
      const known = typeof issue.needed === 'number' && typeof issue.free === 'number';
      return {
        title: 'Not enough free space',
        line: known ? `Steam needs about ${formatBytes(issue.needed)} and ${formatBytes(issue.free)} is free. Free some space, then try again.` : 'Free some space, then try again.',
      };
    }
    default:
      return { title: 'Steam could not be installed', line: `Try again; setup picks up where it stopped.${log ? MORE : ''}` };
  }
}

/** The dialog state after `setup_steam` resolved. */
export function phaseAfterSetup(status) {
  return status?.state === 'ready' ? 'ready' : 'signin';
}

/** The dialog's state after a `steam-state` event: "sign in" moves to "ready" by itself when Steam
 * says it is ready (tech design 4.4); nothing else moves the dialog. */
export function phaseOnState(phase, status) {
  return phase === 'signin' && status?.state === 'ready' ? 'ready' : phase;
}

/** SD4s: slice 1 has no space figures before setup; the TA's worst case (4 GB + 1 GB engine). */
export const NEED_TEXT = 'Needs about 5 GB of free space, and more for games.';

/** SR3: the Disk space row. */
export function storageLabel(games) {
  if (!games) return 'Steam';
  return games === 1 ? 'Steam and 1 game' : `Steam and ${games} games`;
}

/** RC1-RC5: the Remove Steam confirmation, for `confirmDialog`. */
export function removeConfirm(bytes, games, formatBytes) {
  const warn =
    games >= 2
      ? `The ${games} games Steam installed here are deleted too, with the saves they keep on this Mac. Saves in Steam Cloud stay online. This cannot be undone.`
      : games === 1
        ? 'The game Steam installed here is deleted too, with the saves it keeps on this Mac. Saves in Steam Cloud stay online. This cannot be undone.'
        : '';
  return {
    title: 'Remove Steam?',
    message: `Steam for Windows and everything Vuretro set up for it will be deleted.\n• Gives back about ${formatBytes(bytes)}.\n• Steam is closed first.`,
    warn,
    note: 'Your Steam account and the games you own are not touched. You can set up Steam again at any time.',
    confirmLabel: 'Remove Steam',
    cancelLabel: 'Cancel',
    danger: true,
  };
}

/** The toasts of slice 1 (T1, T4-T11). */
export const T = {
  started: 'Starting Steam. Its window opens in a moment.',
  busy: 'Steam is already being set up.',
  removeWhileSetup: 'Steam is being set up. Stop the setup first, then remove Steam.',
  removed: (size) => `Steam was removed. Gave back ${size}.`,
  signIn: 'Steam is set up. Sign in in Steam’s window.',
  failed: 'Steam could not be set up. Open “Set up Steam…” in the Add games menu to see why.',
  stopped: 'Steam setup stopped. Set it up again at any time; it picks up where it stopped.',
  notStarted: 'Steam could not be started. Try again; if it keeps failing, remove Steam and set it up again.',
  notRemoved: 'Steam could not be removed completely. Try again.',
};

/** What a shown string must never carry (REQ-STEAM-24): lower case. */
export const RAW_MARKERS = ['http', '://', 'www.', 'err:', 'fixme:', 'exit code', 'crack', 's_api', '.dll', '.exe', 'c0000', 'steamclient', 'sha256', 'wineserver'];
