// Mock backend for developing the UI in a plain browser (`npm run dev` without Tauri).
// `api.js` falls back to these handlers, which mirror the Tauri commands one to one.

import * as F from './pcarchive.fixtures.js';
import { OVERRIDABLE_FIELDS } from './settingsTabs.js';
import { steamOpenPlayer } from './steamOpening.fixtures.js';
import { DATA_CASES, dataPlayer } from './dataNotices.fixtures.js';

const mockBios = (system, file, required, note, state = 'missing') => ({ system, file, required, note, state });
const emptyMock = typeof location !== "undefined" && location.hash.includes("empty");
// "#nobios" takes the Neo Geo BIOS away (the only one the registry requires): its card reads "BIOS missing" and its games are blocked
const noBios = typeof location !== "undefined" && location.hash.includes("nobios");
// "#collections" in the address gives the preview one collection, so the rail's collection row can be measured (UI-06)
const withCollections = typeof location !== "undefined" && location.hash.includes("collections");
// "#home" in the address gives Home a library to show (UI-09): more games, made-up pictures, save states. "#home,slow" makes starting a game take a moment.
const homeMock = typeof location !== "undefined" && location.hash.includes("home") && !emptyMock;
// "#update" makes the update check find version 9.9.9 (UI-31). "#lateload" makes the library list arrive after 1500 ms, "#lateload6000" after 6000 ms
// (cold start, UI-31). Not named "slowload": that would also switch on "slow", the launch delay.
const updateAvailable = typeof location !== "undefined" && location.hash.includes("update");
const lateLoad = typeof location !== "undefined" ? Number(/lateload(\d*)/.exec(location.hash)?.[1] || (location.hash.includes("lateload") ? 1500 : 0)) : 0;
const slowLaunch = typeof location !== "undefined" && location.hash.includes("slow");
// "#home,nofavs" has no favourite at all, so the Favorites tab is empty
const noFavs = typeof location !== "undefined" && location.hash.includes("nofavs");
// "#home,many" adds 140 more games (the shelf must keep at most 60 tiles in the page), "#home,bright" draws very bright but
// plausible cover pictures (the worst case for the text over the hero, screen-spec V45b), "#home,nosys" switches every system off
// (the library has games and none is visible: the empty Games tab)
// "#home,many1000" adds 1000 instead (dragging the shelf across 40 tiles, UI-32)
const manyGames = typeof location !== "undefined" && location.hash.includes("many");
const manyCount = typeof location !== "undefined" ? Number(/many(\d+)/.exec(location.hash)?.[1] || 140) : 140;
const brightCovers = typeof location !== "undefined" && location.hash.includes("bright");
// "#home,noise" gives every cover and thumbnail static the app rejects as a picture, so every hero is the generated scene of its system (the worst
// case for the text over the light scenes, V45b amended in 15.8); it adds one PC Engine game, the lightest tint
const noiseCovers = typeof location !== "undefined" && location.hash.includes("noise");
// "#home,onesys" leaves the library with Neo Geo games only (UI-40)
const oneSystem = typeof location !== "undefined" && location.hash.includes("onesys");
const noSystems = typeof location !== "undefined" && location.hash.includes("nosys");
// "#unfinished": Disk space has an install that did not finish; what is cleaned is noted, and refusals can be set (WIZ-ARCHIVE-CRASH)
const unfinishedMock = typeof location !== "undefined" && /[#,]unfinished/.test(location.hash) ? (globalThis.mockUnfinished = { cleaned: [], gone: false, refusal: null, installFails: null }) : null;
// PC-QUICKEXIT-1: "#quickexit=onlinefix" (or steam, unknown, long) sends one game-exited with a quick exit (ADR-007) once the
// page listens, as the backend does after a Windows game closed by itself right after it started; "long" also gives the
// Windows game a 95-character title. Without it the mock sends no game-exited at all.
const quickExitKind = typeof location !== "undefined" ? /quickexit=(\w+)/.exec(location.hash)?.[1] ?? null : null;
const QX_GAME = '/roms/pc/Sample Runner.zip';
const QX_LONG_TITLE = 'Sample Runner Legacy Collection Anniversary Edition: Every Stage, Every Boss and a Bonus Arcade';
const QX_LOG = '/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/native.log';
const QX_LONG_LOG = '/Users/me/Library/Application Support/dev.vuvn.vuretro/a-folder-with-a-rather-long-name-for-this-test/logs/native.log';
export const MOCK_QUICK_EXITS = {
  onlinefix: { game: QX_GAME, runSecs: 4, cause: 'onlineFix', files: ['OnlineFix.dll', 'OnlineFix.ini'], log: QX_LOG },
  steam: { game: QX_GAME, runSecs: 3, cause: 'steamClient', files: [], log: QX_LOG },
  unknown: { game: QX_GAME, runSecs: 4, cause: 'unknown', files: [], log: QX_LOG },
  long: { game: QX_GAME, runSecs: 4, cause: 'onlineFix', files: ['OnlineFix.dll', 'OnlineFix.ini', 'onlinefix.DLL'], log: QX_LONG_LOG },
  // STEAM-1 slice 3: a game Steam started that closed by itself at 4 s (QXS1, whatever the cause)
  steamgame: { game: 'steam:1245620', runSecs: 4, cause: 'unknown', files: [], log: QX_LOG },
};
/** A `game-exited` payload as the backend sends it (ADR-007, ADR-017; gameExited.contract.json). */
const gameExited = (quickExit, graphics = null) => ({ quickExit: quickExit && { ...quickExit, logShown: quickExit.log.replace(/^\/Users\/me\//, '~/') }, graphics });

// REN-04: "#quickexit=dxvk" (or parts, with the long title) lets ui-shots play a Windows game whose graphics parts could not
// be changed: Play shows the set-up card until `mockPlay.start()`, and `mockPlay.end()` ends the game with the sentence. As in
// the app, the sentence is no line of `pc-preparing`.
const MOCK_GRAPHICS = {
  dxvk: "DXVK could not be added. Until it is, the game uses Wine's own graphics. vuretro tries again the next time you press Play.",
  parts: 'Some graphics parts could not be changed. Until they are, the game may not run as it should. vuretro tries again the next time you press Play.',
};
const graphicsText = MOCK_GRAPHICS[quickExitKind] ?? null;
function mockGraphicsPlay(path) {
  const say = (line) => preparingFns.forEach((f) => f(line));
  say('Starting');
  say(`Putting back Wine's own Direct3D libraries (before: ${quickExitKind === 'dxvk' ? 'DXMT' : 'DXVK'})`);
  return new Promise((resolve) => {
    globalThis.mockPlay = {
      start: () => {
        preparedFns.forEach((f) => f({ baseStep: false }));
        resolve();
      },
      end: () => gameExitedFn(gameExited(null, { game: path, text: graphicsText })),
    };
  });
}
let gameExitedFn = () => {};

// PLAY-LOCK-01: the one playing slot, as the backend keeps it. "#playing=<key>" is a page reloaded while that game is open
// ("demo": the demo), "#playing=starting-<key>" while it starts; a key with a comma or a space is percent-encoded.
let mockPlaying = null;
function mockOpen(key, title, open = true) {
  title ??= mockOverview().games.find((g) => g.path === key)?.title ?? key;
  mockPlaying = { title, key, open };
}
const playingRoute = typeof location !== "undefined" ? /[#,]playing=(starting-)?([^,]+)/.exec(location.hash) : null;

// STEAM-1 slice 3: "#steamplay=<case>" scripts Play on the mock Steam game (the backend's `pc-preparing` lines L1-L3 and
// its answer): w1, w2 and w3 stop in that wait state until Stop waiting; fast starts the game 800 ms after Play (no card);
// issue-<kind> rejects with that SteamIssue after 1.2 s. With it, or with "#quickexit=steamgame", the library has one Steam
// game (on Home the most recently played, so it is the one in front).
const steamPlayKind = typeof location !== "undefined" ? /steamplay=([\w-]+)/.exec(location.hash)?.[1] ?? null : null;
const withSteamGame = !!steamPlayKind || quickExitKind === 'steamgame';
export const MOCK_STEAM_GAME = {
  system: 'windows', title: 'Sample Steam Game', path: 'steam:1245620', size: 4_500_000_000, last_played: Date.now() / 1000 - 60, play_secs: 5400, favorite: false,
  blocked: null, imported: false, identified: false, added_at: Date.now() / 1000 - 3 * 86400, source: 'steam', steam: { app_id: 1245620, playable: true },
};
const preparingFns = new Set();
const preparedFns = new Set();
/** The `pc-preparing` listener of the page: outside Tauri only the mock Steam Play sends lines. */
export function mockPreparingListen(fn) {
  preparingFns.add(fn);
  return () => preparingFns.delete(fn);
}
let coreDownloading = () => {};
let launchHeld = null; // ends the launch that waits for its core: (error) => void
/** The `core-downloading` listener of the page: outside Tauri only ui-shots sends it (`mockCards.downloading`). */
export function mockCoreDownloadingListen(fn) {
  coreDownloading = fn;
  return () => {};
}
export function mockPreparedListen(fn) {
  preparedFns.add(fn);
  return () => preparedFns.delete(fn);
}
let steamPending = null; // ends the pending mock Play through Steam: (issue | null) => void
function mockSteamPlay() {
  const kind = steamPlayKind ?? 'fast';
  const say = (line, ms) => setTimeout(() => preparingFns.forEach((f) => f(line)), ms);
  return new Promise((resolve, reject) => {
    const timers = [];
    const end = (issue) => {
      timers.forEach(clearTimeout);
      steamPending = null;
      preparedFns.forEach((f) => f({ baseStep: false }));
      if (issue) reject(issue);
      else resolve();
    };
    steamPending = end;
    if (kind === 'w1') timers.push(say('Starting Steam', 50));
    else if (kind === 'w2') timers.push(say('Starting Steam', 50), say('Waiting for Steam sign-in', 300));
    else if (kind === 'w3') timers.push(say('Starting the game through Steam', 50));
    else if (kind.startsWith('issue-')) {
      const k = kind.slice('issue-'.length);
      const log = ['steamDidNotStart', 'notReady', 'other', 'noWindow'].includes(k) ? STEAM_LOG : null;
      timers.push(say('Starting Steam', 50), setTimeout(() => end({ kind: k, log, logShown: log ? log.replace(/^\/Users\/me\//, '~/') : null }), 1200));
    } else timers.push(say('Starting the game through Steam', 50), setTimeout(() => end(null), 800));
  });
}
// see "#gonegames" at the end of this file
const goneMock = typeof location !== "undefined" && location.hash.includes("gonegames") ? {} : null;
/** The `game-exited` listener of the page: outside Tauri it gets the `#quickexit=` payload once, 600 ms after it subscribed. */
export function mockGameExitedListen(fn) {
  const page = fn;
  fn = (payload) => ((mockPlaying = null), page(payload));
  if (goneMock) goneMock.exited = fn;
  gameExitedFn = fn;
  // STEAM-STARTING-1: ui-shots puts another card beside the opening one (the setup card, a message card)
  if (typeof location !== 'undefined' && location.hash.includes('steamopen=')) {
    globalThis.mockCards = {
      preparing: (line) => preparingFns.forEach((f) => f(line)),
      prepared: () => preparedFns.forEach((f) => f({ baseStep: false })),
      quickExit: (kind) => fn({ quickExit: { ...MOCK_QUICK_EXITS[kind], logShown: '~/native.log' }, graphics: null }),
      exited: () => fn(null),
      // the next launch waits for its core, until `downloaded`
      holdLaunch: () => (launchHeld = () => {}),
      downloading: (core) => coreDownloading(core),
      downloaded: () => launchHeld('The core could not be fetched'),
    };
  }
  const q = quickExitKind ? MOCK_QUICK_EXITS[quickExitKind] : null;
  if (!q) return () => {};
  const t = setTimeout(() => fn(gameExited(q)), 600);
  return () => clearTimeout(t);
}

// STEAM-1 slice 2: "#steamgames" adds two games Steam installed (one Steam is updating), as `get_overview` lists them
// (source "steam", key "steam:<appid>"). Without it there is no Steam game and no Steam text anywhere (VST-1).
const steamGamesMock = typeof location !== "undefined" && location.hash.includes("steamgames");
export const MOCK_STEAM_GAMES = [
  { system: 'windows', title: 'Sample Puzzle Lab', original_title: 'Sample Puzzle Lab', path: 'steam:620', size: 12_800_000_000, last_played: 0, play_secs: 0, favorite: false, blocked: null, imported: false, identified: false, renamed: false, duplicate: false, tags: [], core: null, added_at: 0, source: 'steam', steam: { app_id: 620, playable: true } },
  { system: 'windows', title: 'Sample Outpost', original_title: 'Sample Outpost', path: 'steam:220', size: 6_500_000_000, last_played: 0, play_secs: 0, favorite: false, blocked: null, imported: false, identified: false, renamed: false, duplicate: false, tags: [], core: null, added_at: 0, source: 'steam', steam: { app_id: 220, playable: false } },
];
// STEAM-1: `#steam=<route>` picks what the Steam of the mock does (ui-shots steam:* scenarios):
//   notSetUp (the default) / signedOut / ready / failed-<kind>: not set up; "Set up Steam" then resolves `signedOut` /
//     `ready` / rejects with `<kind>` (with a log); incomplete: a setup stopped before the end; stopped: set up, not running;
//   working / engine40: a setup runs (the page gets step firstStart / engine at 40 %); nonmac: no Steam on this build.
// with "#steamgames" (slice 2) Steam is set up and stopped unless `#steam=` says otherwise: games come from a setup
const steamRoute = (typeof location !== 'undefined' ? /steam=([\w-]+)/.exec(location.hash)?.[1] : null) ?? (steamGamesMock ? 'stopped' : 'notSetUp');
const STEAM_LOG = '/Users/me/Library/Application Support/dev.vuvn.vuretro/logs/steam.log';
const steamProgressFns = new Set();
const steamStateFns = new Set();
const steamNow = {
  state: { notSetUp: 'notSetUp', incomplete: 'incomplete', stopped: 'stopped', working: 'settingUp', engine40: 'settingUp', nonmac: 'unavailable' }[steamRoute] ?? 'notSetUp',
};
// STEAM-STARTING-1: "#steamopen=<case>" plays how Steam opens after Open Steam or Uninstall in Steam (the cases are in
// steamOpening.fixtures.js; "at-..." loads the page in that stage). ",leftover" or ",other" after it: that run has no Dock fix,
// also when Play starts it. Without it Steam opens as before and the three fields of ADR-013 stay empty.
const steamOpenHash = typeof location !== 'undefined' ? /steamopen=([\w-]+)(?:,(leftover|other))?/.exec(location.hash) : null;
const steamOpens = steamOpenPlayer(steamOpenHash?.[1], { notice: steamOpenHash?.[2], log: STEAM_LOG, set: (state) => steamSet(state ?? steamNow.state) });
// with an explicit "#steam=" too, the page goes through the setup first and the case starts at its sign-in step
if (steamOpens.state && !/[#,]steam=/.test(location.hash)) steamNow.state = steamOpens.state;
const steamStatusNow = () => ({ available: steamNow.state !== 'unavailable', state: steamNow.state, games: steamGamesMock ? MOCK_STEAM_GAMES.length : 0, ...steamOpens.fields() });
const steamProgress = (p) => steamProgressFns.forEach((fn) => fn(p));
/** The `steam-setup-progress` listener of the page: a running setup of the mock reports its step once. */
export function mockSteamProgressListen(fn) {
  steamProgressFns.add(fn);
  const now = { working: { step: 'firstStart', percent: null }, engine40: { step: 'engine', percent: 40 } }[steamRoute];
  const t = now ? setTimeout(() => fn(now), 50) : null;
  return () => {
    clearTimeout(t);
    steamProgressFns.delete(fn);
  };
}
/** The `steam-state` listener of the page. */
export function mockSteamStateListen(fn) {
  steamStateFns.add(fn);
  return () => steamStateFns.delete(fn);
}
const steamSet = (state) => {
  steamNow.state = state;
  steamStateFns.forEach((fn) => fn(steamStatusNow()));
};
const wait = (ms) => new Promise((r) => setTimeout(r, ms));

/** The games that were removed (or, with "#gonegames", are away): they leave the list and the count of their system. */
const goneGames = new Set();
const withoutGone = (o) => ({
  ...o,
  games: o.games.filter((g) => !goneGames.has(g.path)),
  systems: o.systems.map((s) => ({ ...s, game_count: s.game_count - o.games.filter((g) => g.system === s.id && goneGames.has(g.path)).length })),
});
const mockOverview = () => {
  if (emptyMock) return { ...fullMock(), rom_dir: null, games: [], systems: fullMock().systems.map((s) => ({ ...s, game_count: 0 })) };
  let o = fullMock();
  if (noBios) o = { ...o, games: o.games.map((g) => (g.system === 'neogeo' ? { ...g, blocked: 'BIOS missing' } : g)) };
  if (noFavs) o = { ...o, games: o.games.map((g) => ({ ...g, favorite: false })) };
  if (homeMock && manyGames) o = { ...o, games: [...o.games, ...fillerGames(manyCount)] };
  if (homeMock && noiseCovers) {
    o = {
      ...o,
      games: [...o.games, { system: 'pce', title: 'Sample Shmup', path: '/roms/pce/shmup.pce', size: 1_000_000, last_played: 0, play_secs: 0, favorite: false, blocked: null, imported: true, added_at: 0 }],
      systems: [...o.systems, { id: 'pce', name: 'PC Engine / TurboGrafx-16', core: 'mednafen_pce_fast_libretro', core_choices: [{ name: 'mednafen_pce_fast_libretro', installed: true }, { name: 'mednafen_pce_libretro', installed: false }], extensions: ['pce', 'sgx', 'zip', '7z'], enabled: true, core_installed: true, bios_ready: true, game_count: 1, bios: [mockBios('pce', 'syscard3.pce', false, 'only for PC Engine CD games (not supported yet)')], hardware: false, coin_op: false, renderer_ready: true }],
    };
  }
  if (homeMock && noSystems) o = { ...o, systems: o.systems.map((s) => ({ ...s, enabled: false })) };
  if (withSteamGame) o = { ...o, games: [...o.games, MOCK_STEAM_GAME], systems: o.systems.map((s) => (s.id === 'windows' ? { ...s, game_count: s.game_count + 1 } : s)) };
  if (quickExitKind === 'long' || quickExitKind === 'parts') o = { ...o, games: o.games.map((g) => (g.path === QX_GAME ? { ...g, title: QX_LONG_TITLE } : g)) };
  // on Home the Windows game is the one in front, so Play starts it
  if (homeMock && graphicsText) o = { ...o, games: o.games.map((g) => (g.path === QX_GAME ? { ...g, last_played: Date.now() / 1000 - 60 } : g)) };
  // "#home,onesys" keeps only the Neo Geo games: a library with a single system (UI-40: no System button)
  if (homeMock && oneSystem) o = { ...o, games: o.games.filter((g) => g.system === 'neogeo') };
  if (steamGamesMock) {
    o = { ...o, games: [...o.games, ...MOCK_STEAM_GAMES], systems: o.systems.map((s) => (s.id === 'windows' ? { ...s, game_count: s.game_count + MOCK_STEAM_GAMES.length } : s)) };
  }
  // on Home every system's count is what its games say (the sidebar shows the same number)
  if (homeMock) o = { ...o, systems: o.systems.map((s) => ({ ...s, game_count: o.games.filter((g) => g.system === s.id).length })) };
  return o;
};
// made-up filler games for the "many" case: numbered so the last one can be named
const fillerGames = (n) => Array.from({ length: n }, (_, i) => ({
  system: ['neogeo', 'snes', 'gba'][i % 3], title: `Filler Game ${String(i + 1).padStart(3, '0')}`, path: `/roms/filler/game-${i + 1}.zip`, size: 1_000_000,
  last_played: 0, play_secs: 0, favorite: false, blocked: null, imported: true, added_at: 0,
}));
const fullMock = () => ({
  data_dir: '~/Library/Application Support/dev.vuvn.vuretro',
  system_dir: '~/Library/Application Support/dev.vuvn.vuretro/system',
  rom_dir: '~/Games/roms',
  runner_found: true,
  demo_available: true,
  // the cards say what crates/core/data/systems.json and the backend say (mock.registry.test.js holds them to it)
  systems: [
    { id: 'neogeo', name: 'Neo Geo', core: 'fbneo_libretro', core_choices: [{ name: 'fbneo_libretro', installed: true }], extensions: ['zip', '7z'], enabled: true, core_installed: true, bios_ready: !noBios, game_count: 2, bios: [mockBios('neogeo', 'neogeo.zip', true, 'MVS / AES BIOS set', noBios ? 'missing' : 'ok')], hardware: false, coin_op: true, renderer_ready: true },
    { id: 'psx', name: 'PlayStation', core: 'pcsx_rearmed_libretro', core_choices: [{ name: 'pcsx_rearmed_libretro', installed: true }, { name: 'mednafen_psx_hw_libretro', installed: false }, { name: 'swanstation_libretro', installed: false }], extensions: ['chd', 'cue', 'pbp', 'm3u', 'iso', 'img'], enabled: true, core_installed: true, bios_ready: true, game_count: 1, bios: [mockBios('psx', 'scph5501.bin', false, 'NTSC-U. Optional for PCSX ReARMed (a built-in one is used, less compatible); needed by the GPU cores SwanStation and Beetle PSX HW'), mockBios('psx', 'scph5500.bin', false, 'NTSC-J, optional (for Japanese discs)'), mockBios('psx', 'scph5502.bin', false, 'PAL, optional')], hardware: false, coin_op: false, renderer_ready: true },
    { id: 'snes', name: 'Super Nintendo', core: 'snes9x_libretro', core_choices: [{ name: 'snes9x_libretro', installed: true }], extensions: ['sfc', 'smc', 'swc', 'fig', 'zip'], enabled: true, core_installed: true, bios_ready: true, game_count: 1, bios: [], hardware: false, coin_op: false, renderer_ready: true },
    { id: 'gba', name: 'Game Boy Advance', core: 'mgba_libretro', core_choices: [{ name: 'mgba_libretro', installed: true }], extensions: ['gba', 'zip', '7z'], enabled: true, core_installed: true, bios_ready: true, game_count: 1, bios: [mockBios('gba', 'gba_bios.bin', false, 'optional, mGBA has a built-in replacement')], hardware: false, coin_op: false, renderer_ready: true },
    { id: 'windows', name: 'PC (Windows)', core: 'wine', core_choices: [{ name: 'wine', installed: true }], extensions: ['iso', 'zip', '7z', 'pcgame'], enabled: true, core_installed: true, bios_ready: true, game_count: 1, bios: [], hardware: false, coin_op: false, renderer_ready: true },
    { id: 'n64', name: 'Nintendo 64', core: 'mupen64plus_next_libretro', core_choices: [{ name: 'mupen64plus_next_libretro', installed: false }, { name: 'parallel_n64_libretro', installed: false }], extensions: ['n64', 'z64', 'v64', 'zip', '7z'], enabled: false, core_installed: false, bios_ready: true, game_count: 0, bios: [], hardware: true, coin_op: false, renderer_ready: false, assessment: { level: 'marginal', reasons: ['4 GB of memory is just enough; 6 GB or more is comfortable', 'the graphics chip cannot be checked: an old or weak one can still make games lag'] } },
  ],
  machine: { cpu_name: 'Mock CPU', cpu_cores: 8, ram_gb: 4, os: 'Mock OS' },
  collections: withCollections ? ['Co-op'] : [],
  games: [
    { system: 'neogeo', title: 'Sample Shooter', path: '/roms/neogeo/shooter.zip', size: 31_000_000, last_played: Date.now() / 1000 - 7200, play_secs: 11520, favorite: true, blocked: null, imported: true, tags: withCollections ? ['Co-op'] : [], added_at: Date.now() / 1000 - 5 * 86400 },
    { system: 'psx', title: 'Sample Racer', path: '/roms/psx/racer.chd', size: 400_000_000, last_played: 0, play_secs: 0, favorite: false, blocked: null, added_at: 0 },
    { system: 'snes', title: 'Sample Adventure', path: '/roms/snes/adventure.sfc', size: 1_048_576, last_played: Date.now() / 1000 - 90000, play_secs: 3600, favorite: false, blocked: null, imported: true, added_at: Date.now() / 1000 - 40 * 86400 },
    { system: 'gba', title: 'Sample Platformer', path: '/roms/gba/platformer.gba', size: 4_194_304, last_played: 0, play_secs: 0, favorite: false, blocked: null, added_at: 0 },
    { system: 'windows', title: 'Sample Runner', path: '/roms/pc/Sample Runner.zip', size: 1_100_000_000, last_played: 0, play_secs: 0, favorite: false, blocked: null, imported: true, added_at: Date.now() / 1000 - 20 * 86400 },
    { system: 'neogeo', title: 'Sample Fighter', path: '/roms/neogeo/fighter.zip', size: 28_000_000, last_played: 0, play_secs: 0, favorite: false, blocked: null, imported: true, added_at: Date.now() / 1000 - 2 * 86400 },
    ...(homeMock ? homeGames() : []),
  ],
});
// More made-up games for Home: one of each picture shape, a long title, a played Windows game (the others are above)
const homeGames = () => [
  { system: 'snes', title: 'The Legend of the Seven Sample Realms II', path: '/roms/snes/realms.sfc', size: 3_000_000, last_played: Date.now() / 1000 - 3 * 86400, play_secs: 7200, favorite: true, blocked: null, imported: true, added_at: 0 },
  { system: 'gba', title: 'Sample Puzzler', path: '/roms/gba/puzzler.gba', size: 2_000_000, last_played: Date.now() / 1000 - 5 * 86400, play_secs: 600, favorite: false, blocked: null, imported: true, added_at: 0 },
  { system: 'neogeo', title: 'Sample Brawler', path: '/roms/neogeo/brawler.zip', size: 30_000_000, last_played: Date.now() / 1000 - 9 * 86400, play_secs: 0, favorite: false, blocked: null, imported: true, added_at: 0 },
  { system: 'snes', title: 'Sample Quest', path: '/roms/snes/quest.sfc', size: 2_000_000, last_played: 0, play_secs: 3600, favorite: false, blocked: null, imported: true, added_at: 0 },
  { system: 'windows', title: 'Sample Tycoon', path: '/roms/pc/Sample Tycoon.zip', size: 900_000_000, last_played: Date.now() / 1000 - 4 * 86400, play_secs: 8400, favorite: false, blocked: null, imported: true, added_at: 0 },
  { system: 'psx', title: 'Sample Kart', path: '/roms/psx/kart.chd', size: 300_000_000, last_played: 0, play_secs: 0, favorite: true, blocked: null, imported: true, added_at: 0 },
];

// ---- Home's made-up pictures: generated on a canvas in the page, never a file (UI-09 R65) ----
function art(w, h, seed, mode = 'scene') {
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  const g = c.getContext('2d');
  if (noiseCovers && mode !== 'black') mode = 'noise';
  if (mode === 'noise') {
    // per-pixel noise between 228 and 255: static, so the app rejects it and shows the system's scene
    const d = g.createImageData(w, h);
    let x = seed * 104729 + 7;
    const rnd = () => ((x = (x * 1103515245 + 12345) % 2147483648) / 2147483648);
    for (let i = 0; i < d.data.length; i += 4) { d.data[i] = 228 + Math.floor(rnd() * 28); d.data[i + 1] = 228 + Math.floor(rnd() * 28); d.data[i + 2] = 228 + Math.floor(rnd() * 28); d.data[i + 3] = 255; }
    g.putImageData(d, 0, 0);
    return c.toDataURL('image/png');
  }
  if (mode === 'bright') {
    // 8 x 8 px blocks of a random colour with every channel between 170 and 255: bright, but not flat, so the app accepts it as a picture
    let x = seed * 7919 + 13;
    const rnd = () => ((x = (x * 1103515245 + 12345) % 2147483648) / 2147483648);
    for (let by = 0; by < h; by += 8) for (let bx = 0; bx < w; bx += 8) {
      g.fillStyle = `rgb(${170 + Math.floor(rnd() * 86)},${170 + Math.floor(rnd() * 86)},${170 + Math.floor(rnd() * 86)})`;
      g.fillRect(bx, by, 8, 8);
    }
    return c.toDataURL('image/png');
  }
  if (mode === 'black' || mode === 'white') {
    g.fillStyle = mode === 'black' ? '#000' : '#fff';
    g.fillRect(0, 0, w, h);
    return c.toDataURL('image/png');
  }
  const hue = (seed * 53) % 360;
  const sky = g.createLinearGradient(0, 0, 0, h);
  sky.addColorStop(0, `hsl(${hue} 70% 62%)`);
  sky.addColorStop(1, `hsl(${(hue + 50) % 360} 60% 28%)`);
  g.fillStyle = sky;
  g.fillRect(0, 0, w, h);
  g.fillStyle = `hsl(${(hue + 160) % 360} 80% 70%)`;
  g.beginPath();
  g.arc(w * (0.2 + 0.1 * (seed % 5)), h * 0.28, Math.min(w, h) * 0.12, 0, 7);
  g.fill();
  for (let i = 0; i < 6; i++) {
    g.fillStyle = `hsl(${(hue + 20 * i) % 360} 55% ${22 + 6 * i}%)`;
    const bw = w / 5;
    const bh = h * (0.18 + 0.1 * ((seed + i * 3) % 5));
    g.fillRect(i * bw * 0.85, h - bh, bw, bh);
  }
  g.strokeStyle = 'rgba(255,255,255,.55)';
  g.lineWidth = Math.max(1, w / 80);
  g.strokeRect(w * 0.08, h * 0.08, w * 0.84, h * 0.84);
  return c.toDataURL('image/png');
}
const HOME_COVER_SHAPES = [[350, 500], [420, 300], [256, 192], [224, 288], [160, 144], [500, 350], [256, 224], [300, 300], [320, 240]];
function homeCovers(paths) {
  const out = {};
  const none = ['/roms/pc/Sample Runner.zip', '/roms/pc/Sample Tycoon.zip', '/roms/gba/platformer.gba'];
  paths.forEach((p, i) => {
    if (none.includes(p)) return;
    let n = 0;
    for (const ch of p) n = (n * 31 + ch.charCodeAt(0)) % 9973;
    const [w, h] = HOME_COVER_SHAPES[n % HOME_COVER_SHAPES.length];
    out[p] = art(w, h, n, brightCovers ? 'bright' : 'scene');
  });
  return out;
}
const homeSlots = (path) => {
  const now = Date.now() / 1000;
  if (path === '/roms/neogeo/shooter.zip') return [{ slot: 1, saved_at: now - 7200, has_thumb: true }, { slot: 2, saved_at: now - 3 * 86400, has_thumb: true }, { slot: 3, saved_at: now - 600, has_thumb: true }];
  if (path === '/roms/snes/adventure.sfc') return [{ slot: 1, saved_at: now - 90000, has_thumb: true }];
  return [];
};
const homeThumb = (path, slot) => (path === '/roms/snes/adventure.sfc' ? art(256, 224, 1, 'black') : art(256, 192, 11 * slot, 'scene'));

let mockNative = playingRoute ? [{ id: 'sample-native', name: 'Sample Native Game', exe: '/games/sample/play', args: [], cover: null }] : []; // PLAY-LOCK-01
// "#archive=<name>" in the address gives the wizard an archive to take (WIZ-ARCHIVE step 5a); "#archive" alone is
// "arena". Names: arena (a 17.6 GB installed game), small (100 MB, 7z), rar (17.6 GB rar), installer,
// disc, tight (an installer with little room left), assumed (size unknown), moved (staging beside the library),
// nobytes (no byte counts), ask (the question, with five rows), askbig (the same from a 17.6 GB archive: Cancel asks first), fail-<kind> (an issue of the table of screen-spec 6, e.g. fail-disk_full), and the
// extra word "hold" (stays at a third until Cancel), "busy" (the first answer to the question meets another install) or "rtfail" (the runtimes could not be added).
const MOCK_INSPECT_KINDS = ['not_readable', 'protected', 'split', 'nested', 'no_windows_program', 'name_in_use', 'not_enough_space', 'too_many_entries', 'unsupported_format', 'unsupported_disc', 'busy'];
function pickArchiveScenario(hash) {
  const m = /archive(?:=([\w-]+))?/.exec(hash);
  if (!m) return null;
  const name = m[1] ?? 'arena';
  const hold = /hold/.test(hash);
  const base = { hold, runtimesFailed: /rtfail/.test(hash), file: '/Downloads/' + F.PLAN_BIG.file.split('/').pop() };
  const sc = {
    arena: { plan: F.PLAN_BIG, outcome: F.OUT_GAME },
    small: { plan: F.PLAN_SMALL, outcome: { ...F.OUT_GAME, name: 'Small Game', program_rel: 'game.exe' } },
    rar: { plan: F.PLAN_RAR, outcome: F.OUT_GAME },
    installer: { plan: F.PLAN_BIG, outcome: F.OUT_INSTALLER },
    disc: { plan: F.PLAN_BIG, outcome: F.OUT_DISC },
    tight: { plan: F.PLAN_TIGHT, outcome: F.OUT_INSTALLER },
    assumed: { plan: F.PLAN_ASSUMED, outcome: F.OUT_GAME },
    moved: { plan: F.PLAN_MOVED, outcome: F.OUT_GAME },
    nobytes: { plan: F.PLAN_BIG, outcome: F.OUT_GAME, noBytes: true },
    ask: { plan: F.PLAN_SMALL, outcome: F.OUT_ASK_MANY },
    askbig: { plan: F.PLAN_BIG, outcome: F.OUT_ASK_MANY },
  }[name];
  if (sc) return { ...base, ...sc, file: sc.plan.file };
  const kind = name.startsWith('fail-') ? name.slice(5) : null;
  const issue = F.ISSUES.map(([i]) => i).find((i) => i.kind === kind);
  return issue ? { ...base, plan: F.PLAN_BIG, outcome: F.OUT_GAME, issue } : { ...base, plan: F.PLAN_BIG, outcome: F.OUT_GAME };
}
const archiveScenario = typeof location !== 'undefined' ? pickArchiveScenario(location.hash) : null;
let mockArchiveCancel = false;
let mockAnswerBusy = typeof location !== 'undefined' && /archive=ask.*busy/.test(location.hash);
const archiveListeners = new Set();
/** The progress events of the mock unpack: returns the function that unsubscribes. */
export function mockArchiveListen(fn) {
  archiveListeners.add(fn);
  return () => archiveListeners.delete(fn);
}

const mock = {
  list_native_games: async () => mockNative.map((g) => ({ last_played: 0, play_secs: 0, ...g })),
  found_native_games: async () => [],
  native_tools_missing: async () => ['cmake', 'SDL3'],
  install_native_tools: async () => {},
  install_road_rash: async () => { throw 'this is a preview without the app'; },
  native_covers: async () => ({}),
  programs_in_folder: async (a) => [{ id: '', name: a.dir.split('/').pop(), exe: a.dir + '/game', args: [] }],
  add_native_game: async (a) => {
    const g = { id: a.name.trim().toLowerCase().replace(/[^a-z0-9]+/g, '-'), name: a.name.trim(), exe: a.exe, args: a.args, cover: a.cover ?? null };
    mockNative = [...mockNative.filter((x) => x.id !== g.id), g];
    return g;
  },
  remove_native_game: async (a) => { mockNative = mockNative.filter((x) => x.id !== a.id); },
  launch_native: async ({ id }) => mockOpen(`native:${id}`, mockNative.find((g) => g.id === id)?.name),
  get_overview: async () => {
    if (lateLoad) await new Promise((r) => setTimeout(r, lateLoad));
    return { ...withoutGone(mockOverview()), playing: mockPlaying };
  },
  set_rom_dir: async () => {},
  set_system_enabled: async () => {},
  set_system_core: async () => {},
  install_core: async () => {},
  set_auto_install_cores: async () => {},
  set_pc_raw_gamepads: async () => {},
  missing_cores: async () => [],
  core_updates: async () => [],
  get_save_slots: async ({ path }) => (homeMock ? homeSlots(path) : []),
  import_dats: async (a) => a.paths.map((p) => ({ source: p, ok: true, message: "3 dumps added" })),
  identify_games: async () => 0,
  set_tags: async (a) => a.tags,
  rename_game: async (a) => (a.name?.trim() ? a.name.trim() : null),
  clear_recent: async () => 0,
  set_game_core: async () => {},
  set_fetch_art: async () => {},
  fetch_art: async () => {},
  set_custom_art: async () => {},
  clear_art: async () => {},
  open_url: async () => {},
  check_update: async () => (updateAvailable ? { version: "9.9.9", notes: "" } : null),
  install_update: async () => {},
  regenerate_previews: async () => 0,
  set_screenscraper: async () => {},
  get_cheats: async () => "",
  set_cheats: async () => {},
  get_slot_thumbnail: async ({ path, slot }) => (homeMock ? homeThumb(path, slot) : null),
  get_core_options: async () => [
    { key: "region", description: "Region", values: ["auto", "pal", "ntsc"], default: "auto", value: "auto" },
    { key: "overscan", description: "Show overscan", values: ["off", "on"], default: "off", value: "off" },
  ],
  set_core_options: async () => {},
  toggle_favorite: async () => true,
  import_bios: async ({ paths }) => paths.map((p) => ({ source: p, ok: false, message: 'Not available in browser preview' })),
  launch_game: async ({ path } = {}) => { if (graphicsText) return mockGraphicsPlay(path).then(() => mockOpen(path)); if (launchHeld) await new Promise((_, no) => (launchHeld = no)); if (slowLaunch) await new Promise((r) => setTimeout(r, 900)); mockOpen(path); },
  // Stop waiting during a mock Play through Steam: the launch is cancelled, as the backend's waits do
  stop_game: async () => {
    if (steamPending) steamPending({ kind: 'cancelled', log: null, logShown: null });
    else if (mockPlaying) gameExitedFn(gameExited(null));
    return true;
  },
  play_steam_game: ({ key } = {}) => (steamOpens.played(), mockSteamPlay().then(() => mockOpen(key ?? MOCK_STEAM_GAME.path))),
  run_pc_installer: async () => 'GAME.EXE',
  run_pc_tool: async () => {},
  open_pc_folder: async () => {},
  pc_drives: async () => ['r'],
  pc_base_status: async () => ({ failed: [], log: false }),
  retry_pc_base: async () => {},
  pc_options: async () => ({
    archive_formats: archiveScenario ? ['zip', '7z', 'rar'] : [],
    windows: [['win11', 'Windows 11'], ['win10', 'Windows 10'], ['win7', 'Windows 7'], ['winxp', 'Windows XP'], ['win98', 'Windows 98']],
    window_modes: ['frame', 'desktop', 'zoom'],
    renderers: ['wined3d', 'dxvk'],
    sizes: ['640x480', '800x600', '1024x768', '1280x960', '1600x1200', '1920x1440'],
    scalings: ['smooth', 'basic'],
    dependencies: [['vcrun2015', 'Visual C++ 2015 runtime'], ['directx9', 'DirectX 9 libraries (d3dx9)'], ['openal', 'OpenAL'], ['lavfilters', 'LAV Filters (video in cutscenes)']],
  }),
  pc_programs: async () => [
    { path: 'C:\\Program Files\\Sample\\game.exe', size: 1900000, helper: false },
    { path: 'C:\\Program Files\\Sample\\editor.exe', size: 900000, helper: false },
    { path: 'C:\\Program Files\\Sample\\unins000.exe', size: 300000, helper: true },
  ],
  pc_program_from_file: async () => 'C:\\Program Files\\Sample\\other.exe',
  pc_folder_path: async () => '/game',
  get_pc_profile: async () => null,
  set_pc_profile: async () => {},
  pc_engines: async () => [
    { id: 'default', name: 'Wine (the one the app fetches)', path: '/wine/bin/wine', builtin: true },
    { id: 'sikarugir-10.0', name: 'Wine 10.0 (Sikarugir, the engine of Porting Kit)', path: '', builtin: true },
  ],
  add_pc_engine: async ({ folder }) => ({ id: folder.split('/').pop(), name: folder.split('/').pop(), path: folder + '/bin/wine64', builtin: false }),
  auto_import_gptk: async () => null,
  import_gptk: async () => 'The Game Porting Toolkit is imported.',
  remove_pc_engine: async () => {},
  storage_report: async () => ({
    total: unfinishedMock ? 11_600_000_000 : 9_200_000_000,
    items: [
      ...(['stopped', 'starting', 'signedOut', 'ready'].includes(steamNow.state) ? [{ group: 'steam', label: 'Steam (with its games)', bytes: 2_300_000_000, clean: null }] : []),
      { group: 'games', label: 'sample-tycoon', bytes: 6_600_000_000, clean: null },
      // folders of Windows games that were removed from the library (STO-18)
      { group: 'leftover', label: 'sample-runner', bytes: 1_100_000_000, clean: 'leftover:sample-runner' },
      { group: 'cleanable', label: 'Engine copies (made again when a game needs them)', bytes: 1_000_000_000, clean: 'engine-copies' },
      { group: 'leftover', label: 'sample-rally', bytes: 312_000_000, clean: 'leftover:sample-rally' },
      // an install that vuretro did not finish (WIZ-ARCHIVE-CRASH)
      ...(unfinishedMock && !unfinishedMock.gone ? [{ group: 'unfinished', label: 'sample-odyssey', bytes: 2_400_000_000, clean: 'unfinished:sample-odyssey' }] : []),
    ],
  }),
  clean_storage: async ({ name }) => {
    unfinishedMock?.cleaned.push(name);
    if (unfinishedMock?.refusal) throw unfinishedMock.refusal;
    if (name !== 'unfinished:sample-odyssey') return 1_000_000_000;
    if (unfinishedMock) unfinishedMock.gone = true;
    return 2_400_000_000;
  },
  set_pc_install_agreed: async () => {},
  inspect_pc_installer: async ({ file }) => ({ file, name: 'Sample Game', kind: 'inno', silent: true, size: 123456789, preinstalled: false }),
  install_pc_game: async ({ file, profile }) => {
    await new Promise((r) => setTimeout(r, 1200));
    if (unfinishedMock?.installFails) throw unfinishedMock.installFails;
    return {
      entry: '/roms/pc/' + (profile.name || 'Sample Game') + '.pcgame',
      program: 'C:\\Program Files\\Sample\\game.exe',
      programs: ['C:\\Program Files\\Sample\\game.exe', 'C:\\Program Files\\Sample\\editor.exe'],
      profile: { ...profile, window: profile.window || 'frame' },
      protection: [],
      notes: ['The window is "frame", from what the game uses.'],
    };
  },
  cancel_pc_install: async () => {},
  // WIZ-ARCHIVE (step 5a): the scenario comes from the address, "#archive=arena" and so on (see archiveScenario)
  pick_installer_file: async () => (archiveScenario ? archiveScenario.file : '/Downloads/setup.exe'),
  inspect_pc_archive: async ({ file }) => {
    const sc = archiveScenario;
    await new Promise((r) => setTimeout(r, 400));
    if (sc?.issue && MOCK_INSPECT_KINDS.includes(sc.issue.kind)) throw sc.issue;
    return { ...(sc?.plan ?? F.PLAN_BIG), file };
  },
  unpack_pc_archive: async () => {
    const sc = archiveScenario ?? { plan: F.PLAN_BIG, outcome: F.OUT_GAME };
    mockArchiveCancel = false;
    const total = sc.plan.unpacked_bytes;
    const files = sc.plan.entries;
    const steps = 24;
    for (let i = 1; i <= steps; i++) {
      if (sc.issue && i === 8) throw sc.issue;
      await new Promise((r) => setTimeout(r, 250));
      if (mockArchiveCancel) throw { kind: 'cancelled' };
      const f = sc.hold ? 0.35 : i / steps;
      const p = { job: null, phase: 'unpacking', files_done: Math.round(files * f), files_total: files, bytes_done: Math.round(total * f), bytes_total: sc.noBytes ? null : total };
      for (const fn of archiveListeners) fn(p);
      if (sc.hold) {
        // "hold" stays at a third until Cancel, so the working card can be looked at
        while (!mockArchiveCancel) await new Promise((r) => setTimeout(r, 100));
        throw { kind: 'cancelled' };
      }
    }
    return sc.outcome;
  },
  // the answer to the question, by the kind of the row
  resolve_pc_archive: async ({ job, choice }) => {
    await new Promise((r) => setTimeout(r, 400));
    if (mockAnswerBusy) {
      mockAnswerBusy = false;
      throw { kind: 'busy' };
    }
    if (/setup[^/]*$/i.test(choice)) return { ...F.OUT_INSTALLER, job, rel: choice };
    if (/\.iso$/i.test(choice)) return { ...F.OUT_DISC, job, rel: choice };
    return { ...F.OUT_GAME, job, program_rel: choice };
  },
  cancel_pc_archive: async () => { mockArchiveCancel = true; },
  discard_pc_archive: async ({ job }) => {
    if (typeof window !== 'undefined') (window.__archiveDiscards ??= []).push(job); // counted by library:archive-ask
  },
  install_pc_archive: async ({ pick, profile }) => {
    await new Promise((r) => setTimeout(r, 1200));
    const program = 'C:\\Program Files\\' + (profile.name || 'Game') + '\\' + pick.split('/').pop();
    return { entry: '/roms/pc/' + (profile.name || 'Game') + '.pcgame', program, programs: [program], profile, protection: [], notes: [], runtimes_failed: archiveScenario?.runtimesFailed === true };
  },
  launch_demo: async () => mockOpen(null, 'demo'),
};

// ---- controls ----
const mockPads = [{ id: 'mock-xbox', name: 'Xbox Wireless Controller' }, { id: 'mock-dual', name: 'DualSense Wireless Controller' }];
const mockPadNames = {};
const mockControls = () => ({
  config: {
    players: [
      { device: { kind: 'auto' }, deadzone: 0.35, stick_as_dpad: true,
        keyboard: { up: ['Up'], down: ['Down'], left: ['Left'], right: ['Right'], down_right: ['M'], up_left: ['I'], b: ['Z'], a: ['X'], y: ['A'], x: ['S'], l: ['Q'], r: ['E'], l2: ['W'], r2: ['R'], select: ['RightShift', 'Key5'], start: ['Enter', 'Key1'] },
        gamepad: { up: ['DPadUp'], down: ['DPadDown'], left: ['DPadLeft'], right: ['DPadRight'], b: ['South'], a: ['East'], y: ['West'], x: ['North'], l: ['LeftTrigger'], r: ['RightTrigger'], l2: ['LeftTrigger2'], r2: ['RightTrigger2'], l3: ['LeftThumb'], r3: ['RightThumb'], select: ['Select'], start: ['Start'] } },
      { device: { kind: 'auto' }, deadzone: 0.35, stick_as_dpad: true,
        keyboard: { up: ['I'], down: ['K'], left: ['J'], right: ['L'], b: ['N'], a: ['M'], y: ['H'], x: ['G'], select: ['Key6'], start: ['Key2'] },
        gamepad: { up: ['DPadUp'], down: ['DPadDown'], left: ['DPadLeft'], right: ['DPadRight'], b: ['South'], a: ['East'], y: ['West'], x: ['North'], l: ['LeftTrigger'], r: ['RightTrigger'], l2: ['LeftTrigger2'], r2: ['RightTrigger2'], l3: ['LeftThumb'], r3: ['RightThumb'], select: ['Select'], start: ['Start'] } },
      { device: { kind: 'auto' }, deadzone: 0.35, stick_as_dpad: true,
        keyboard: { up: ['NumPad8'], down: ['NumPad5'], left: ['NumPad4'], right: ['NumPad6'], b: ['NumPad1'], a: ['NumPad2'], y: ['NumPad0'], x: ['NumPad3'], select: ['NumPad7'], start: ['NumPad9'] },
        gamepad: { up: ['DPadUp'], down: ['DPadDown'], left: ['DPadLeft'], right: ['DPadRight'], b: ['South'], a: ['East'], y: ['West'], x: ['North'], l: ['LeftTrigger'], r: ['RightTrigger'], l2: ['LeftTrigger2'], r2: ['RightTrigger2'], l3: ['LeftThumb'], r3: ['RightThumb'], select: ['Select'], start: ['Start'] } },
      { device: { kind: 'auto' }, deadzone: 0.35, stick_as_dpad: true, keyboard: {},
        gamepad: { up: ['DPadUp'], down: ['DPadDown'], left: ['DPadLeft'], right: ['DPadRight'], b: ['South'], a: ['East'], y: ['West'], x: ['North'], l: ['LeftTrigger'], r: ['RightTrigger'], l2: ['LeftTrigger2'], r2: ['RightTrigger2'], l3: ['LeftThumb'], r3: ['RightThumb'], select: ['Select'], start: ['Start'] } },
    ],
  },
  pads: mockPads.map((p) => ({ id: p.id, name: mockPadNames[p.id] ?? p.name })),
});
mock.rename_pad = async ({ id, name }) => {
  const n = name.split(/\s+/).filter(Boolean).join(' ').slice(0, 40);
  if (n) mockPadNames[id] = n;
  else delete mockPadNames[id];
  return mockControls().pads;
};
mock.get_controls = async () => mockControls();
mock.default_controls = async () => mockControls().config;
mock.set_controls = async ({ config }) => config;

// ---- game settings ----
const DEFAULT_GAME = {
  window_scale: 2, sound: true, volume: 100, sync_display: true, pause_on_blur: false, crt: false, rewind: false,
  fast_forward: 4, ff_sound: false, resume: false, lcd: false, scale2x: false, integer_scale: false, smooth: false, fullscreen: false, rumble: true, auto_coin: false,
};
let mockGame = { ...DEFAULT_GAME };
mock.import_roms = async () => [];
mock.apply_patch = async ({ rom }) => ({ source: rom, ok: true, message: 'added to gba as Sample [patch].gba' });
mock.remove_rom = async ({ path }) => void goneGames.add(path);
mock.remove_roms = async ({ paths }) => paths.map((p) => (goneGames.add(p), p)).map((p) => ({ source: p, ok: true, message: 'removed' }));
mock.get_game_settings = async () => ({ ...mockGame });
mock.set_game_settings = async ({ settings }) => ((mockGame = { ...settings }), { ...mockGame });

// ---- preview images, macros, reveal ----
mock.get_covers = async ({ paths }) => (homeMock ? homeCovers(paths) : {});
mock.generate_covers = async () => {};
// UI-PCART: the three answers of the backend: an icon (a data URL), null (no usable icon) and no entry (not known yet; the real backend
// then reads the exe and says so with `icons-updated`, which a plain browser has no way to send)
const PIXEL_PNG = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==';
function mockIcon() {
  if (typeof document === 'undefined') return PIXEL_PNG;
  const c = document.createElement('canvas');
  c.width = c.height = 64;
  const g = c.getContext('2d');
  const grad = g.createLinearGradient(0, 0, 64, 64);
  grad.addColorStop(0, '#f6c744');
  grad.addColorStop(1, '#d9480f');
  g.fillStyle = grad;
  g.fillRect(4, 4, 56, 56);
  g.fillStyle = '#1b1b1b';
  g.fillRect(20, 20, 24, 24);
  return c.toDataURL('image/png');
}
mock.get_pc_icons = async ({ paths }) => {
  const out = {};
  for (const p of paths) {
    if (p === '/roms/pc/Sample Runner.zip') out[p] = mockIcon();
    else if (p === '/roms/pc/Sample Tycoon.zip') out[p] = null;
  }
  return out;
};
mock.generate_pc_icons = async () => {};
let mockMacros = { global: [], systems: {}, games: {}, profiles: {}, active: {} };
// "#winmacros" (ui-shots library:windows-macros, DEF-019): macros, a profile and the one in use are already saved for Windows. The page's
// `mockSavedMacros` holds them, then whatever the Macros page saved last, so the scenario can compare the two
const winMacros = typeof location !== "undefined" && location.hash.includes("winmacros");
if (winMacros) {
  const m = (id) => ({ id, name: id, enabled: true, player: 0, key: 'Q', pad: null, kind: 'turbo', actions: ['b'], rate_hz: 15, steps: [], repeat: false, notation: null, mirror: false, auto_facing: false });
  mockMacros = { global: [m('for every game')], systems: { windows: [m('for windows')] }, games: { 'steam:620': [m('for steam')] }, profiles: { 'steam:620': [{ id: 'p1', name: 'Profile 1', macros: [m('in profile')] }] }, active: { 'steam:620': 'p1' } };
  globalThis.mockSavedMacros = structuredClone(mockMacros);
}
mock.get_macros = async () => mockMacros;
mock.set_macro_profile = async ({ game, profile }) => {
  const key = game.split(/[\\/]/).pop().replace(/\.[^.]*$/, '').toLowerCase();
  if (profile) mockMacros.active[key] = profile;
  else delete mockMacros.active[key];
  return mockMacros;
};
mock.compile_move = async ({ notation }) => {
  const text = (notation ?? '').trim();
  if (!text) throw 'type a move first, for example 236P';
  const bad = text.match(/DM|special/i);
  if (bad) throw `"${bad[0]}" is not a move I can play (use directions like 236 and the buttons A B C D)`;
  const steps = [{ actions: ['down'], ms: 50 }, { actions: ['down', 'right'], ms: 50 }, { actions: ['right', 'b'], ms: 50 }];
  return { steps, total_ms: 150 };
};
mock.set_macros = async ({ config }) => {
  mockMacros = config;
  if (winMacros) globalThis.mockSavedMacros = structuredClone(config);
  return config;
};
mock.reveal_path = async () => {};
// STEAM-1 slice 2: Steam takes the uninstall request and asks the person in its own window
mock.steam_uninstall_game = async () => {
  // counted for ui-shots (VST-61b: none while the game is open or starting)
  if (typeof window !== 'undefined') window.__uninstallCalls = (window.__uninstallCalls ?? 0) + 1;
  if (steamOpenHash) await steamOpens.press('uninstall');
  return null;
};

// STEAM-1 (see `#steam=` above)
mock.steam_status = async () => steamStatusNow();
mock.setup_steam = async () => {
  if (steamNow.state === 'settingUp') throw { kind: 'busy', log: null, logShown: null };
  steamSet('settingUp');
  const steps = ['space', 'engine', 'prefix', 'windows10', 'download', 'install', 'firstStart'];
  for (const step of steps) {
    steamProgress({ step, percent: step === 'engine' || step === 'download' ? 0 : null });
    await wait(60);
    if (steamNow.state !== 'settingUp') {
      throw { kind: 'cancelled', log: null, logShown: null };
    }
  }
  if (steamRoute.startsWith('failed-')) {
    steamSet('incomplete');
    throw { kind: steamRoute.slice(7), log: STEAM_LOG, logShown: STEAM_LOG.replace(/^\/Users\/me\//, '~/') };
  }
  steamSet(steamRoute === 'ready' ? 'ready' : steamOpens.state === 'stopped' ? 'stopped' : 'signedOut');
  return steamStatusNow();
};
mock.cancel_steam_setup = async () => {
  if (steamNow.state === 'settingUp') steamSet('incomplete');
};
mock.open_steam = async () => {
  if (typeof window !== 'undefined') window.__openCalls = (window.__openCalls ?? 0) + 1; // counted for ui-shots (VSS-12)
  if (steamOpenHash) return steamOpens.press('open');
  if (steamNow.state === 'stopped') steamSet('starting');
};
mock.steam_sign_shown = async (a) => {
  if (typeof window !== 'undefined') (window.__steamSigns ??= []).push(a.sign);
  steamOpens.signShown(a);
};
mock.steam_space = async () => ({ bytes: 2_300_000_000 });
mock.remove_steam = async () => {
  if (steamNow.state === 'settingUp') throw { kind: 'busy', log: null, logShown: null };
  steamSet('notSetUp');
  return { freed: 2_300_000_000 };
};

// per-system overrides and key bindings, kept in memory for browser development
const NO_OVERRIDE = Object.fromEntries(OVERRIDABLE_FIELDS.map((f) => [f, null]));
const mockOverrides = {};
const mockSystemControls = {};
const scoped = (system) => {
  const ov = mockOverrides[system] ?? {};
  const eff = { ...mockGame };
  for (const k of OVERRIDABLE_FIELDS) if (ov[k] != null) eff[k] = ov[k];
  return { effective: eff, inherited: { ...mockGame }, overridden: { ...NO_OVERRIDE, ...ov }, recommended: { integer_scale: true, crt: false, lcd: true } };
};
mock.get_scoped_settings = async ({ system }) => (system ? scoped(system) : { effective: { ...mockGame }, inherited: { ...mockGame }, overridden: { ...NO_OVERRIDE } });
mock.set_system_override = async ({ system, overrides }) => {
  const clean = Object.fromEntries(Object.entries(overrides).filter(([, v]) => v != null));
  if (Object.keys(clean).length) mockOverrides[system] = clean;
  else delete mockOverrides[system];
  return scoped(system);
};
const mockGameOv = {};
mock.get_game_override = async ({ path }) => {
  const ov = mockGameOv[path] ?? {};
  const eff = { ...mockGame };
  for (const k of OVERRIDABLE_FIELDS) if (ov[k] != null) eff[k] = ov[k];
  return { effective: eff, inherited: { ...mockGame }, overridden: { ...NO_OVERRIDE, ...ov } };
};
mock.set_game_override = async ({ path, overrides }) => {
  const clean = Object.fromEntries(Object.entries(overrides).filter(([, v]) => v != null));
  if (Object.keys(clean).length) mockGameOv[path] = clean;
  else delete mockGameOv[path];
  return mock.get_game_override({ path });
};
const mockGameControls = {};
mock.get_controls_for_game = async ({ path }) => ({ config: mockGameControls[path] ?? (await mock.get_controls()).config, custom: !!mockGameControls[path], pads: [], dongle_waiting: false });
mock.set_controls_for_game = async ({ path, config }) => ((mockGameControls[path] = config), mock.get_controls_for_game({ path }));
mock.reset_controls_for_game = async ({ path }) => (delete mockGameControls[path], mock.get_controls_for_game({ path }));
const controlsView = async (system) => ({ config: mockSystemControls[system] ?? (await mock.get_controls()).config, custom: !!mockSystemControls[system], pads: [], dongle_waiting: false });
mock.get_controls_for = async ({ system }) => (system ? controlsView(system) : { ...(await mock.get_controls()), custom: false });
mock.set_controls_for = async ({ system, config }) => ((mockSystemControls[system] = config), controlsView(system));
mock.reset_controls_for = async ({ system }) => (delete mockSystemControls[system], controlsView(system));

// "#backupmock" (ui-shots settings:data:backup-*, BACKUP-SAVES-SKIPPED-1): the page's `mockBackup` has the files a person would choose and what the
// backend says; a text is an error, and so is an object with a `code` (`BackupError`). `hold`: how long it works, in ms.
const backupMock = typeof location !== "undefined" && location.hash.includes("backupmock") ? (globalThis.mockBackup = { dest: null, src: null }) : null;
const backupSays = (what, answer) => {
  const says = backupMock?.[what];
  if (typeof says === 'string' || says?.code) throw says;
  return { ...answer, ...says };
};
const backupWorks = () => new Promise((r) => setTimeout(r, backupMock?.hold ?? 0));
mock.create_backup = async ({ dest }) => (await backupWorks(), backupSays('made', { path: dest, files: 12, bytes: 480000, older_kept: false, left_out: [], left_out_more: 0, cards_kept: [] }));
mock.inspect_backup = async () => backupSays('holds', { format: 1, app_version: '0.1.3', created: Math.floor(Date.now() / 1000) - 86400, includes: ['settings.json', 'library.json', 'config', 'dats', 'saves'], cards: [], missing: [], missing_more: 0 });
mock.restore_backup = async ({ src }) => (await backupWorks(), backupSays('restored', { path: src, files: 12, bytes: 480000, older_kept: false, left_out: [], left_out_more: 0, cards_kept: [] }));
mock.export_library = async () => (backupSays('exported', {}), 5);

// "#gonegames" (ui-shots library:gone-*, DEF-021): the page's `mockGone` takes a game out of the list and puts it back while a page is open.
// `refresh()` reloads the list as after a game was closed (`fail`: the reload fails), `slow` delays the answers about key bindings and one game (ms), and
// `writes` holds everything the page asked to save, in order.
if (goneMock) {
  Object.assign(goneMock, { fail: false, slow: 0, writes: [], drop: (p) => goneGames.add(p), restore: (p) => goneGames.delete(p), refresh: () => goneMock.exited(null) });
  globalThis.mockGone = goneMock;
  const wrap = (cmd, before) => {
    const real = mock[cmd];
    mock[cmd] = async (a) => (await before(a), real(a));
  };
  wrap('get_overview', () => { if (goneMock.fail) throw 'the library cannot be read'; });
  for (const cmd of ['get_controls_for', 'get_controls_for_game', 'default_controls', 'get_game_override']) wrap(cmd, () => goneMock.slow && new Promise((r) => setTimeout(r, goneMock.slow)));
  for (const cmd of ['set_controls', 'set_controls_for', 'set_controls_for_game', 'set_game_settings', 'set_system_override', 'set_game_override', 'set_macros']) wrap(cmd, (a) => void goneMock.writes.push({ cmd, ...structuredClone(a) }));
}

if (playingRoute) {
  const key = decodeURIComponent(playingRoute[2]);
  mockOpen(key === 'demo' ? null : key, key === 'demo' ? 'demo' : undefined, !playingRoute[1]);
  // ui-shots: what was asked of the backend about playing, and the game ending by itself
  const lockMock = (globalThis.mockLock = { calls: [], end: () => gameExitedFn(gameExited(null)) });
  for (const cmd of ['launch_game', 'play_steam_game', 'launch_native', 'launch_demo', 'stop_game']) {
    const real = mock[cmd];
    mock[cmd] = (a) => (lockMock.calls.push(cmd), real(a));
  }
}

// SEC-AUDIT-1.3: "#data=<case>" (the cases are in dataNotices.fixtures.js) starts with a damaged file, or a save fails soon after
// the page listens. ui-shots and the tests go on from there with `globalThis.dataMock`: fail(file, why), save(file), found(...).
const dataCase = typeof location !== 'undefined' ? DATA_CASES[/[#,]data=([\w-]+)/.exec(location.hash)?.[1]] : null;
const dataNow = dataPlayer();
dataCase?.start?.(dataNow);
if (dataCase) {
  const reveal = mock.reveal_path;
  const link = mock.set_rom_dir;
  let refused = null;
  globalThis.dataMock = {
    ...dataNow,
    revealed: [],
    refuseLink: (why) => (refused = why), // the next linked folder cannot be saved
    quickExit: () => gameExitedFn(gameExited(MOCK_QUICK_EXITS.onlinefix)),
  };
  mock.reveal_path = async (a) => (globalThis.dataMock.revealed.push(a.path), reveal(a));
  mock.set_rom_dir = async (a) => (await link(a), void (refused && dataNow.fail('settings', refused)));
}
mock.data_notices = async () => dataNow.now();
/** The `data-notice` listener of the page. */
export function mockDataNoticeListen(fn) {
  const stop = dataNow.listen(fn);
  const t = dataCase?.later ? setTimeout(() => dataCase.later(dataNow), 600) : null;
  return () => (clearTimeout(t), stop());
}

export { mock, DEFAULT_GAME };
