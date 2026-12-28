<script>
  /**
   * Home (UI-09): the console-style screen. One shelf of tiles, a big picture of the focused game behind, one Play button.
   * This component owns the focus (an index model, not geometry: homeFocus.js), the session memory (homeState.svelte.js) and
   * the wiring of the pure modules; the pieces are in ./home. It never keeps a counter of play time (R71) and makes no
   * request of its own beyond the app's existing commands (R23).
   */
  import { onMount, tick, untrack } from 'svelte';
  import {
    app, covers, icons, pinCovers, play, toggleFavorite, renameGame, applyPatch, removeRom, chooseCover, openPcSettings, retryBase, baseFailedOf, pcTool, openPcFolder, openSettings,
    uninstallSteam,
  } from '../lib/store.svelte.js';
  import { openSteam } from '../lib/steam.svelte.js';
  import { steamView } from '../lib/steamOpening.svelte.js';
  import { isSteam, isOpen } from '../lib/steamGames.js';
  import { ctx, dlg, openMenu, openMenuAt, confirmDialog, answerDialog, toast } from '../lib/ui.svelte.js';
  import { api } from '../lib/api.js';
  import { removeCopy } from '../lib/removal.js';
  import { gameMenuItems, insertRetryItem } from '../lib/gameMenu.js';
  import { homeTabs, homeShelf, keepFocus, restoreFocus, rememberFocus, shelfHolding } from '../lib/homeShelf.js';
  import { busy, homePill, lockNote } from '../lib/playLock.js';
  import { homeState, homeMove, firstFocus } from '../lib/homeFocus.js';
  import { systemMenuRows, showSystemControl, validSystem, systemButton, homeEmptyMessage, indexAfterSystemChange } from '../lib/homeSystem.js';
  import { homeInfo, captionLine, playAction } from '../lib/homeInfo.js';
  import { homeScale, TILE, PITCH, BAND, CAPTION_TOP, FOCUS_SCALE, homeMenuCap, homeTileMenuLimits, homeSlotWidth, pointerMoved } from '../lib/homeLayout.js';
  import { home, homeInput, homeStatus } from '../lib/homeState.svelte.js';
  import { motion, blurIsOn, fadeIsOn, startMotion, stopMotion, motionWindow } from '../lib/motion.svelte.js';
  import { slotPicture, slotKey, analyze } from '../lib/heroCanvas.js';
  import TopBar from './home/TopBar.svelte';
  import Shelf from './home/Shelf.svelte';
  import Hero from './home/Hero.svelte';
  import InfoBlock from './home/InfoBlock.svelte';
  import Actions from './home/Actions.svelte';
  import HomeEmpty from './home/HomeEmpty.svelte';
  import RenameDialog from './home/RenameDialog.svelte';
  import SystemMenu from './home/SystemMenu.svelte';

  const nowSecs = () => Date.now() / 1000;
  let root = $state();
  let playEl = $state();
  let moreEl = $state();
  let u = $state(typeof window === 'undefined' ? 1 : homeScale(window.innerWidth, window.innerHeight));
  let winW = $state(typeof window === 'undefined' ? 1920 : window.innerWidth);

  // ---- the data -------------------------------------------------------------------------------------------------
  const ov = $derived(app.overview);
  const loading = $derived(!app.loaded);
  const noGames = $derived(app.loaded && !ov?.games?.length);
  const tabs = $derived(homeTabs(ov));
  // UI-40: the chosen system, or null = All when it is no longer a valid choice (no games left, switched off, fewer than two systems): the list never goes blank for a stale choice
  const system = $derived(validSystem(ov, home.system));
  const list = $derived(homeShelf(ov, home.tab, home.query, nowSecs(), system));
  $effect(() => {
    if (app.loaded && home.system && !system) home.system = null; // forgotten for good, silently (REQ-UI40-14)
  });
  const sysName = (id) => ov?.systems.find((s) => s.id === id)?.name ?? id;

  // Opening: the first time the first tile of Games, afterwards what R78 remembers (the neighbour if the game is gone).
  home.query = '';
  home.searchOpen = false;
  home.systemOpen = false;
  let cur = $state(0);
  let dragging = $state(false); // the shelf is being dragged with the pointer (UI-32)
  let view = $state(null); // and the tile nearest to the anchor meanwhile
  let seen = { list: [], path: null, at: 0 };
  {
    const lists = {};
    for (const t of homeTabs(app.overview)) lists[t.id] = homeShelf(app.overview, t.id, '', nowSecs(), validSystem(app.overview, home.system));
    const r = restoreFocus(home.memory, lists);
    home.tab = r.tab;
    cur = r.index;
    seen = { list: [], path: lists[r.tab]?.[r.index]?.path ?? null, at: r.index };
  }
  const game = $derived(cur >= 0 ? (list[cur] ?? null) : null);

  $effect(() => {
    if (!tabs.some((t) => t.id === home.tab)) home.tab = 'games';
  });

  // The shelf changed (a refresh after a game, a favourite, a search): keep the focus on the same game, else its neighbour (R15, R75).
  $effect(() => {
    const l = list;
    untrack(() => {
      const at = keepFocus(seen.list, l, seen.path, seen.at);
      seen = { list: l, path: l[at]?.path ?? null, at };
      if (at !== cur) cur = at;
      if (inShelf()) focusTile();
    });
  });

  // R78: remember where the focus rests
  $effect(() => {
    const l = list, i = cur, t = home.tab;
    if (l[i]) untrack(() => (home.memory = rememberFocus(home.memory, t, l, i)));
  });

  function go(i) {
    cur = i;
    seen = { list, path: list[i]?.path ?? null, at: i };
    motionWindow();
  }

  // ---- what rests: slots, hero, panel ----------------------------------------------------------------------------
  // Everything that needs the backend waits until the focus has rested 150 ms (R26, R39): a held key changes tile and title only.
  let rest = $state(untrack(() => game));
  let restTimer;
  $effect(() => {
    const g = game;
    untrack(() => {
      clearTimeout(restTimer);
      if (!g || !rest) rest = g;
      else if (g.path === rest.path) rest = g;
      else restTimer = setTimeout(() => (rest = g), 150);
    });
    return () => clearTimeout(restTimer);
  });

  let slots = $state({ path: null, list: [], loaded: false });
  let slotsSeq = 0;
  $effect(() => {
    const path = rest?.path ?? null;
    void app.overview; // a game ended: look again (the label and the picture follow R71)
    const mine = ++slotsSeq;
    untrack(() => {
      if (slots.path !== path) slots = { path, list: [], loaded: false };
      if (!path) return;
      api.saveSlots(path).then(
        (l) => { if (mine === slotsSeq) slots = { path, list: l, loaded: true }; },
        () => { if (mine === slotsSeq) slots = { path, list: [], loaded: false }; },
      );
    });
  });

  const loaded = $derived(!!game && slots.path === game.path && slots.loaded);
  const slotList = $derived(loaded ? slots.list : []);
  const info = $derived(game ? homeInfo(game, slotList, loaded, { systemName: sysName(game.system) }) : null);
  // UI-39: while the shelf is dragged the title and info line are those of the tile under the frame (`view`); everything else (hero, Play, panel) stays on the start game until release
  const capGame = $derived(view != null ? (list[view] ?? game) : game);
  const capLine = $derived(capGame ? captionLine(capGame, { systemName: sysName(capGame.system) }) : '');
  const action = $derived(game ? playAction(game, slotList, loaded) : null);
  const pill = $derived(game ? homePill(app, game) : null); // what the pill says while a game is open or starting (PLAY-LOCK-01)

  // the newest save state's picture for the panel, kept only when it is plausible (the hero rule, R22)
  let thumb = $state(null);
  let thumbSeq = 0;
  $effect(() => {
    const g = game, s = slotList;
    const mine = ++thumbSeq;
    untrack(() => {
      thumb = null;
      if (!g || !s.length) return;
      const newest = playAction({ ...g, blocked: null }, s, true).slot ?? s[0].slot;
      const slot = s.find((x) => x.slot === newest);
      if (!slot?.has_thumb) return;
      slotPicture(g.path, slot.slot, slot.saved_at).then(async (url) => {
        if (!url || mine !== thumbSeq) return;
        const r = await analyze(slotKey(g.path, slot.slot, slot.saved_at), url);
        if (mine === thumbSeq && r.ok) thumb = url;
      });
    });
  });

  // covers: only the games near the focus are asked for (the shared store makes previews only for these, R14)
  $effect(() => {
    const l = list, i = view ?? cur; // a drag shows tiles far from the current one: their covers are wanted, and not trimmed (UI-32)
    untrack(() => {
      pinCovers(l.slice(Math.max(0, i), i + 10).map((g) => g.path).concat(l[i] ? [l[i].path] : []));
      if (l.length > 300) {
        // a library of thousands: do not keep every picture in memory because Home passed it once (tech-design 3 (3))
        const keep = new Set(l.slice(Math.max(0, i - 100), i + 100).map((g) => g.path));
        for (const g of l) if (!keep.has(g.path) && g.path in covers) delete covers[g.path];
      }
    });
  });

  // ---- focus ----------------------------------------------------------------------------------------------------
  const zoneEls = (zone) => (root ? [...root.querySelectorAll(`[data-zone="${zone}"]`)].filter((e) => !e.disabled && e.getClientRects().length) : []);
  const currentTile = () => root?.querySelector('[data-zone="shelf"][data-current]');
  const inShelf = () => !!document.activeElement?.closest?.('[data-zone="shelf"]');
  function focusTile() {
    tick().then(() => currentTile()?.focus({ preventScroll: true }));
  }
  /** After a tab change or an empty result: the first tile, or (nothing there) the selected tab (D19). */
  function landOnShelf() {
    tick().then(() => (currentTile() ?? root?.querySelector('[data-tab][aria-selected="true"]') ?? zoneEls('welcome')[0])?.focus({ preventScroll: true }));
  }

  function focusState() {
    const a = document.activeElement;
    const zone = a?.closest?.('[data-zone]')?.dataset.zone;
    const topbar = zoneEls('topbar');
    const actions = zoneEls('actions');
    const tabIndex = Math.max(0, topbar.findIndex((e) => e.getAttribute('aria-selected') === 'true' || e.tagName === 'INPUT'));
    const z = zone === 'topbar' || zone === 'actions' ? zone : 'shelf';
    const index = z === 'topbar' ? topbar.indexOf(a) : z === 'actions' ? actions.indexOf(a) : cur;
    // an empty tab with the focus outside the strip: any key lands on the selected tab (D19, V98)
    if (!list.length && z === 'shelf') return { ...homeState({ shelf: 0, topbar: topbar.length, actions: actions.length, tabIndex }), zone: 'shelf', index: -1 };
    return homeState({ shelf: list.length, topbar: topbar.length, actions: actions.length, tabIndex, tile: cur, zone: z, index });
  }

  /** One direction or shoulder command. Returns true when Home took it (the pad then does nothing else with it). */
  function move(cmd) {
    if (!root || overlay) return false;
    if (dragging) return true; // the pad does not move the shelf under a drag (DRG17)
    if (noGames) {
      const w = zoneEls('welcome');
      if (!w.includes(document.activeElement) && !zoneEls('topbar').includes(document.activeElement)) w[0]?.focus();
      else if (cmd === 'right' || cmd === 'left' || cmd === 'down' || cmd === 'up') stepWelcome(cmd);
      return true;
    }
    const s = focusState();
    const next = homeMove(s, cmd);
    if (next === s && !(s.zone === 'shelf' && !s.counts.shelf)) return true;
    if (next.zone === 'shelf') {
      if (next.index !== cur) go(next.index);
      focusTile();
    } else {
      zoneEls(next.zone)[next.index]?.focus({ preventScroll: true });
    }
    return true;
  }

  // the first-run buttons and the bar are walked in reading order (the pad has no other way to them)
  function stepWelcome(cmd) {
    const all = [...zoneEls('topbar'), ...zoneEls('welcome')];
    const i = all.indexOf(document.activeElement);
    const n = cmd === 'right' || cmd === 'down' ? i + 1 : i - 1;
    all[Math.min(all.length - 1, Math.max(0, n))]?.focus();
  }

  // ---- overlays: while one is open Home does not act on the shelf behind it (R51) -----------------------------
  const overlay = $derived(ctx.open || dlg.open || !!home.renaming || !!app.pcWizard || !!app.dialog || home.systemOpen);
  let opener = null;
  let landOn = null; // set by the System menu's Tab: where to go instead of back to the button
  let wasOverlay = false;
  $effect(() => {
    const o = overlay;
    untrack(() => {
      if (wasOverlay && !o) {
        // R19: back to the control that opened it (the "..." button), else the current tile
        tick().then(() => {
          const el = opener?.isConnected && !opener.disabled ? opener : null;
          const to = landOn;
          landOn = null;
          if (to) return to();
          (el ?? currentTile() ?? zoneEls('welcome')[0])?.focus({ preventScroll: true });
        });
      }
      wasOverlay = o;
    });
  });

  // ---- starting a game ------------------------------------------------------------------------------------------
  /**
   * A press on the pill or on the current tile. While a game is open or starting nothing starts (R75, PLAY-LOCK-01 4.2): another
   * game leads to the open one, whose tile leads to its pill, whose press asks before it stops the game.
   */
  function press(from) {
    if (!game) return;
    if (!pill) return play(game, action?.slot ?? null); // a blocked game says why, as in the Library
    if (pill.kind === 'locked') return showBusyGame();
    if (pill.kind === 'stop') return from === 'tile' ? playEl?.focus({ preventScroll: true }) : askStop();
  }

  /** The focus goes to the game that is open or starting, on a wider shelf when this one does not list it. */
  function showBusyGame() {
    const { key } = busy(app);
    const to = shelfHolding(ov, { tab: home.tab, query: home.query, system }, key, nowSecs());
    if (!to) return play(game); // on no shelf: the refusal says which game it is
    if (home.query !== to.query) [home.query, home.searchOpen] = [to.query, false];
    [home.tab, home.system, cur] = [to.tab, to.system, to.index];
    seen = { list: [], path: key, at: to.index };
    motionWindow();
    focusTile();
  }

  let asking = $state(null); // the key of the game the open question is about
  async function askStop() {
    const { key, title } = busy(app);
    opener = playEl; // the focus comes back to the pill, whatever the answer
    asking = key;
    const yes = await confirmDialog({
      title: `Stop ${title}?`, message: 'The game closes at once. Anything it has not saved is lost.', note: isSteam(game) ? 'Steam stays open.' : '',
      confirmLabel: 'Stop game', cancelLabel: 'Keep playing', danger: true, glyph: 'warn',
    });
    asking = null;
    if (!yes || app.playingPath !== key) return;
    // the pill changes when the app says that the game is gone, never from this press
    api.stopGame().catch((e) => toast(String(e), 'error'));
  }
  // the game ended by itself while the question was open: nothing is left to ask
  $effect(() => {
    if (asking && app.playingPath !== asking) untrack(() => answerDialog(false));
  });

  // ---- the "..." menu: one definition shared with the Library (gameMenu.js) ---------------------------------------
  const menuActions = {
    play: (g, slot) => play(g, slot ?? null),
    favorite: (g) => toggleFavorite(g),
    rename: (g) => (home.renaming = g.path),
    reveal: (g) => api.reveal(g.path),
    patch: (g) => applyPatch(g),
    remove: async (g) => {
      if (await confirmDialog(removeCopy([g]))) removeRom(g);
    },
    chooseCover: (g) => chooseCover(g),
    pcSettings: (g) => openPcSettings(g),
    pcRetryBase: (g) => retryBase(g),
    pcTool: (g, tool) => pcTool(g, tool),
    pcFolder: (g, where) => openPcFolder(g, where),
    openSteam: () => openSteam(),
    uninstallSteam: (g) => uninstallSteam(g),
  };
  const itemsFor = (g) => gameMenuItems(g, menuActions, { home: true, lock: () => lockNote(app, g.path), baseFailed: !!app.baseFailed[g.path], busy: !!app.preparing || !!app.playing, open: isOpen(app, g), steamOpening: () => steamView.now.row, slots: slots.path === g.path && slots.loaded ? slots.list : [] });

  /** "Open X: drive" for each drive besides C: of a Windows game, added to the menu that is open (as the Library does). */
  /** "Retry Windows components" when a failure of the base step is recorded: read after the menu opened, added to it. */
  async function addRetryEntry(g) {
    if (!(await baseFailedOf(g)) || !ctx.open) return;
    insertRetryItem(ctx.items, g, menuActions, !!app.preparing || !!app.playing);
  }

  async function addDriveEntries(g) {
    let letters = [];
    try {
      letters = await api.pcDrives(g.path);
    } catch {
      return;
    }
    if (!letters.length || !ctx.open) return;
    const open = ctx.items.find((i) => i.label === 'Open folder');
    const at = open?.children.findIndex((i) => i.label === 'C: drive') ?? -1;
    if (at < 0) return;
    open.children.splice(at + 1, 0, ...letters.map((l) => ({ label: `${l.toUpperCase()}: drive`, action: () => openPcFolder(g, `drive:${l}`) })));
  }

  function openMore() {
    if (!game || !playEl || !moreEl) return;
    const p = playEl.getBoundingClientRect();
    const m = moreEl.getBoundingClientRect();
    // anchored to the button row: the menu stands 16 design pixels above Play at the left margin and never covers the buttons
    opener = moreEl;
    // the menu's top never rises above the bar's bottom + 24u: taller than that it scrolls (V102)
    const cap = homeMenuCap({ playTop: p.top, barBottom: root.querySelector('[data-bar]').getBoundingClientRect().bottom, u });
    openMenuAt({ left: p.left, right: m.right, top: p.top - 16 * u + 4, bottom: p.bottom }, itemsFor(game), game.title, { home: true, cap });
    if (game.system === 'windows' && !isSteam(game)) addDriveEntries(game), addRetryEntry(game);
  }

  function tileMenu(e, i) {
    go(i);
    const g = list[i];
    opener = null;
    tick().then(() => (opener = currentTile()));
    // V102b: the same room as the "..." menu, measured from the bar: below the bar + 24u, inside the safe margin, scrolling when taller
    const limits = homeTileMenuLimits({ barBottom: root.querySelector('[data-bar]').getBoundingClientRect().bottom, winHeight: window.innerHeight, u });
    openMenu(e, itemsFor(g), g.title, { home: true, limits });
    if (g.system === 'windows' && !isSteam(g)) addDriveEntries(g), addRetryEntry(g);
  }

  async function saveName(name) {
    const g = list.find((x) => x.path === home.renaming);
    home.renaming = null;
    if (!g) return;
    try {
      await renameGame(g, name.trim() ? name : null);
    } catch (e) {
      toast(String(e), 'error');
    }
  }

  // ---- the top bar's actions -------------------------------------------------------------------------------------
  let bartop = $state();
  let padClick = false;
  const leave = () => (app.view = 'library');

  function chooseTab(id) {
    if (id === home.tab) return landOnShelf();
    home.tab = id;
    home.query = '';
    home.searchOpen = false;
    // the first tab visit puts the focus on the first tile (R42); a tab seen before returns to its game (R78)
    const lists = { [id]: homeShelf(ov, id, '', nowSecs(), system) };
    const r = restoreFocus({ tab: id, at: home.memory.at }, lists);
    cur = r.index;
    seen = { list: [], path: lists[id][r.index]?.path ?? null, at: r.index };
    motionWindow();
    landOnShelf();
  }

  // ---- the System menu (UI-40) ------------------------------------------------------------------------------------
  let sysMenu = $state();
  let sysAnchor = $state({ right: 0, barBottom: 0 });
  let still = $state(false); // the strip is replaced at once after a system change (screen-spec 5)
  const sysButtonEl = () => root?.querySelector('[data-system]');
  const sysShown = $derived(showSystemControl(ov) && !noGames && !loading);
  const sysBtn = $derived(systemButton(ov, system));
  const sysRows = $derived(systemMenuRows(ov));

  function openSystem() {
    const b = sysButtonEl();
    if (!b || home.systemOpen) return;
    const r = b.getBoundingClientRect();
    sysAnchor = { right: r.right, barBottom: root.querySelector('[data-bar]').getBoundingClientRect().bottom };
    opener = b;
    home.systemOpen = true;
  }
  /** Close the menu with no change. `why` 'tab' moves the focus on to the next item of the bar, 'tab-back' to the previous. */
  function closeSystem(why = 'esc') {
    if (!home.systemOpen) return;
    if (why === 'tab' || why === 'tab-back') {
      landOn = () => {
        const bar = zoneEls('topbar');
        const i = bar.indexOf(sysButtonEl());
        (bar[i + (why === 'tab' ? 1 : -1)] ?? bar[i])?.focus({ preventScroll: true });
      };
    }
    home.systemOpen = false;
  }
  /** Choose a system (null = All): the tab and the search text stay; the current game stays when it is listed, else the first tile (REQ-UI40-21). */
  function chooseSystem(id) {
    const next = id ?? null;
    closeSystem();
    if (next === system) return;
    const to = homeShelf(ov, home.tab, home.query, nowSecs(), next);
    const at = indexAfterSystemChange(to, game?.path ?? null);
    home.system = next;
    home.memory = { ...home.memory, at: {} };
    still = true;
    cur = at;
    seen = { list: to, path: to[at]?.path ?? null, at };
    motionWindow();
    tick().then(() => requestAnimationFrame(() => (still = false)));
  }

  async function openSearch() {
    home.searchOpen = true;
    await tick();
    bartop?.focusField();
  }
  async function closeSearch() {
    home.searchOpen = false;
    home.query = '';
    await tick();
    root?.querySelector('[data-search]')?.focus({ preventScroll: true });
  }
  function onSearchIcon() {
    // a click made by the pad's A opens the Library's own search, where the system keyboard can be used (R43)
    if (padClick || document.documentElement.dataset.input === 'pad') return librarySearch();
    openSearch();
  }
  async function librarySearch() {
    app.view = 'library';
    await new Promise((r) => setTimeout(r, 50));
    document.querySelector('input[aria-label="Search games"]')?.focus();
  }
  function typed() {
    cur = 0;
    seen = { list, path: null, at: 0 };
  }

  // ---- keyboard ---------------------------------------------------------------------------------------------------
  const KEYS = { ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down', PageUp: 'pageup', PageDown: 'pagedown', Home: 'home', End: 'end' };
  function onkeydown(e) {
    if (e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.key === 'Escape') {
      // the search is an overlay of its own: the first Escape clears the text, the second closes the field (V65)
      if (home.searchOpen && !overlay) {
        e.preventDefault();
        if (home.query) {
          home.query = '';
          typed();
        } else closeSearch();
      }
      return;
    }
    if (overlay) return;
    const t = e.target;
    const inField = t instanceof HTMLElement && t.closest('input, textarea');
    if (inField) {
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        focusTile();
      }
      return;
    }
    if (e.key === '/') {
      e.preventDefault();
      return openSearch();
    }
    const cmd = KEYS[e.key];
    if (cmd && move(cmd)) e.preventDefault();
  }

  // the pad: Home takes the directions and LB/RB in its own zones; A and B go on as everywhere (A clicks, B is Escape)
  function onCommand(cmd) {
    if (document.documentElement.dataset.input === 'mouse') document.documentElement.dataset.input = 'pad'; // V52: a pad press brings the ring back
    if (home.systemOpen) {
      // the System menu takes Up and Down itself; A clicks the focused row, B is Escape (both go on as everywhere)
      if (cmd === 'up' || cmd === 'down') sysMenu?.step(cmd);
      return cmd !== 'a' && cmd !== 'b';
    }
    if (overlay) return false;
    if (cmd === 'a') {
      padClick = true;
      queueMicrotask(() => (padClick = false));
      return false;
    }
    if (cmd === 'b') return false;
    return move(cmd);
  }

  // V52: after a real mouse move there is no ring (data-input="mouse"); the next key press brings it back with no click, a pad press too (onCommand)
  let lastPointer = null;
  function onPointerMove(e) {
    const moved = pointerMoved(lastPointer, e);
    lastPointer = { x: e.clientX, y: e.clientY };
    if (moved) document.documentElement.dataset.input = 'mouse';
  }
  function onAnyKey() {
    if (document.documentElement.dataset.input === 'mouse') delete document.documentElement.dataset.input;
  }

  onMount(() => {
    window.addEventListener('mousemove', onPointerMove, { passive: true });
    window.addEventListener('keydown', onAnyKey, true);
    homeInput.handle = onCommand;
    homeInput.find = openSearch;
    startMotion();
    return () => {
      homeStatus.state = null;
      homeStatus.firstFocusAt = 0;
      window.removeEventListener('mousemove', onPointerMove);
      window.removeEventListener('keydown', onAnyKey, true);
      if (document.documentElement.dataset.input === 'mouse') delete document.documentElement.dataset.input;
      document.documentElement.style.removeProperty('--home-slot');
      homeInput.handle = null;
      homeInput.find = null;
      stopMotion();
      document.documentElement.style.removeProperty('--home-u');
    };
  });
  $effect(() => document.documentElement.style.setProperty('--home-u', `${u}px`));
  // the slot of the "Playing" banner and of a toast (V104, V105): as wide as the room left of the progress panel (560u with a thumbnail, 400u without, none when Home shows no panel)
  $effect(() => {
    const panel = noGames || loading || !game ? 0 : loaded && slotList.length > 0 ? 560 : 400;
    document.documentElement.style.setProperty('--home-slot', `${homeSlotWidth({ width: winW, u, panel })}px`);
  });

  // What the update toast needs to know (R89): Home's state, and when the first tile got the focus (the 1500 ms start).
  const dataState = $derived(loading ? 'loading' : noGames ? 'empty' : list.length ? 'shelf' : 'empty-tab');
  $effect(() => {
    homeStatus.state = dataState;
  });
  const markFocused = () => {
    if (!homeStatus.firstFocusAt) homeStatus.firstFocusAt = performance.now();
  };

  // The first focus (R16, R80), taken once, when the data is there. At a cold start Home mounts before the overview
  // arrives, so it waits for `loading` to end; opened from the Library it is loaded already and this runs at once.
  // Only if nothing in Home has the focus yet (V124): a key or click during loading is not undone.
  // Later, an empty library that gets its first game (an import while Home is open) lands on the first tile.
  let firstDone = false;
  let hadGames = false;
  $effect(() => {
    const has = !noGames && !loading;
    untrack(() => {
      if (loading) return;
      if (!firstDone) {
        firstDone = true;
        hadGames = has;
        tick().then(() => {
          const a = document.activeElement;
          const what = firstFocus({ loading: false, noGames, hasTile: !!currentTile(), movedByUser: !!a && a !== document.body && !!root?.contains(a) });
          if (what === 'welcome') zoneEls('welcome')[0]?.focus({ preventScroll: true });
          else if (what === 'tile') currentTile().focus({ preventScroll: true });
          else if (what === 'tab') landOnShelf();
          if (!noGames) markFocused();
        });
        return;
      }
      if (has && !hadGames) {
        focusTile();
        markFocused();
      }
      hadGames = has;
    });
  });

  const emptyMessage = $derived(homeEmptyMessage({
    tab: home.tab, tabLabel: tabs.find((x) => x.id === home.tab)?.label ?? 'this tab', query: home.query,
    systemName: system ? ov?.systems.find((x) => x.id === system)?.name ?? system : null,
  }));

  const blur = $derived(blurIsOn());
  const fade = $derived(fadeIsOn());
  const heroSlots = $derived(rest && slots.path === rest.path ? { list: slots.list, loaded: slots.loaded } : null);
</script>

<svelte:window onkeydown={onkeydown} onresize={() => { u = homeScale(window.innerWidth, window.innerHeight); winW = window.innerWidth; }} />

<section
  bind:this={root} class="home" class:calm={!fade} aria-label="Home screen" inert={overlay}
  style="--u: {u}px; --tile: {TILE}; --pitch: {PITCH}; --band: {BAND}; --cap: {CAPTION_TOP}; --focus-scale: {FOCUS_SCALE}; --sx: 5vw; --sy: 5vh; --ring: max(3px, calc(4 * var(--u))); --gap: max(2px, calc(3 * var(--u)))"
  data-state={dataState}
>
  <Hero game={noGames || loading ? null : rest} cover={rest ? (covers[rest.path] ?? null) : null} slots={heroSlots} {blur} {fade} />

  <TopBar
    bind:this={bartop} {tabs} tab={home.tab} empty={noGames || loading} searchOpen={home.searchOpen} bind:query={home.query}
    system={{ ...sysBtn, shown: sysShown, chosen: !!system }} systemOpen={home.systemOpen} onsystem={openSystem}
    onback={leave} onsettings={() => openSettings()} onsearch={onSearchIcon} ontab={chooseTab} oninput={typed}
  />

  {#if loading}
    <div class="skeleton" aria-hidden="true">
      {#each Array(8) as _, i (i)}<i style="left: calc({i * PITCH} * var(--u))"></i>{/each}
    </div>
    <div class="bars" aria-hidden="true"><i></i><i></i></div>
  {:else if noGames}
    <HomeEmpty />
  {:else if !list.length}
    <div class="msg" role="status">
      <h2>{emptyMessage.title}</h2>
      {#if emptyMessage.line}<p>{emptyMessage.line}</p>{/if}
    </div>
  {:else}
    <Shelf
      {list} {cur} tab={home.tab} {covers} {icons} {u} {still} locked={overlay} bind:dragging bind:view onrefocus={focusTile}
      onpick={(i) => { go(i); focusTile(); }} onplay={() => press('tile')} oncontext={tileMenu}
      onstep={(n) => { go(Math.min(list.length - 1, Math.max(0, cur + n))); }}
    />
    {#if game && info && action}
      <InfoBlock {game} {info} title={capGame.title} line={capLine} hasSlots={loaded && slotList.length > 0} {thumb} />
      <Actions bind:play={playEl} bind:more={moreEl} {game} {action} {pill} open={ctx.open && ctx.home} onplay={() => press('pill')} onmore={openMore} />
    {/if}
  {/if}

  <div class="hints" aria-hidden="true">
    {#if noGames || home.systemOpen}<span><kbd>A</kbd> Select</span>{:else if action && !action.disabled && !pill}<span><kbd>A</kbd> {action.label === 'Resume' ? 'Resume' : 'Play'}</span>{/if}
    <span><kbd>B</kbd> Back</span>
  </div>
</section>

{#if home.systemOpen}
  <SystemMenu bind:this={sysMenu} rows={sysRows} value={system} anchor={sysAnchor} onchoose={chooseSystem} onclose={closeSystem} />
{/if}

{#if home.renaming}
  {@const g = list.find((x) => x.path === home.renaming)}
  {#if g}<RenameDialog game={g} onsave={saveName} oncancel={() => (home.renaming = null)} />{/if}
{/if}

<style>
  .home { position: relative; flex: 1; min-width: 0; min-height: 0; overflow: hidden; background: var(--bg); color: var(--text); font-size: calc(24 * var(--u)); }
  /* with reduced motion or after slow frames everything changes at once; the ring and the enlarged tile stay (V55) */
  .home.calm :global(*), .home.calm :global(*::before), .home.calm :global(*::after) { transition: none !important; animation: none !important; }
  @media (prefers-reduced-motion: reduce) { .home :global(*), .home :global(*::before), .home :global(*::after) { transition: none !important; animation: none !important; } }
  .skeleton { position: absolute; left: var(--sx); right: var(--sx); top: calc(var(--sy) + 80 * var(--u)); height: calc(var(--band) * var(--u)); overflow: hidden; z-index: 2; }
  .skeleton i { position: absolute; top: calc(20 * var(--u)); width: calc(var(--tile) * var(--u)); height: calc(var(--tile) * var(--u)); border-radius: calc(16 * var(--u)); background: #131724; }
  .bars { position: absolute; left: var(--sx); top: calc(var(--sy) + var(--cap) * var(--u)); z-index: 3; display: flex; flex-direction: column; gap: calc(8 * var(--u)); }
  .bars i { display: block; border-radius: calc(8 * var(--u)); background: rgba(232, 234, 240, .14); }
  .bars i:first-child { width: calc(420 * var(--u)); height: calc(40 * var(--u)); }
  .bars i:last-child { width: calc(300 * var(--u)); height: calc(24 * var(--u)); }
  .msg { position: absolute; left: var(--sx); top: calc(var(--sy) + 96 * var(--u)); z-index: 3; max-width: calc(100% - 2 * var(--sx)); }
  .msg h2 { font-size: calc(40 * var(--u)); line-height: calc(48 * var(--u)); font-weight: 700; }
  .msg p { margin: calc(8 * var(--u)) 0 0; font-size: calc(24 * var(--u)); line-height: calc(32 * var(--u)); color: var(--text-2); }
  .hints { position: absolute; right: var(--sx); bottom: var(--sy); height: calc(32 * var(--u)); display: flex; gap: calc(32 * var(--u)); z-index: 3; font-size: calc(22 * var(--u)); color: var(--text-2); align-items: center; transition: opacity .15s; }
  .hints span { display: inline-flex; align-items: center; gap: calc(10 * var(--u)); }
  .hints kbd { width: calc(32 * var(--u)); height: calc(32 * var(--u)); border-radius: calc(8 * var(--u)); border: calc(2 * var(--u)) solid var(--text-2); display: inline-grid; place-items: center; font: 700 calc(20 * var(--u)) var(--font-mono); color: var(--text-2); }
  :global(:root:not([data-input='pad'])) .hints { opacity: 0; visibility: hidden; }
  /* V52: after a mouse move no focused control shows a ring (and Play and the first-run buttons do not keep their focus scale) until the next key or pad press */
  :global(:root[data-input='mouse'] .home [data-zone]:focus-visible:not([aria-expanded='true'])) { box-shadow: none; outline: none; }
  :global(:root[data-input='mouse'] .home :is([data-play], [data-zone='welcome']):focus-visible) { --s: 1; }
</style>
