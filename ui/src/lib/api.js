// The only door from the UI to the backend: one function per Tauri command. In a plain
// browser (no Tauri) the calls are answered by `mock.js` so the UI can be developed.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { open, save } from '@tauri-apps/plugin-dialog';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { mock, DEFAULT_GAME, mockArchiveListen, mockGameExitedListen, mockSteamProgressListen, mockSteamStateListen, mockPreparingListen, mockPreparedListen, mockCoreDownloadingListen, mockDataNoticeListen } from './mock.js';
import { launchCall } from './steamPlay.js';
import { pickerOptions } from './pcarchive.js';
import { withSteamLocks } from './steamGames.js';

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

const call = (cmd, args = {}) => (inTauri ? invoke(cmd, args) : mock[cmd](args));
/** Subscribe to a backend event; outside Tauri there are none. */
const on = (event, fn) => (inTauri ? listen(event, (e) => fn(e.payload)) : Promise.resolve(() => {}));

export const api = {
  // library
  // a game Steam is updating is locked with its reason (STEAM-1 U1), so every Play path already refuses it
  overview: () => call('get_overview').then(withSteamLocks),
  setRomDir: (path) => call('set_rom_dir', { path }),
  setSystemEnabled: (id, enabled) => call('set_system_enabled', { id, enabled }),
  setSystemCore: (id, core) => call('set_system_core', { id, core }),
  importDats: (paths) => call('import_dats', { paths }),
  identifyGames: () => call('identify_games'),
  setTags: (path, tags) => call('set_tags', { path, tags }),
  renameGame: (path, name) => call('rename_game', { path, name }),
  clearRecent: () => call('clear_recent'),
  setGameCore: (path, core) => call('set_game_core', { path, core }),
  resetMameInputs: (path) => call('reset_mame_inputs', { path }),
  setFetchArt: (enabled) => call('set_fetch_art', { enabled }),
  cheats: (path) => call('get_cheats', { path }),
  setCheats: (path, text) => call('set_cheats', { path, text }),
  fetchArt: () => call('fetch_art'),
  setCustomArt: (path, image) => call('set_custom_art', { path, image }),
  setScreenscraper: (user, password) => call('set_screenscraper', { user, password }),
  clearArt: (path) => call('clear_art', { path }),
  regeneratePreviews: () => call('regenerate_previews'),
  openUrl: (url) => call('open_url', { url }),
  /** the newer version ({version, current, notes}), or null when this is the latest */
  checkUpdate: () => call('check_update'),
  installUpdate: () => call('install_update'),
  async appVersion() {
    if (!inTauri) return '0.0.0-dev';
    const { getVersion } = await import('@tauri-apps/api/app');
    return getVersion();
  },
  async pickImage() {
    if (!inTauri) return null;
    const r = await open({ multiple: false, title: 'Choose a cover image', filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg'] }] });
    return r || null;
  },
  // backup and export
  createBackup: (dest, saves, covers) => call('create_backup', { dest, saves, covers }),
  inspectBackup: (src) => call('inspect_backup', { src }),
  restoreBackup: (src) => call('restore_backup', { src }),
  exportLibrary: (dest) => call('export_library', { dest }),
  /** Ask where to save a file; `null` when the user cancels (or outside the app). */
  async pickSavePath(title, defaultPath, extension, label) {
    if (!inTauri) return globalThis.mockBackup?.dest ?? null; // ui-shots
    return (await save({ title, defaultPath, filters: [{ name: label, extensions: [extension] }] })) || null;
  },
  async pickBackupFile() {
    if (!inTauri) return globalThis.mockBackup?.src ?? null;
    return (await open({ multiple: false, title: 'Choose a Vuretro backup', filters: [{ name: 'Vuretro backup', extensions: ['zip'] }] })) || null;
  },
  installCore: (core) => call('install_core', { core }),
  setAutoInstallCores: (enabled) => call('set_auto_install_cores', { enabled }),
  setPcRawGamepads: (raw) => call('set_pc_raw_gamepads', { raw }),
  missingCores: (includeOff) => call('missing_cores', { includeOff }),
  coreUpdates: () => call('core_updates'),
  coreOptions: (core) => call('get_core_options', { core }),
  setCoreOptions: (core, overrides) => call('set_core_options', { core, overrides }),
  toggleFavorite: (path) => call('toggle_favorite', { path }),
  importBios: (paths) => call('import_bios', { paths }),
  importRoms: (paths, system = null) => call('import_roms', { paths, system }),
  applyPatch: (rom, patch) => call('apply_patch', { rom, patch }),
  removeRom: (path) => call('remove_rom', { path }),
  removeRoms: (paths) => call('remove_roms', { paths }),
  reveal: (path) => call('reveal_path', { path }),
  // STEAM-1 slice 2: Steam games in the library
  /** Hand "Uninstall in Steam…" to Steam; rejects with a SteamIssue `{kind, log, logShown}`. */
  steamUninstallGame: (key) => call('steam_uninstall_game', { key }),
  /** Steam's manifests changed: the page reloads the overview. */
  onSteamGamesChanged: (fn) => on('steam-games-changed', fn),

  // running games
  /** a Steam game (`steam:<appid>`) is played through Steam (`play_steam_game`, STEAM-1); every other game by `launch_game` */
  launchGame: (path, slot = null) => { const c = launchCall(path, slot); return call(c.cmd, c.args); },
  stopGame: () => call('stop_game'),
  runPcInstaller: (path) => call('run_pc_installer', { path }),
  /** try the failed Windows components of a game again now (same pc-preparing / pc-prepared events as a launch) */
  retryPcBase: (path) => call('retry_pc_base', { path }),
  /** {failed: [{verb, cause}], log: bool} */
  pcBaseStatus: (path) => call('pc_base_status', { path }),
  runPcTool: (path, tool) => call('run_pc_tool', { path, tool }),
  pcDrives: (path) => call('pc_drives', { path }),
  openPcFolder: (path, which) => call('open_pc_folder', { path, which }),
  // installing Windows games (the wizard) and the settings of a game
  pcOptions: () => call('pc_options'),
  /** the programs that can be started for a Windows game: [{ path, size, helper }], the likeliest first */
  pcPrograms: (path) => call('pc_programs', { path }),
  pcProgramFromFile: (path, file) => call('pc_program_from_file', { path, file }),
  pcFolderPath: (path, which) => call('pc_folder_path', { path, which }),
  async pickProgramFile(defaultPath) {
    if (!inTauri) return '/game/other.exe';
    return (await open({ multiple: false, title: 'Choose the program to start', defaultPath: defaultPath || undefined, filters: [{ name: 'Program', extensions: ['exe', 'bat', 'com', 'lnk'] }] })) || null;
  },
  pcProfile: (path) => call('get_pc_profile', { path }),
  setPcProfile: (path, profile) => call('set_pc_profile', { path, profile }),
  pcEngines: () => call('pc_engines'),
  addPcEngine: (folder) => call('add_pc_engine', { folder }),
  autoImportGptk: () => call('auto_import_gptk'),
  importGptk: (source) => call('import_gptk', { source }),
  removePcEngine: (id) => call('remove_pc_engine', { id }),
  storageReport: () => call('storage_report'),
  // STEAM-1 (INTERFACE-SPEC 2.8): `SteamStatus` = {available, state, games, and ADR-013's seq, opening, openEnd, engineNotice}; errors are `SteamIssue` = {kind, needed?, free?, log, logShown}
  steamStatus: () => call('steam_status'),
  setupSteam: () => call('setup_steam'),
  cancelSteamSetup: () => call('cancel_steam_setup'),
  openSteam: () => call('open_steam'),
  /** ADR-013: notice B was drawn (`'notice'`, null), or the failure card was closed or replaced (`'failure'`, the opening's id) */
  steamSignShown: (sign, id) => call('steam_sign_shown', { sign, id }),
  /** {bytes} */
  steamSpace: () => call('steam_space'),
  /** {freed} */
  removeSteam: () => call('remove_steam'),
  cleanStorage: (name) => call('clean_storage', { name }),
  setPcInstallAgreed: (agreed) => call('set_pc_install_agreed', { agreed }),
  inspectPcInstaller: (file) => call('inspect_pc_installer', { file }),
  installPcGame: (file, profile) => call('install_pc_game', { file, profile }),
  cancelPcInstall: (name) => call('cancel_pc_install', { name }),
  // WIZ-ARCHIVE: an archive is looked into, unpacked into a staging folder, and installed from there
  inspectPcArchive: (file) => call('inspect_pc_archive', { file }),
  unpackPcArchive: (file, name) => call('unpack_pc_archive', { file, name }),
  /** the answer to the outcome `ask`: the `rel` of one of its rows */
  resolvePcArchive: (job, choice) => call('resolve_pc_archive', { job, choice }),
  cancelPcArchive: () => call('cancel_pc_archive'),
  discardPcArchive: (job) => call('discard_pc_archive', { job }),
  installPcArchive: (job, pick, profile) => call('install_pc_archive', { job, pick, profile }),
  /** `formats`: the `archive_formats` of `pc_options`; none, and the chooser is the old one. */
  async pickInstaller(formats = []) {
    if (!inTauri) return mock.pick_installer_file();
    const o = pickerOptions(formats);
    return (await open({ multiple: false, title: o.title, filters: [{ name: o.filterName, extensions: o.extensions }] })) || null;
  },
  saveSlots: (path) => call('get_save_slots', { path }),
  slotThumbnail: (path, slot) => call('get_slot_thumbnail', { path, slot }),
  launchDemo: () => call('launch_demo'),
  // native games: programs of their own, started as they are (no core, no ROM)
  nativeGames: () => call('list_native_games'),
  foundNativeGames: () => call('found_native_games'),
  programsInFolder: (dir) => call('programs_in_folder', { dir }),
  addNativeGame: (name, exe, args = [], cover = null) => call('add_native_game', { name, exe, args, cover }),
  // setting up Road Rash from the user's own disc: the tools it needs, and the build
  nativeToolsMissing: () => call('native_tools_missing'),
  installNativeTools: () => call('install_native_tools'),
  installRoadRash: (disc) => call('install_road_rash', { disc }),
  nativeCovers: () => call('native_covers'),
  onNativeInstallLog: (fn) => on('native-install-log', fn),
  async pickDisc() {
    if (!inTauri) return null;
    return (await open({ multiple: false, title: 'Choose your Road Rash PC disc image', filters: [{ name: 'Disc image', extensions: ['iso', 'img', 'bin'] }] })) || null;
  },
  removeNativeGame: (id) => call('remove_native_game', { id }),
  launchNative: (id) => call('launch_native', { id }),
  async pickProgram(title = 'Choose the game program') {
    if (!inTauri) return null;
    return (await open({ multiple: false, title })) || null;
  },

  // controls and macros
  controls: () => call('get_controls'),
  /** Give a pad a name of the user's own (empty = the system's name); returns the pads as shown. */
  renamePad: (id, name) => call('rename_pad', { id, name }),
  defaultControls: () => call('default_controls'),
  setControls: (config) => call('set_controls', { config }),
  controlsFor: (system) => call('get_controls_for', { system: system || null }),
  setControlsFor: (system, config) => call('set_controls_for', { system, config }),
  resetControlsFor: (system) => call('reset_controls_for', { system }),
  scopedSettings: (system) => call('get_scoped_settings', { system: system || null }),
  setSystemOverride: (system, overrides) => call('set_system_override', { system, overrides }),
  gameOverride: (path) => call('get_game_override', { path }),
  controlsForGame: (path) => call('get_controls_for_game', { path }),
  setControlsForGame: (path, config) => call('set_controls_for_game', { path, config }),
  resetControlsForGame: (path) => call('reset_controls_for_game', { path }),
  setGameOverride: (path, overrides) => call('set_game_override', { path, overrides }),
  macros: () => call('get_macros'),
  setMacros: (config) => call('set_macros', { config }),
  setMacroProfile: (game, profile) => call('set_macro_profile', { game, profile }),
  compileMove: (notation, mirror = false) => call('compile_move', { notation, mirror }),

  // game settings
  gameSettings: () => call('get_game_settings'),
  setGameSettings: (settings) => call('set_game_settings', { settings }),
  defaultGameSettings: async () => ({ ...DEFAULT_GAME }),

  // preview images
  covers: (paths) => call('get_covers', { paths }),
  generateCovers: (games) => call('generate_covers', { games }),
  // UI-PCART: icons of Windows games: {path: data URL | null (no usable icon)}; a path that is not in the answer is not known yet
  pcIcons: (paths) => call('get_pc_icons', { paths }),
  generatePcIcons: (games) => call('generate_pc_icons', { games }),

  // file dialogs
  async pickFolder(title = 'Choose a folder') {
    if (!inTauri) return '~/Games/roms';
    return open({ directory: true, multiple: false, title });
  },
  async pickFile(title = 'Choose a file', extensions) {
    if (!inTauri) return '~/Downloads/Game_Porting_Toolkit.dmg';
    return open({ multiple: false, title, filters: extensions ? [{ name: 'File', extensions }] : undefined });
  },
  async pickFiles(title = 'Choose BIOS files') {
    if (!inTauri) return [];
    const r = await open({ multiple: true, title });
    return r ? [].concat(r) : [];
  },

  // events (each returns a promise of an unsubscribe function)
  /**
   * Once per started game, after it ended (ADR-007, ADR-017): `{quickExit: null, graphics: null}` for every game, except a
   * Windows game that closed by itself right after it started: `{quickExit: {game, runSecs, cause: 'onlineFix' | 'steamClient' | 'unknown', files, log,
   * logShown}}`, or whose graphics parts could not be changed: `{graphics: {game, text}}`; both can come together
   * (gameExited.contract.json). Treat `null`, a missing payload and a missing key alike. Outside Tauri the mock sends it (`#quickexit=`).
   */
  onGameExited: (fn) => (inTauri ? on('game-exited', fn) : Promise.resolve(mockGameExitedListen(fn))),
  // outside Tauri the mock sends the lines of a Play through Steam (`#steamplay=`, STEAM-1)
  onPcPreparing: (fn) => (inTauri ? on('pc-preparing', fn) : Promise.resolve(mockPreparingListen(fn))),
  /** {step: 'space'|'engine'|'prefix'|'windows10'|'download'|'install'|'firstStart', percent: number|null}, at most four a second */
  onSteamSetupProgress: (fn) => (inTauri ? on('steam-setup-progress', fn) : Promise.resolve(mockSteamProgressListen(fn))),
  /** `SteamStatus`, when the state changed */
  onSteamState: (fn) => (inTauri ? on('steam-state', fn) : Promise.resolve(mockSteamStateListen(fn))),
  /**
   * Which data files are damaged and which changes are not saved (SEC-AUDIT-1.3, ADR-014; dataNotices.contract.json):
   * `{seq, start: [{id, file, kind, games, copied, show}], unsaved: [{id, file, tries, why}]}`, always whole. Subscribe first, then
   * ask, and keep the highest `seq`. Outside Tauri the mock answers and sends it (`#data=`).
   */
  dataNotices: () => call('data_notices'),
  onDataNotice: (fn) => (inTauri ? on('data-notice', fn) : Promise.resolve(mockDataNoticeListen(fn))),
  onPcPrepared: (fn) => (inTauri ? on('pc-prepared', fn) : Promise.resolve(mockPreparedListen(fn))),
  onPcInstallLog: (fn) => on('pc-install-log', fn),
  /** {job, phase, files_done, files_total, bytes_done, bytes_total|null}, at most four a second */
  onPcArchiveProgress: (fn) => (inTauri ? on('pc-archive-progress', fn) : Promise.resolve(mockArchiveListen(fn))),
  // what the running game reports: {event: 'state', action: 'saved'|'loaded', slot},
  // {event: 'screenshot', path}, {event: 'progress', played_secs}, ...
  onGameEvent: (fn) => on('game-event', fn),
  onUpdateProgress: (fn) => on('update-progress', fn),
  onPadsChanged: (fn) => on('pads-changed', fn),
  /** a 2.4G receiver is plugged in but its pad is asleep (true) or awake / gone (false) */
  onDongleWaiting: (fn) => on('dongle-waiting', fn),
  onCoreProgress: (fn) => on('core-progress', fn),
  onCoreDownloading: (fn) => (inTauri ? on('core-downloading', fn) : Promise.resolve(mockCoreDownloadingListen(fn))),
  onPadButton: (fn) => on('pad-button', fn),
  onCoversUpdated: (fn) => on('covers-updated', fn),
  onCoversDone: (fn) => on('covers-done', fn),
  onIconsUpdated: (fn) => on('icons-updated', fn),
  onIconsDone: (fn) => on('icons-done', fn),
  onMenu: (fn) => on('menu', fn),
  onDragDrop: (fn) => (inTauri ? getCurrentWebview().onDragDropEvent((e) => fn(e.payload)) : Promise.resolve(() => {})),
};
