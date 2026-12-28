// STEAM-1 slice 1: the page's Steam state and actions (screen spec 2.1-2.4). The view rules are in
// steam.js (tested); this file only wires them to the API, the dialog and the toasts.
import { api } from './api.js';
import { toast, confirmDialog } from './ui.svelte.js';
import { formatBytes } from './layout.js';
import { openingStatus, pressSteam } from './steamOpening.svelte.js';
import { rowAction, failedStepOf, phaseAfterSetup, phaseOnState, removeConfirm, T } from './steam.js';

export const steam = $state({
  /** the last `SteamStatus`; null until known */
  status: null,
  /** the dialog is shown */
  open: false,
  /** the dialog's state: intro | working | signin | ready | failed */
  phase: null,
  step: null,
  percent: null,
  /** the `SteamIssue` of the last failed setup */
  issue: null,
  failedAt: 0,
  /** this page started the setup that runs */
  running: false,
  removing: false,
});

/** Where the focus goes back to when the dialog closes (the Add games "…" button). */
let returnTo = null;
let started = false;

/** Every status goes to the opening too (steamOpening.js), one by one: none may be missed. */
function setStatus(st) {
  if (st?.seq < steam.status?.seq) return; // an older one that arrived late (ADR-013)
  steam.status = st;
  openingStatus(st);
}

/** Listen to the changes of the status, then read it (once). */
export async function initSteam() {
  if (started) return;
  started = true;
  const listening = [
    api.onSteamState((s) => {
      setStatus(s);
      steam.phase = phaseOnState(steam.phase, s);
    }),
    api.onSteamSetupProgress((p) => {
      if (!p) return;
      steam.step = p.step;
      steam.percent = typeof p.percent === 'number' ? p.percent : null;
    }),
  ];
  await Promise.allSettled(listening); // a change between the reading and the listening would be lost
  await refreshSteam();
}

export async function refreshSteam() {
  try {
    setStatus(await api.steamStatus());
  } catch {
    setStatus(null);
  }
}

/** The Add games row was pressed. */
export function steamRow(button) {
  if (rowAction(steam.status) === 'open') {
    openSteam();
    button?.focus(); // the row that was pressed goes with its menu
    return;
  }
  returnTo = button ?? null;
  const settingUp = steam.running || steam.status?.state === 'settingUp';
  steam.phase = settingUp ? 'working' : steam.issue ? 'failed' : 'intro';
  steam.open = true;
}

export function closeSteamDialog() {
  steam.open = false;
  const back = returnTo;
  returnTo = null;
  back?.focus?.();
}

/** Set Steam up (the intro's button, and Try again). */
export async function setupSteam() {
  steam.running = true;
  steam.issue = null;
  steam.step = null;
  steam.percent = null;
  steam.phase = 'working';
  if (steam.status) setStatus({ ...steam.status, state: 'settingUp' });
  try {
    const status = await api.setupSteam();
    setStatus(status);
    steam.phase = phaseAfterSetup(status);
    if (!steam.open) toast(T.signIn, 'ok');
  } catch (e) {
    const issue = e && typeof e === 'object' ? e : { kind: 'other', log: null, logShown: null };
    if (issue.kind === 'cancelled') {
      steam.phase = null;
    } else if (issue.kind === 'busy') {
      toast(T.busy);
      steam.phase = 'working';
    } else {
      steam.issue = issue;
      steam.failedAt = failedStepOf(issue, steam.step);
      steam.phase = 'failed';
      if (!steam.open) toast(T.failed, 'error');
    }
  } finally {
    steam.running = false;
    await refreshSteam();
  }
}

/** Stop setup: at once, no question (nothing is deleted). */
export async function stopSteamSetup() {
  closeSteamDialog();
  try {
    await api.cancelSteamSetup();
  } catch {
    // nothing to stop
  }
  toast(T.stopped);
}

/** Open Steam: start it, or bring its window forward. The card, the failure and the notice follow from the status. */
export async function openSteam() {
  await pressSteam('open', () => api.openSteam());
  refreshSteam();
}

/** Show the log of a failed setup in Finder. */
export function revealSteamLog(path) {
  if (path) api.reveal(path).catch(() => {});
}

/** Remove Steam from Disk space; true when it was removed. */
export async function removeSteam(bytes) {
  if (steam.running || steam.status?.state === 'settingUp') {
    toast(T.removeWhileSetup);
    return false;
  }
  const games = steam.status?.games ?? 0;
  if (!(await confirmDialog(removeConfirm(bytes, games, formatBytes)))) return false;
  steam.removing = true;
  try {
    const { freed } = await api.removeSteam();
    toast(T.removed(formatBytes(freed)), 'ok');
    steam.issue = null;
    return true;
  } catch (e) {
    if (e?.kind === 'busy') toast(T.removeWhileSetup);
    else if (e?.kind !== 'cancelled') toast(T.notRemoved, 'error');
    return false;
  } finally {
    steam.removing = false;
    await refreshSteam();
  }
}
