import { api } from './api.js';
import { steam, refreshSteam } from './steam.svelte.js';
import { pressSteam, steamView } from './steamOpening.svelte.js';
import { iconWanted } from './pcIcons.js';
import { isAgainLine, noticeAfterSetup, retryRefusedText } from './baseRetry.js';
import { missingCovers, nextSorts, summarizeBios, summarizeImport, summarizeRemoval } from './library.js';
import { toast, toasts, confirmDialog, ctx, dlg } from './ui.svelte.js';
import { clampSidebar, parseSidebar } from './layout.js';
import { parseTab } from './settingsTabs.js';
import { settingsOriginFor } from './homeNav.js';
import { viewFromHash, escapeTarget, overlayOpen, inField, START_VIEW } from './shellNav.js';
import { home, homeInput, homeStatus } from './homeState.svelte.js';
import { messagePlace } from './dataNotices.js';
import { dataCards, dismissDataCard, folderLinkAnswered, folderUnlinked, linkingFolder } from './dataNotices.svelte.js';
import { backupCards, closeBackupCard } from './backupNotices.svelte.js';
import { launchStarts, escapeClosesCard } from './quickExit.js';
import { isSteamKey, createSteamPlays, pressSteamPlay, steamOpened } from './steamPlay.js';
import { steamKeys, addedToast } from './steamGames.js';
import { DEMO, RACE_LINE, alreadyOpen, applyPlaying, endPress, isWaitLine, refusal, startPress } from './playLock.js';

function readLayout() {
  try {
    return localStorage.getItem('vuretro.layout') === 'list' ? 'list' : 'grid';
  } catch {
    return 'grid';
  }
}

function readSidebar() {
  try {
    return parseSidebar(localStorage.getItem('vuretro.sidebar'));
  } catch {
    return parseSidebar(null);
  }
}

function readSettingsTab() {
  try {
    return parseTab(localStorage.getItem('vuretro.settingsTab'));
  } catch {
    return parseTab(null);
  }
}

function readFlag(key) {
  try {
    return localStorage.getItem(key) === '1';
  } catch {
    return false;
  }
}

function readSections() {
  try {
    const v = JSON.parse(localStorage.getItem('vuretro.sections') ?? '{}');
    return v && typeof v === 'object' ? v : {};
  } catch {
    return {};
  }
}

export const app = $state({
  sidebarW: readSidebar(), // px, dragged by the user
  view: START_VIEW, // library | home | native | cores | controls | macros | settings (never remembered: the app always starts on Home, UI-31)
  settingsOrigin: null, // 'home' while Settings is open and was opened from Home (so Back returns there); see homeNav.js
  overview: null,
  loaded: false,
  filter: 'all', // all | recent | favorites
  system: null, // system id or null
  collection: null, // collection name or null
  query: '',
  sorts: [{ key: 'recent', reverse: false }], // how the games are ordered: keys recent | az | system | size | played, the first the main one
  status: '', // '' | never | played | ready | blocked | duplicates: a filter next to the sidebar's
  layout: readLayout(), // grid | list
  selected: null, // game path
  renaming: null, // path of the game whose name is being edited in the detail panel
  busy: false,
  selecting: false, // choosing several games to remove at once
  picked: [], // paths of the chosen games
  capturing: false, // a key or button is being recorded on the Controls screen
  dialog: null, // 'about' | 'support' | 'restored': a small dialog over the page
  pcWizard: null, // the wizard that installs a Windows game, or changes the choices of one: { mode: 'install' | 'settings', game? }
  settingsTab: readSettingsTab(), // the tab of the Settings page (see settingsTabs.js); remembered
  scope: '', // system id the Settings and Controls screens edit; empty = all games
  downloading: null, // { core, percent } while Play fetches the core a game needs
  nativeFound: [], // installed native games not yet in the library: { id, name, exe, args }
  nativeCovers: {}, // pictures of the native games by id (data: URLs)
  nativeTools: [], // the tools Road Rash's build needs and this computer lacks
  preparing: null, // what a Windows game is doing before it starts the first time
  preparingPath: null, // the game that is being set up (the events carry no path)
  cardShown: false, // the setup card was shown in this run (the failure notice is read only then)
  retrying: false, // the setup is a retry of the Windows components (footnote, S4)
  baseNotice: null, // { reason } after a setup that could not add the Windows components
  baseFailed: {}, // path -> true while a failure of the base step is recorded (the menu item)
  quickExit: null, // the `quickExit` of the last game-exited while its card is shown (PC-QUICKEXIT-1, see quickExit.js)
  steamWait: null, // { id, path, title, since } while a Play press waits for Steam and the game it starts (STEAM-1, the wait card)
  launching: null, // { id, path, title } from a press of Play until its answer; { path, title, restored } when a reload found a game starting (playLock.js)
  dataWork: null, // 'backup' | 'restore' while the backend works on it, and after a restore until the page reloads
  playEpoch: 0, // counts presses, their answers and questions to the backend: an old overview says nothing about the open game
  playing: null, // the title of the game that is open, so it can be stopped from the app
  playingPath: null, // the key of the game that is open (STEAM-1: an open game is told by its key, not its title)
  nativeInstall: { running: false, step: '', log: [] }, // setting Road Rash up from the disc
  native: [], // games that are programs of their own: { id, name, exe, args }
  sidebarFolded: readFlag('vuretro.sidebarFolded'), // the sidebar is a rail of icons
  foldMoving: false,
  folded: readSections(), // sidebar groups the user closed: { systems: true }
  installing: {}, // core name -> percent while it downloads (here or from the Cores screen)
  coreUpdates: [], // installed cores that have a newer build on the server
  checkingUpdates: false,
});

const hash = typeof location !== "undefined" ? location.hash.slice(1).split(",") : [];
const hashView = viewFromHash(hash[0]); // for development only (#home); the packaged app has no hash
if (hashView) app.view = hashView;
export const startSelect = hash.includes("select");
if (["about", "support"].includes(hash[1])) app.dialog = hash[1]; // for development: #settings,support

/** Choose a tab of the Settings page and remember it (a failure to store is silent). */
export function setSettingsTab(tab) {
  app.settingsTab = parseTab(tab);
  try {
    localStorage.setItem('vuretro.settingsTab', app.settingsTab);
  } catch {
    /* remembering is a convenience */
  }
}

/** Open the Settings page, on `tab` when given (otherwise on the remembered one). */
export function openSettings(tab) {
  if (tab) setSettingsTab(tab);
  app.settingsOrigin = settingsOriginFor(app.view);
  app.view = 'settings';
}

/** Open Home (UI-09): it replaces the Library and the sidebar until the user leaves it. */
export function openHome() {
  app.view = 'home';
}

/**
 * Escape or the gamepad's B (sent as Escape): leave Home for the Library, or Settings for Home when it
 * was opened from there. Does nothing while a menu, dialog or the Controls capture is open, a text
 * field or a list has the focus, or another handler already used the key (see `escapeTarget`).
 */
export function escapeBack(e) {
  const t = e.target;
  const overlay = overlayOpen({
    menu: ctx.open, confirm: dlg.open, dialog: !!app.dialog || steam.open, wizard: !!app.pcWizard, capturing: app.capturing,
    view: app.view, homeSearch: home.searchOpen, homeRename: !!home.renaming, homeSystem: home.systemOpen,
  });
  // the quick-exit card is a layer: the first Escape (or B) closes it and does nothing else (PC-QUICKEXIT-1, D-5 = A)
  if (escapeClosesCard({ key: e.key, defaultPrevented: e.defaultPrevented, overlayOpen: overlay, inField: inField(t), shown: !!app.quickExit && !steamView.now.hideMessage || !!messageNow() })) {
    e.preventDefault();
    closeMessage();
    return;
  }
  const to = escapeTarget({
    view: app.view,
    origin: app.settingsOrigin,
    key: e.key,
    defaultPrevented: e.defaultPrevented,
    overlayOpen: overlay,
    inField: inField(t),
  });
  if (!to) return;
  e.preventDefault();
  app.view = to;
}

/**
 * What has the place of the message card, see `messagePlace`: a data notice (SEC-AUDIT-1.3), a card about a
 * backup or a restore (it has a `code`), 'message' for `app.quickExit`, or null.
 * `behind`: also when a Steam card of Home stands before it.
 */
export function messageNow({ behind = false } = {}) {
  return messagePlace({
    cards: dataCards({ loaded: app.loaded, linked: !!app.overview?.rom_dir, dataDir: app.overview?.data_dir ?? '' }),
    message: !!app.quickExit,
    own: backupCards()[0] ?? null,
    hidden: !behind && steamView.now.hideMessage,
    demoOnEmptyHome: app.view === 'home' && homeStatus.state === 'empty' && !!app.playing,
  });
}

/** X or Escape on the card that is there. */
export function closeMessage() {
  const at = messageNow();
  if (at === 'message') app.quickExit = null;
  else if (at?.code) closeBackupCard(at);
  else if (at) dismissDataCard(at);
}

/** A click on the heading of a sort: see `nextSorts`. With `add` (Shift) it joins the sorts already there. */
export function setSort(key, { add = false } = {}) {
  app.sorts = nextSorts(app.sorts, key, { add });
}

export function setLayout(layout) {
  app.layout = layout;
  try {
    localStorage.setItem('vuretro.layout', layout);
  } catch {
    /* remembering the choice is a convenience only */
  }
}

/** Preview images (data URLs) by game path. */
export const covers = $state({});

export async function loadCovers(paths) {
  if (!paths.length) return;
  try {
    Object.assign(covers, await api.covers(paths));
  } catch {
    /* previews are optional */
  }
}

/**
 * UI-PCART: the exe icons of Windows games by path: a data URL, `null` (no usable icon, final) or no entry (not known yet). A cover
 * you chose always wins over an icon (the tile decides), and removing it brings the icon back.
 */
export const icons = $state({});

export async function loadIcons(paths) {
  if (!paths.length) return;
  try {
    Object.assign(icons, await api.pcIcons(paths));
  } catch {
    /* icons are optional */
  }
}

let identifying = false;
/** Look games up in the DAT files in the background; names show up on the next refresh. */
async function identifyLater() {
  const ov = app.overview;
  if (identifying || !ov?.dat_entries || ov.games.every((g) => g.identified)) return;
  identifying = true;
  try {
    if ((await api.identifyGames()) > 0) {
      app.overview = await api.overview();
    }
    if (app.overview?.fetch_art) api.fetchArt().catch(() => {});
  } catch {
    /* names are optional */
  }
  identifying = false;
}

/** Add DAT files (No-Intro / Redump) so games get official names. */
export async function importDats(paths) {
  if (!paths?.length) return;
  const results = await api.importDats(paths);
  const bad = results.filter((r) => !r.ok);
  toast(
    [...results.filter((r) => r.ok).map((r) => `✓ ${r.message}`), ...bad.map((r) => `✕ ${r.source.split(/[\\/]/).pop()}: ${r.message}`)].join("\n"),
    bad.length ? 'error' : 'info',
  );
  await refresh();
}

/*
 * Previews are read and made only for the games on screen (plus the one in the hero and the
 * details panel), so a library of hundreds does not start hundreds of background runs. A game
 * that already has a picture (downloaded, chosen, or made before) just shows it; the others
 * are made one at a time, and scrolling elsewhere makes the backend drop what was waiting.
 */
const onScreen = new Set(); // paths of the cards that are in view or about to be
let pinned = []; // the hero and the details panel
let coverTimer;

/** A card scrolled into view (or out of it). */
export function setOnScreen(path, yes) {
  if (!path) return;
  if (yes) onScreen.add(path);
  else onScreen.delete(path);
  scheduleCovers();
}

/** Games that must have a picture whether or not their card is in view. */
export function pinCovers(paths) {
  pinned = paths.filter(Boolean);
  scheduleCovers();
}

/** Look at what is on screen soon, not on every scroll event. */
export function scheduleCovers() {
  clearTimeout(coverTimer);
  coverTimer = setTimeout(requestCovers, 200);
}

async function requestCovers() {
  const byPath = new Map((app.overview?.games ?? []).map((g) => [g.path, g]));
  const games = [...new Set([...pinned, ...onScreen])].map((p) => byPath.get(p)).filter(Boolean);
  await loadCovers(games.filter((g) => !(g.path in covers)).map((g) => g.path));
  // an empty list is a request too: it drops what was still waiting
  api.generateCovers(missingCovers(games, covers).map((g) => ({ path: g.path, system: g.system }))).catch(() => {});
  // the Windows games that are not known yet: read what is kept, then ask the backend for the rest (it answers with `icons-updated`)
  const win = iconWanted(games, icons);
  if (!win.length) return;
  await loadIcons(win.map((g) => g.path));
  api.generatePcIcons(iconWanted(win, icons).map((g) => g.path)).catch(() => {});
}

const coreName = (core) => core.replace(/_libretro$/, '');

/** Download or update one core, showing its progress in `app.installing`. `true` when it was installed. */
export async function installCore(core, { quiet = false } = {}) {
  if (core in app.installing) return false;
  app.installing[core] = 0;
  try {
    await api.installCore(core);
    app.coreUpdates = app.coreUpdates.filter((c) => c !== core);
    if (!quiet) toast(`Installed ${coreName(core)}`, 'info');
    return true;
  } catch (e) {
    // a download started elsewhere (Play, an earlier visit) is still running: not an error
    if (String(e).includes('already being')) return false;
    toast(`${coreName(core)}: ${e}`, 'error');
    return false;
  } finally {
    delete app.installing[core];
    refresh();
  }
}

/** Download the cores of the systems that are on and missing, one after the other. */
export async function installMissingCores({ withRuntime = true, includeOff = true } = {}) {
  let list = [];
  try {
    list = await api.missingCores(includeOff);
  } catch {
    return;
  }
  if (!withRuntime) list = list.filter((c) => c !== 'wine'); // Wine is a big download of its own
  let done = 0;
  for (const core of list) if (await installCore(core, { quiet: true })) done++;
  if (done) toast(`Installed ${done} core${done === 1 ? '' : 's'}`, 'info');
}

/** Ask the server which installed cores have a newer build. `quiet` keeps errors and "all up to date" silent. */
export async function checkCoreUpdates({ quiet = false } = {}) {
  if (app.checkingUpdates) return;
  app.checkingUpdates = true;
  try {
    app.coreUpdates = await api.coreUpdates();
    if (!quiet) toast(app.coreUpdates.length ? `${app.coreUpdates.length} core update${app.coreUpdates.length === 1 ? '' : 's'} available` : 'All cores are up to date', 'info');
  } catch (e) {
    if (!quiet) toast(String(e), 'error');
  } finally {
    app.checkingUpdates = false;
  }
}

/** Update the cores that have a newer build, one after the other. */
export async function updateCores() {
  for (const core of [...app.coreUpdates]) await installCore(core, { quiet: true });
  toast(app.coreUpdates.length ? 'Some cores could not be updated' : 'Cores updated', app.coreUpdates.length ? 'error' : 'info');
}

let startedChores = false;
/** Once, after the library first shows: fetch missing cores if the user asked, and look for updates. */
function startCoreChores() {
  if (startedChores || !app.overview) return;
  startedChores = true;
  setTimeout(async () => {
    if (app.overview?.auto_install_cores) await installMissingCores({ withRuntime: false, includeOff: false });
    checkCoreUpdates({ quiet: true });
  }, 3000);
}

const RECHECK_MS = 5000;
let playRecheck = 0;
/** Ask once more in a moment: a game that no press of this page waits for only shows in the overview. */
function recheckPlaying() {
  clearTimeout(playRecheck);
  playRecheck = setTimeout(refresh, RECHECK_MS);
}
export async function refresh() {
  const epoch = ++app.playEpoch;
  try {
    const overview = await api.overview();
    app.overview = overview;
    applyPlaying(app, overview, epoch);
    identifyLater();
    if (startSelect && !app.selected) app.selected = app.overview.games.find((g) => g.blocked)?.path ?? app.overview.games[0]?.path ?? null;
  } catch (e) {
    toast(String(e), 'error');
  }
  if (app.launching?.restored) recheckPlaying();
  app.loaded = true;
  startCoreChores();
  loadNative();
  scheduleCovers();
}

function report(results) {
  const { text, failed } = summarizeImport(results);
  toast(text, failed ? 'error' : 'info');
}

/** Copy ROM files (or every ROM in the given folders) into the app's library. */
export async function importRoms(paths) {
  if (!paths?.length) return;
  app.busy = true;
  try {
    report(await api.importRoms(paths, app.system));
  } catch (e) {
    toast(String(e), 'error');
  }
  await refresh();
  app.busy = false;
}
export async function pickRomFiles() {
  await importRoms(await api.pickFiles('Choose ROM files to import'));
}
export async function pickRomFolder() {
  const dir = await api.pickFolder('Choose a folder to import ROMs from');
  if (dir) await importRoms([dir]);
}

/** Optional: also read ROMs in place from a folder (nothing is copied). */
export async function linkFolder() {
  const dir = await api.pickFolder('Choose a folder to read ROMs from');
  if (!dir) return;
  linkingFolder();
  try {
    await api.setRomDir(dir);
  } finally {
    await folderLinkAnswered();
  }
  app.busy = true;
  await refresh();
  app.busy = false;
  toast(`Reading ROMs from ${dir}`);
}
export async function unlinkFolder() {
  await api.setRomDir(null);
  folderUnlinked();
  await refresh();
  toast('Folder unlinked. Imported games stay in the library.');
}
export async function removeRom(game) {
  try {
    await api.removeRom(game.path);
    toast(`Removed ${game.title} from the library`);
  } catch (e) {
    toast(String(e), 'error');
  }
  await refresh();
}

/** Remove several imported games at once. Linked-folder games are never deleted. */
export async function removeMany(games) {
  if (!games.length) return;
  try {
    const results = await api.removeRoms(games.map((g) => g.path));
    const { text, failed } = summarizeRemoval(results);
    toast(text, failed ? 'error' : 'info');
  } catch (e) {
    toast(String(e), 'error');
  }
  app.picked = [];
  app.selecting = false;
  await refresh();
}

/** Make a patched copy of a game from an IPS, UPS or BPS patch the user picks. */
export async function applyPatch(game) {
  const files = await api.pickFiles('Choose a patch (.ips, .ups or .bps)');
  const patch = files?.[0];
  if (!patch) return;
  app.busy = true;
  try {
    report([await api.applyPatch(game.path, patch)]);
  } catch (e) {
    toast(String(e), 'error');
  }
  await refresh();
  app.busy = false;
}

export async function toggleFavorite(game) {
  await api.toggleFavorite(game.path);
  refresh();
}

/**
 * Give a game a name of its own in the library; an empty name or `null` gives its original
 * one back. Throws when the name is refused (too long), so the dialog can say so.
 */
export async function renameGame(game, name) {
  await api.renameGame(game.path, name);
  await refresh();
}

/** Empty the Recent list. The games, their play time and saves stay. */
export async function clearRecent() {
  try {
    await api.clearRecent();
    toast('Recent list cleared');
  } catch (e) {
    toast(String(e), 'error');
  }
  await refresh();
}

let warnedNoPad = false;

/**
 * A Windows game reads its gamepad once, when it starts: one that is connected afterwards is not
 * seen. So when none is connected, say so before the game opens (once for each run of the app,
 * so a player on the keyboard is not nagged).
 */
async function warnIfNoPad(game) {
  if (warnedNoPad || game.system !== 'windows') return;
  try {
    if ((await api.controls()).pads.length) return;
  } catch {
    return; // not knowing is not a reason to warn
  }
  warnedNoPad = true;
  toast('No gamepad is connected. A Windows game only looks for one when it opens: connect your gamepad first, then start the game again.', 'info', 9000);
}

/** A line of `pc-preparing`: the card shows, a new setup removes the notice, the "again" line sets the footnote. */
export function onPreparing(line) {
  app.preparing = line;
  if (line && line !== 'Starting') {
    app.cardShown = true;
    app.baseNotice = null;
    if (isAgainLine(line)) app.retrying = true;
  }
}

/** `pc-prepared`: the card goes; the notice is read once if this run showed the card and ran a base step. */
export async function onPrepared(payload) {
  const [cardShown, path] = [app.cardShown, app.preparingPath];
  // after a reload no press waits for this set-up: its game opens now or in a moment
  if (!app.retrying && (!app.launching || app.launching.restored)) {
    refresh().then(() => {
      setTimeout(refresh, 1000);
      recheckPlaying();
    });
  }
  app.preparing = null;
  app.retrying = false;
  app.cardShown = false;
  const got = await noticeAfterSetup({ payload, cardShown, path, readStatus: api.pcBaseStatus });
  if (!got) return;
  app.baseFailed[path] = got.failed;
  app.baseNotice = got.failed ? { reason: got.reason } : null;
}

/** Whether a failure of the base step is recorded for this game (and the menu item shows). */
export async function baseFailedOf(game) {
  try {
    const status = await api.pcBaseStatus(game.path);
    app.baseFailed[game.path] = status.failed.length > 0;
  } catch {
    // no answer: the item stays as it was
  }
  return !!app.baseFailed[game.path];
}

/** "Retry Windows components": at once, with the setup card; the game is not started. */
export async function retryBase(game) {
  app.baseNotice = null;
  app.preparingPath = game.path;
  app.cardShown = false;
  app.retrying = true;
  try {
    await api.retryPcBase(game.path);
  } catch (e) {
    toast(retryRefusedText(e), 'error');
  } finally {
    app.retrying = false;
  }
}

/**
 * Whether Play may go on for the game of `key`: not while another is open or starting (PLAY-LOCK-01). Says why in one plain
 * line, not again while that line is on the screen; the busy game's own Play says nothing.
 */
function mayPlay(key) {
  const no = refusal(app, key);
  if (no?.line) sayOnce(no.line);
  return !no;
}
const sayOnce = (line) => toasts.some((t) => t.text === line) || toast(line);
/** A launch the backend refused or could not do. */
const launchFailed = (e) => (alreadyOpen(e) ? sayOnce(RACE_LINE) : isWaitLine(e) ? sayOnce(e) : toast(String(e), 'error'));

export async function play(game, slot = null) {
  if (!mayPlay(game.path)) return;
  if (game.blocked) return toast(game.blocked, 'error');
  if (isSteamKey(game.path)) return playSteam(game);
  launchStarts(app);
  app.baseNotice = null;
  app.preparingPath = game.path;
  const press = startPress(app, game.path, game.title);
  warnIfNoPad(game);
  try {
    await api.launchGame(game.path, slot);
    endPress(app, press, true);
    toast(`Started ${game.title}`);
  } catch (e) {
    endPress(app, press, false);
    launchFailed(e);
  } finally {
    app.downloading = null;
  }
  refresh();
}

const steamPlays = createSteamPlays();

/**
 * Play through Steam (STEAM-1 2.7, 2.8): a press on the game being waited for does nothing; the wait card belongs to its
 * own press; a failure is its card or toast (busy worded by its cause), never the raw answer.
 */
async function playSteam(game) {
  launchStarts(app);
  const press = startPress(app, game.path, game.title);
  warnIfNoPad(game);
  const r = await pressSteamPlay(game, {
    state: app,
    plays: steamPlays,
    launch: () => api.launchGame(game.path),
    // Steam is being set up (slice 1's state): T14, nothing is asked of the backend
    settingUp: () => steam.running || steam.status?.state === 'settingUp',
  });
  endPress(app, press, r.ok);
  if (r.ok) {
    steamOpened(app, game);
    toast(`Started ${game.title}`);
  } else if (r.failure?.toast) {
    toast(r.failure.toast, r.failure.tone);
  } else if (r.failure?.card) {
    app.quickExit = { game: game.path, steamFailure: r.failure.card, log: r.failure.card.log };
  } else if (r.raw != null) {
    toast(String(r.raw), 'error');
  }
  refresh();
}

/** STEAM-1: Steam's manifests changed (`steam-games-changed`): reload, and say which games Steam added (T3, T3b). */
export async function steamGamesChanged() {
  const before = app.overview ? steamKeys(app.overview.games) : null;
  await refresh();
  const text = addedToast(before, app.overview?.games);
  if (text) toast(text);
}

/**
 * "Uninstall in Steam…" (STEAM-1 2.6): Steam asks the person in its window; vuretro deletes nothing. A Steam that has to be
 * started first shows the opening card (STEAM-STARTING-1), else the toast T2.
 */
export async function uninstallSteam(game) {
  // VST-62g: the page's Steam state (slice 1), as the Add games row reads it
  const issue = await pressSteam('uninstall', () => api.steamUninstallGame(game.path), () => ({ game, settingUp: steam.running || steam.status?.state === 'settingUp' }));
  refreshSteam();
  // Steam does not list it any more: the library catches up
  if (issue?.kind === 'notInstalled') refresh();
}

/** Run the installer of the disc of a Windows game; Play then starts what it installed. */
export async function runInstaller(game) {
  try {
    toast('The installer opens in its own window: follow it, then close it');
    const program = await api.runPcInstaller(game.path);
    toast(`Installed ${program}: press Play to start it`);
  } catch (e) {
    toast(String(e), 'error');
  }
  refresh();
}

/** Open a tool of Wine (registry editor, configuration, command prompt, task manager) in the Windows of a game. */
export async function pcTool(game, tool) {
  try {
    await api.runPcTool(game.path, tool);
  } catch (e) {
    toast(String(e), 'error');
  }
}

/** Show a folder of the Windows of a game in Finder: `c-drive`, `game` or `data`. */
export async function openPcFolder(game, which) {
  try {
    await api.openPcFolder(game.path, which);
  } catch (e) {
    toast(String(e), 'error');
  }
}

/** Open the wizard that installs a Windows game from its installer. */
export function openPcWizard() {
  app.pcWizard = { mode: 'install' };
}

/** Open the choices of a Windows game that is in the library (its Windows version, libraries, engine...). */
export function openPcSettings(game) {
  app.pcWizard = { mode: 'settings', game };
}

export function closePcWizard() {
  app.pcWizard = null;
}

export async function loadNative() {
  try {
    app.native = await api.nativeGames();
    app.nativeFound = await api.foundNativeGames();
    app.nativeCovers = await api.nativeCovers();
    app.nativeTools = await api.nativeToolsMissing().catch(() => []);
  } catch (e) {
    toast(String(e), 'error');
  }
}

/** Add a program to the library as a game of its own. Resolves to true when it was added. */
export async function addNative(name, exe, args, cover = null) {
  try {
    const game = await api.addNativeGame(name, exe, args, cover);
    toast(`Added ${game.name}`);
    await loadNative();
    return true;
  } catch (e) {
    toast(String(e), 'error');
    return false;
  }
}

/** Take in a line of what the installer prints. */
export function installLine(line) {
  const log = app.nativeInstall.log;
  log.push(String(line));
  if (log.length > 200) log.splice(0, log.length - 200);
  // the steps are announced as "1/4 ..."
  if (/^\d\/\d /.test(line)) app.nativeInstall.step = String(line);
}

async function runInstall(job, done) {
  if (app.nativeInstall.running) return;
  app.nativeInstall = { running: true, step: '', log: [] };
  try {
    await job();
    toast(done);
  } catch (e) {
    toast(String(e), 'error');
    installLine(`Failed: ${e}`);
  } finally {
    app.nativeInstall.running = false;
  }
  await loadNative();
}

/** Install the tools the build needs (Homebrew on a Mac). */
export const installTools = () => runInstall(() => api.installNativeTools(), 'The tools are installed');

/** Build Road Rash from its source and read the game's data from the user's disc. */
export const installRoadRash = (disc) => runInstall(() => api.installRoadRash(disc), 'Road Rash is ready: press Play');

export async function removeNative(game) {
  const yes = await confirmDialog({
    title: `Remove ${game.name}?`,
    message: 'It leaves the library. The program and its files stay where they are.',
    confirmLabel: 'Remove',
    danger: true,
  });
  if (!yes) return;
  await api.removeNativeGame(game.id);
  await loadNative();
}

export async function playNative(game) {
  const key = `native:${game.id}`;
  if (!mayPlay(key)) return;
  launchStarts(app);
  const press = startPress(app, key, game.name);
  try {
    await api.launchNative(game.id);
    endPress(app, press, true);
    toast(`Started ${game.name}`);
  } catch (e) {
    endPress(app, press, false);
    launchFailed(e);
  }
  refresh();
}

export async function runDemo() {
  if (!mayPlay(null)) return;
  launchStarts(app);
  const press = startPress(app, null, DEMO);
  try {
    await api.launchDemo();
    endPress(app, press, true);
    toast('Demo started: arrow keys move the square, Esc quits');
  } catch (e) {
    endPress(app, press, false);
    launchFailed(e);
  }
  refresh();
}

/** Copy BIOS files into the app's system folder. */
export async function importBios(paths) {
  if (!paths?.length) return;
  const { text, failed } = summarizeBios(await api.importBios(paths));
  toast(text, failed ? 'error' : 'info');
  refresh();
}

/** Actions from the native menu bar (see build_menu in src-tauri). */
export async function handleMenu(id) {
  const library = (filter) => {
    app.view = 'library';
    app.filter = filter;
    app.system = null;
  };
  switch (id) {
    case 'import-roms': return pickRomFiles();
    case 'import-folder': return pickRomFolder();
    case 'import-bios': return importBios(await api.pickFiles('Choose BIOS files'));
    case 'link-folder': return linkFolder();
    case 'unlink-folder': return unlinkFolder();
    case 'run-demo': return runDemo();
    case 'view-home': return openHome();
    case 'view-library': return library('all');
    case 'view-recent': return library('recent');
    case 'view-favorites': return library('favorites');
    case 'view-cores': return (app.view = 'cores');
    case 'view-controls': return (app.view = 'controls');
    case 'view-settings': return openSettings();
    case 'refresh': return refresh();
    case 'help-about': return (app.dialog = 'about');
    case 'help-support': return (app.dialog = 'support');
    case 'find':
      if (app.view === 'home') return homeInput.find?.(); // Home filters its own shelf (R43), never the Library's search
      app.view = 'library';
      await new Promise((r) => setTimeout(r, 50));
      document.querySelector('input[aria-label="Search games"]')?.focus();
  }
}

/** Let the user pick a picture for a game's cover. */
export async function chooseCover(game) {
  const image = await api.pickImage();
  if (!image) return;
  try {
    await api.setCustomArt(game.path, image);
    await loadCovers([game.path]);
  } catch (e) {
    toast(String(e), 'error');
  }
}

/** Remove downloaded or chosen art; the screenshot preview (if any) comes back. */
export async function resetCover(game) {
  await api.clearArt(game.path);
  delete covers[game.path];
  await loadCovers([game.path]);
  await loadIcons([game.path]);
  scheduleCovers();
}

/** Set the sidebar width (px); `save` also remembers it for the next start. */
export function setSidebarWidth(width, save = false) {
  app.sidebarW = clampSidebar(width, typeof window === 'undefined' ? Infinity : window.innerWidth);
  if (!save) return;
  try {
    localStorage.setItem('vuretro.sidebar', String(app.sidebarW));
  } catch {
    /* a width that is not remembered is fine */
  }
}

/** Throw away every preview picture and make them again (chosen or downloaded art stays). */
export async function regenerateCovers() {
  const ok = await confirmDialog({
    title: 'Make all previews again?',
    message: 'Every preview picture is deleted and made again in the background. Cover art you chose or downloaded is kept.',
    confirmLabel: 'Make again',
  });
  if (!ok) return;
  const n = await api.regeneratePreviews();
  for (const k of Object.keys(covers)) delete covers[k];
  scheduleCovers();
  toast(`${n} previews are being made again`);
}

/** Fold the sidebar to a rail of icons, or open it again; remembered for the next start. */
export function toggleSidebar() {
  app.sidebarFolded = !app.sidebarFolded;
  app.foldMoving = true; // the width eases while it folds, and only then (dragging must not lag)
  setTimeout(() => (app.foldMoving = false), 260);
  try {
    localStorage.setItem('vuretro.sidebarFolded', app.sidebarFolded ? '1' : '0');
  } catch {
    /* not remembered: fine */
  }
}

/** Close or open one group of the sidebar (Library, Systems...); remembered. */
export function toggleSection(name) {
  app.folded[name] = !app.folded[name];
  try {
    localStorage.setItem('vuretro.sections', JSON.stringify(app.folded));
  } catch {
    /* not remembered: fine */
  }
}
