<script>
  import { onMount } from 'svelte';
  import { app, messageNow, closeMessage, refresh, covers, loadCovers, loadIcons, scheduleCovers, handleMenu, installLine, escapeBack, onPreparing, onPrepared, steamGamesChanged } from './lib/store.svelte.js';
  import { api } from './lib/api.js';
  import { toast, toasts, dlg } from './lib/ui.svelte.js';
  import { startDataNotices, dataCardDrawn } from './lib/dataNotices.svelte.js';
  import { startBackupNotices, unkept } from './lib/backupNotices.svelte.js';
  import { showQuickExit, titleFor } from './lib/quickExit.js';
  import { checkAtStart } from './lib/update.svelte.js';
  import { startUpdateNotice } from './lib/updateNotice.svelte.js';
  import Sidebar from './components/Sidebar.svelte';
  import Home from './components/Home.svelte';
  import Library from './components/Library.svelte';
  import NativeGames from './components/NativeGames.svelte';
  import Cores from './components/Cores.svelte';
  import Controls from './components/Controls.svelte';
  import Settings from './components/Settings.svelte';
  import Macros from './components/Macros.svelte';
  import ContextMenu from './components/ContextMenu.svelte';
  import ConfirmDialog from './components/ConfirmDialog.svelte';
  import Toasts from './components/Toasts.svelte';
  import DownloadBanner from './components/DownloadBanner.svelte';
  import PlayingBanner from './components/PlayingBanner.svelte';
  import QuickExitCard from './components/QuickExitCard.svelte';
  import SteamWaitCard from './components/SteamWaitCard.svelte';
  import SteamDialog from './components/SteamDialog.svelte';
  import { steam, initSteam, closeSteamDialog, setupSteam, stopSteamSetup, openSteam, revealSteamLog } from './lib/steam.svelte.js';
  import SteamOpeningCard from './components/SteamOpeningCard.svelte';
  import { cardLift } from './lib/steamOpening.js';
  import { steamView, openingContext, syncOpeningMessage, hideOpening, dismissFixNotice } from './lib/steamOpening.svelte.js';
  import AboutDialog from './components/AboutDialog.svelte';
  import SupportDialog from './components/SupportDialog.svelte';
  import RestoredDialog from './components/RestoredDialog.svelte';
  import PcWizard from './components/PcWizard.svelte';
  import { startGamepadNav } from './lib/gamepadNav.js';
  import { homeInput, homeStatus } from './lib/homeState.svelte.js';
  import { SIDEBAR_RAIL } from './lib/layout.js';

  // Settings remembers where it was opened from only while it is open
  $effect(() => {
    if (app.view !== 'settings' && app.settingsOrigin) app.settingsOrigin = null;
  });

  // STEAM-STARTING-1: what else is on the screen decides which card has the place (steamOpening.js)
  let playDrawn = $state(false);
  let setupDrawn = $state(false);
  let front = $state(document.hasFocus());
  let winW = $state(0);
  let playingBox = $state(null);
  let bannerStop = $state(true); // the Playing banner has its Stop: a message stands above it
  let messageBox = $state(null);
  let setupBox = $state(null);
  const side = $derived(app.sidebarFolded ? SIDEBAR_RAIL : app.sidebarW);
  $effect(() => {
    openingContext({
      front, playWait: !!app.steamWait, play: playDrawn, home: app.view === 'home', setup: setupDrawn, steamSetup: steam.open || steam.running, signIn: steam.open && steam.phase === 'signin',
      message: !!messageNow({ behind: true }), components: !!app.baseNotice, playing: !!app.playing, toast: toasts.length > 0, covered: dlg.open || !!app.dialog || !!app.pcWizard,
    });
  });
  $effect(() => {
    if (steamView.now.failure || app.quickExit) syncOpeningMessage(app);
  });

  // SEC-AUDIT-1.3, BACKUP-SYSTEM-1: a data notice or a card about a backup stands in the place of the message card, one at a time
  const message = $derived(messageNow());
  const dataNotice = $derived(message && message !== 'message' ? message : null);
  let dataWas = false; // read by the card's own effects, which run before this one
  $effect(() => {
    dataWas = !!dataNotice;
    if (dataNotice && !dataNotice.code) dataCardDrawn(dataNotice);
  });

  /** The opening card went with the focus on its X: to the button Steam was opened from, never to nothing. */
  function focusAfterCard() {
    const order = app.view === 'home' ? ['[data-play]', '[data-more]', '[data-zone="topbar"]'] : ['aside .more', 'aside .addbtn', 'aside button'];
    const all = order.flatMap((s) => [...document.querySelectorAll(s)]);
    all.find((b) => !b.disabled && b.getClientRects().length)?.focus();
  }

  onMount(() => {
    refresh();
    checkAtStart();
    initSteam();
    const stopNotice = startUpdateNotice();
    let off = [];
    startDataNotices().then((f) => off.push(f));
    // closing a game no longer replaces its picture: it keeps the one it had; a Windows game that closed by itself right
    // after it started is explained (PC-QUICKEXIT-1)
    api.onGameExited((payload) => {
      app.playing = null;
      refresh();
      showQuickExit(app, payload);
      app.playingPath = null;
    }).then((f) => off.push(f));
    api.onPcPreparing(onPreparing).then((f) => off.push(f));
    api.onPcPrepared(onPrepared).then((f) => off.push(f));
    api.onCoversUpdated((path) => loadCovers([path])).then((f) => off.push(f));
    api.onSteamGamesChanged(() => steamGamesChanged()).then((f) => off.push(f));
    api.onIconsUpdated((path) => loadIcons([path])).then((f) => off.push(f));
    api.onMenu(handleMenu).then((f) => off.push(f));
    // Play fetches the core a game needs: show how far it is
    api.onCoreDownloading((core) => (app.downloading = { core, percent: 0 })).then((f) => off.push(f));
    api
      .onCoreProgress((p) => {
        if (app.downloading?.core === p.core) app.downloading.percent = p.percent;
        if (p.core in app.installing) app.installing[p.core] = p.percent;
      })
      .then((f) => off.push(f));
    api.onCoversDone(() => scheduleCovers()).then((f) => off.push(f));
    // the lines of the build while Road Rash is being set up
    api.onNativeInstallLog(installLine).then((f) => off.push(f));
    startBackupNotices();
    // a pad on the Controls screen is being recorded, not used to move around; Home takes the directions in its own zones
    const stopNav = startGamepadNav(() => app.capturing, { onCommand: (cmd) => homeInput.handle?.(cmd) ?? false });
    return () => {
      stopNav();
      stopNotice();
      off.forEach((f) => f());
    };
  });
</script>

<!-- No browser menu (Reload, Inspect…) anywhere: this is an app. Text fields keep the
     system's Cut / Copy / Paste menu. Screens that have their own menu stop the event. -->
<svelte:window bind:innerWidth={winW} onfocus={() => (front = true)} onblur={() => (front = false)} onkeydown={escapeBack} oncontextmenu={(e) => { if (!(e.target instanceof HTMLElement && e.target.closest('input, textarea'))) e.preventDefault(); }} />

<!-- Home fills the window (R3): the sidebar is not hidden but unmounted, so its window listeners and tooltips do not run behind it -->
<div class="shell" class:moving={app.foldMoving} style="grid-template-columns: {app.view === 'home' ? '1fr' : `${side}px 1fr`}">
  {#if app.view !== 'home'}<Sidebar />{/if}
  <main>
    {#if app.view === 'home'}
      <!-- Home draws its own loading state (flat tiles, no blocking text) -->
      <Home />
    {:else if !app.loaded}
      <div class="loading">Loading…</div>
    {:else if app.view === 'library'}
      <Library />
    {:else if app.view === 'native'}
      <NativeGames />
    {:else if app.view === 'cores'}
      <Cores />
    {:else if app.view === 'macros'}
      <Macros />
    {:else if app.view === 'settings'}
      <Settings />
    {:else}
      <Controls />
    {/if}
  </main>
  <ContextMenu />
  <ConfirmDialog />
  <SteamDialog phase={steam.open ? steam.phase : null} step={steam.step} percent={steam.percent} issue={steam.issue}
    incomplete={steam.status?.state === 'incomplete'} failedAt={steam.failedAt} signin={steamView.now.dialog}
    onsetup={setupSteam} onretry={setupSteam} onclose={closeSteamDialog} onstop={stopSteamSetup} onopen={openSteam} onreveal={revealSteamLog}
  />
  {#if app.dialog === 'about'}
    <AboutDialog onclose={() => (app.dialog = null)} />
  {:else if app.dialog === 'support'}
    <SupportDialog onclose={() => (app.dialog = null)} />
  {:else if app.dialog === 'restored'}
    <RestoredDialog cards={unkept.cards} onclose={() => location.reload()} />
  {/if}
  {#if app.pcWizard}
    {#key app.pcWizard}
      <!-- a window that cannot be drawn says so and closes, instead of not opening for no reason -->
      <svelte:boundary onerror={(e) => { toast(`The window could not open: ${e}`, 'error'); app.pcWizard = null; }}>
        <PcWizard />
      </svelte:boundary>
    {/key}
  {/if}
  <Toasts above={bannerStop ? (playingBox?.height ?? null) : null} />
  <DownloadBanner hideNotice={steamView.now.hideComponents} bind:drawn={setupDrawn} bind:size={setupBox} />
  <PlayingBanner bind:size={playingBox} bind:canStop={bannerStop} />
  <QuickExitCard qx={steamView.now.hideMessage || message !== 'message' ? null : app.quickExit} data={dataNotice} floor={dataNotice && homeStatus.state === 'empty' ? homeStatus.emptyFloor : null}
    title={app.quickExit ? titleFor(app.quickExit, app.overview?.games) : null}
    home={app.view === 'home'} covered={app.view === 'home' && toasts.length > 0 && (!app.playing || bannerStop)} above={playingBox?.height ?? null} bind:size={messageBox}
    ondismiss={closeMessage} onreveal={() => api.reveal(app.quickExit.log)} onshow={(path) => api.reveal(path).catch(() => {})} onfocuslost={() => dataWas && focusAfterCard()} onopensteam={openSteam}
  />
  <!-- STEAM-1 2.7: while Play waits for Steam; Stop waiting is the stop request the waits look at -->
  <SteamWaitCard wait={app.steamWait} line={app.preparing} home={app.view === 'home'} bind:drawn={playDrawn} onopensteam={openSteam} onstop={() => api.stopGame()} />
  <SteamOpeningCard opening={steamView.now.opening} notice={steamView.now.notice} home={app.view === 'home'} {side} moving={app.foldMoving}
    above={playingBox?.height ?? null} lift={cardLift({ winW, side, message: messageBox, playing: playingBox, setup: setupBox })} floor={setupBox ? setupBox.height + 30 : 0}
    onhide={hideOpening} ondismiss={dismissFixNotice} onhold={(held) => openingContext({ held })} onfocuslost={focusAfterCard}
  />
</div>

<style>
  .shell { display: grid; height: 100%; }
  .shell.moving { transition: grid-template-columns .24s cubic-bezier(.3, .8, .3, 1); }
  @media (prefers-reduced-motion: reduce) { .shell.moving { transition: none; } }
  main { min-width: 0; overflow: hidden; display: flex; }
  .loading { margin: auto; color: var(--muted); }
</style>
