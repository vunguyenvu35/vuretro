<script>
  import { app, pickRomFiles, pickRomFolder, openPcWizard, linkFolder, unlinkFolder, openSettings, openHome, setSidebarWidth, toggleSidebar, toggleSection } from '../lib/store.svelte.js';
  import { colorOf, isMac } from '../lib/systems.js';
  import { shortcutLabel, HOME_ROW_LABEL } from '../lib/shellNav.js';
  import logo from '../lib/logo-mark.svg';
  import Icon from './Icon.svelte';
  import { steam, steamRow } from '../lib/steam.svelte.js';
  import { rowTitle } from '../lib/steam.js';
  import { openRowLabel } from '../lib/steamOpening.js';
  import { steamView } from '../lib/steamOpening.svelte.js';
  import { tick, untrack, onDestroy } from 'svelte';
  import { slide, fade } from 'svelte/transition';
  import { flip } from 'svelte/animate';
  import { update } from '../lib/update.svelte.js';
  import { SIDEBAR_DEFAULT, SIDEBAR_MIN, SIDEBAR_MAX, filterSystems } from '../lib/layout.js';
  import { tipLabel, splitTip, tipPlace, tipDelay, visiblePart, TIP_GRACE } from '../lib/railtip.js';

  let dragging = $state(false);

  // The list's scrollbar is an overlay: it takes no width (so nothing shifts), is hidden at rest, appears while the list
  // scrolls and fades about a second after the last scroll. The native bar is switched off in CSS; wheel, trackpad and keys
  // still scroll the list. The thumb is a plain element positioned from the scroll position.
  let navEl = $state(null);
  let thumb = $state({ top: 0, height: 0, show: false });
  let thumbTimer = null;
  function onNavScroll() {
    if (tipBtn) tipVia === 'pointer' ? hideTip() : placeTip(); // a scroll takes the pointer away from the item; a focused item moves with it
    const el = navEl;
    if (!el || el.scrollHeight <= el.clientHeight + 1) return;
    const h = Math.max(24, (el.clientHeight * el.clientHeight) / el.scrollHeight);
    const top = (el.scrollTop / (el.scrollHeight - el.clientHeight)) * (el.clientHeight - h);
    thumb = { top, height: h, show: true };
    clearTimeout(thumbTimer);
    thumbTimer = setTimeout(() => (thumb = { ...thumb, show: false }), 1000);
  }

  // The rail's tooltip (UI-05): one shared element, moved to <body> so no list or sidebar can clip it. Each rail item carries
  // its text in `data-tip` and `aria-label` (the same string). A resting pointer shows it after 400 ms, keyboard focus at once;
  // it hides on leave, click, list scroll, window blur, focus leaving and Escape. It never takes the pointer or the focus.
  let tip = $state({ on: false, fade: false, text: '', left: 0, top: 0 });
  let tipEl = $state(null);
  let tipBtn = null; // the item whose tooltip is shown or waiting
  let tipVia = null; // 'pointer' | 'focus'
  let tipTimer = null;
  let tipHiddenAt = 0;
  let dismissed = null; // an item whose tooltip Escape or a click put away: it stays away until a new hover or focus
  const tipParts = $derived(splitTip(tip.text));
  const homeKeys = shortcutLabel(isMac);
  const lab = (text) => ({ 'aria-label': text, 'data-tip': text });
  const tipItem = (e) => (e.target instanceof Element ? e.target.closest('[data-tip]') : null);
  function portal(node) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }
  function hideTip() {
    clearTimeout(tipTimer);
    tipTimer = null;
    if (untrack(() => tip.on)) tipHiddenAt = performance.now();
    tip = { ...untrack(() => tip), on: false, fade: false };
    tipBtn = null;
    tipVia = null;
  }
  function placeTip() {
    if (!tipBtn || !tipEl) return;
    const side = tipBtn.closest('aside').getBoundingClientRect();
    // level with what the list shows of the row (a row half hidden by a short list), the whole box for items outside the list
    const item = visiblePart(tipBtn.getBoundingClientRect(), tipBtn.closest('nav')?.getBoundingClientRect() ?? null);
    const { left, top } = tipPlace({ item, railRight: side.right, w: tipEl.offsetWidth, h: tipEl.offsetHeight, vw: document.documentElement.clientWidth, vh: document.documentElement.clientHeight });
    tip = { ...tip, left, top };
  }
  function showTip(btn, via) {
    const now = performance.now();
    const delay = tipDelay({ via, visible: tip.on, hiddenAt: tipHiddenAt, now });
    const fade = !tip.on && now - tipHiddenAt >= TIP_GRACE; // moving between items is instant, a first appearance fades in
    clearTimeout(tipTimer);
    tipBtn = btn;
    tipVia = via;
    const go = async () => {
      tip = { ...tip, text: btn.dataset.tip };
      await tick();
      if (tipBtn !== btn) return;
      placeTip();
      tip = { ...tip, on: true, fade };
    };
    if (delay === 0) go();
    else tipTimer = setTimeout(go, delay);
  }
  function tipOver(e) {
    if (!rail || e.pointerType === 'touch') return;
    const btn = tipItem(e);
    if (!btn) {
      dismissed = null;
      return hideTip();
    }
    if (btn === dismissed) return;
    dismissed = null;
    if (btn === tipBtn && tipVia === 'pointer') return;
    showTip(btn, 'pointer');
  }
  function tipLeave() {
    dismissed = null;
    hideTip();
  }
  function tipDown(e) {
    if (!rail) return;
    dismissed = tipItem(e);
    hideTip();
  }
  function tipFocusIn(e) {
    const btn = rail ? tipItem(e) : null;
    if (!btn || !btn.matches(':focus-visible')) return;
    dismissed = null;
    showTip(btn, 'focus');
  }
  function tipFocusOut(e) {
    if (e.target === tipBtn) hideTip();
  }
  $effect(() => {
    if (!rail) untrack(hideTip);
  });
  onDestroy(() => clearTimeout(tipTimer));
  function startDrag(e) {
    e.preventDefault();
    dragging = true;
    e.currentTarget.setPointerCapture(e.pointerId);
  }
  function drag(e) {
    if (dragging) setSidebarWidth(e.clientX);
  }
  function endDrag() {
    if (!dragging) return;
    dragging = false;
    setSidebarWidth(app.sidebarW, true);
  }
  /** Arrow keys resize by 16 px (64 with Shift); Home resets. */
  function resizeKey(e) {
    const step = e.shiftKey ? 64 : 16;
    const next = { ArrowLeft: app.sidebarW - step, ArrowRight: app.sidebarW + step, Home: SIDEBAR_DEFAULT }[e.key];
    if (next === undefined) return;
    e.preventDefault();
    setSidebarWidth(next, true);
  }

  // The app's own screens, as a 2×2 block of tiles at the bottom (a list of four rows was a lot
  // of height for four doors).
  const APP = [
    { view: 'cores', icon: 'cores', label: 'Cores', title: 'Cores & BIOS' },
    { view: 'controls', icon: 'controls', label: 'Controls', title: 'Controls' },
    { view: 'macros', icon: 'macros', label: 'Macros', title: 'Macros' },
    { view: 'settings', icon: 'settings', label: 'Settings', title: 'Settings, data and backup' },
  ];

  // the "more ways to add games" menu
  let menu = $state(false);
  let moreBtn = $state(null);
  // STEAM-1: the Steam row, only on a build that has Steam (2.1)
  const steamLabel = $derived(openRowLabel(steam.status, steamView.now));
  function run(action) {
    menu = false;
    action();
  }

  // the search box of the Systems group, and the switch that hides the systems with no games
  let query = $state('');
  let onlyWithGames = $state(false);
  let searching = $state(false);
  let field = $state(null);
  /** the magnifier opens the field (and the group, if it was closed) and puts the cursor in it */
  async function openSearch() {
    searching = true;
    if (app.folded.systems) toggleSection('systems');
    await tick();
    field?.focus();
  }
  /** closing the field also clears what it filtered, so the list is whole again */
  function closeSearch() {
    searching = false;
    query = '';
    onlyWithGames = false;
  }
  const systems = $derived(filterSystems(app.overview?.systems ?? [], query, onlyWithGames, app.view === 'library' ? app.system : null));
  const allSystems = $derived(app.overview?.systems.length ?? 0);
  const rail = $derived(app.sidebarFolded);
  // no motion for people who asked the system for less of it
  const calm = typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  const ms = (n) => (calm ? 0 : n);
  /** a group is shown open in the rail (it has no headings) and when it was not closed */
  const open = (name) => rail || !app.folded[name];

  /** ⌘B / Ctrl+B folds or opens the sidebar. */
  function key(e) {
    if (e.key === 'Escape') {
      menu = false;
      if (tipBtn) {
        dismissed = tipBtn;
        hideTip();
      }
    }
    if ((e.metaKey || e.ctrlKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === 'b' && !(e.target instanceof HTMLElement && e.target.closest('input, textarea'))) {
      e.preventDefault();
      toggleSidebar();
    }
  }

  const total = $derived(app.overview?.games.length ?? 0);
  const recent = $derived(app.overview?.games.filter((g) => g.last_played).length ?? 0);
  const favs = $derived(app.overview?.games.filter((g) => g.favorite).length ?? 0);

  function go(filter, system = null) {
    app.view = 'library';
    app.filter = filter;
    app.system = system;
    app.collection = null;
  }
  function goCollection(name) {
    app.view = 'library';
    app.filter = 'all';
    app.system = null;
    app.collection = name;
  }
  const libActive = (f) => app.view === 'library' && !app.system && !app.collection && app.filter === f;
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<aside class:rail onpointerover={tipOver} onpointerleave={tipLeave} onpointerdown={tipDown} onfocusin={tipFocusIn} onfocusout={tipFocusOut}>
  <button class="brand" onclick={() => go('all')} title={rail ? undefined : 'Vuretro: back to the library'} {...lab('Vuretro: back to the library')}>
    <span class="mark"><img src={logo} alt="" width="40" height="40" /></span>
    <span class="words">
      <span class="name"><b>Vu</b><span class="re">retro</span></span>
      <span class="tag">Play<em>·</em>Save<em>·</em>Resume</span>
    </span>
  </button>

  <button class="fold" onclick={toggleSidebar} {...lab(rail ? 'Open the sidebar · Ctrl/⌘ B' : 'Fold the sidebar')} title={rail ? undefined : 'Fold the sidebar to icons (Ctrl/⌘ B)'}>
    <!-- the user's reference: a panel, a divider near its left and a chevron in the right pane; ‹ folds, › opens (the app's 20 grid, 1.6 round stroke, like Icon.svelte) -->
    <svg viewBox="0 0 20 20" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="1.5" y="3" width="17" height="14" rx="3.4" /><path d="M6 3.4v13.2" /><path d={rail ? 'M10.8 6.8l3.2 3.2-3.2 3.2' : 'M14 6.8L10.8 10l3.2 3.2'} /></svg>
  </button>

  <div class="navwrap">
  <nav bind:this={navEl} onscroll={onNavScroll}>
    <!-- the way to Home (R2): first row, above the Library group; the rail shows the icon with a tooltip that names the shortcut -->
    <button class="homerow" onclick={openHome} {...lab(`${HOME_ROW_LABEL} · ${homeKeys}`)} title={rail ? undefined : `${HOME_ROW_LABEL} (${homeKeys})`}>
      <Icon name="home" size={20} /><span class="nm">{HOME_ROW_LABEL}</span>
    </button>
    <div class="homesep" aria-hidden="true"></div>
    <button class="label head" aria-expanded={open('library')} onclick={() => toggleSection('library')}><span class="chev" class:shut={!open('library')} aria-hidden="true">▾</span>Library</button>
    {#if open('library')}
    <div class="grp" transition:slide={{ duration: ms(170) }}>
    <button class:active={libActive('all')} onclick={() => go('all')} {...lab(tipLabel('All', total))}><Icon name="all" /><span class="nm">All</span> <small>{total}</small></button>
    <button class:active={libActive('recent')} onclick={() => go('recent')} {...lab(tipLabel('Recent', recent))}><Icon name="recent" /><span class="nm">Recent</span> <small>{recent}</small></button>
    <button class:active={libActive('favorites')} onclick={() => go('favorites')} {...lab(tipLabel('Favorites', favs))}><Icon name="favorites" /><span class="nm">Favorites</span> <small>{favs}</small></button>
    </div>
    {/if}

    <button class="label head gap" aria-expanded={open('native')} onclick={() => toggleSection('native')}><span class="chev" class:shut={!open('native')} aria-hidden="true">▾</span>Native games</button>
    {#if open('native')}
    <div class="grp" transition:slide={{ duration: ms(170) }}>
    <button class:active={app.view === 'native'} aria-current={app.view === 'native' ? 'page' : undefined} onclick={() => (app.view = 'native')} {...lab(tipLabel('Programs', app.native.length))}>
      <Icon name="all" /><span class="nm" title="Games that are programs of their own">Programs</span> <small>{app.native.length}</small>
    </button>
    </div>
    {/if}

    <div class="headrow gap">
      <span class="sepline" aria-hidden="true"></span>
      {#if searching}
        <div class="find" class:filled={query || onlyWithGames} transition:slide={{ axis: 'x', duration: ms(200) }}>
          <svg class="mag" viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><circle cx="7" cy="7" r="4.5" fill="none" stroke="currentColor" stroke-width="1.6" /><path d="M10.5 10.5L14 14" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" /></svg>
          <input type="text" placeholder="Find a system" aria-label="Find a system" autocomplete="off" spellcheck="false" bind:value={query} bind:this={field} onkeydown={(e) => e.key === 'Escape' && closeSearch()} />
          <button class="only" class:on={onlyWithGames} aria-pressed={onlyWithGames} aria-label="Only systems that have games" title={onlyWithGames ? 'Showing only systems with games' : 'Show only systems with games'} onclick={() => (onlyWithGames = !onlyWithGames)}>
            <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M2.5 4h11M4.5 8h7M6.5 12h3" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" /></svg>
          </button>
          <button class="x" aria-label="Close the search" title="Close (Esc)" onclick={closeSearch}>
            <svg viewBox="0 0 16 16" width="10" height="10" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" /></svg>
          </button>
        </div>
      {:else}
        <button class="label head" aria-expanded={open('systems')} onclick={() => toggleSection('systems')}>
          <span class="chev" class:shut={!open('systems')} aria-hidden="true">▾</span>Systems
        </button>
        {#if !rail}
          <button class="seek" aria-label="Find a system" title="Find a system" onclick={openSearch}>
            <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><circle cx="7" cy="7" r="4.5" fill="none" stroke="currentColor" stroke-width="1.6" /><path d="M10.5 10.5L14 14" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" /></svg>
          </button>
        {/if}
        <span class="cnt">{allSystems}</span>
      {/if}
    </div>
    {#if open('systems') || searching}
    <div class="grp" transition:slide={{ duration: ms(190) }}>
    {#each systems as s (s.id)}
      <button
        animate:flip={{ duration: ms(180) }}
        in:fade={{ duration: ms(140) }}
        style="--c:{colorOf(s.id)}"
        class:active={app.view === 'library' && app.system === s.id}
        class:off={!s.enabled}
        onclick={() => go('all', s.id)}
        {...lab(tipLabel(s.name, s.game_count, s.enabled ? '' : 'no core'))}
      >
        <span class="sysico" style="color:{colorOf(s.id)}"><Icon name={s.id} /></span><span class="nm" title={s.name}>{s.name}</span> <small>{s.game_count}</small>
      </button>
    {:else}
      <p class="none" in:fade={{ duration: ms(140) }}>No system matches “{query}”.</p>
    {/each}
    </div>
    {/if}

    {#if app.overview?.collections?.length}
      <button class="label head gap" aria-expanded={open('collections')} onclick={() => toggleSection('collections')}><span class="chev" class:shut={!open('collections')} aria-hidden="true">▾</span>Collections</button>
      {#if open('collections')}
      <div class="grp" transition:slide={{ duration: ms(170) }}>
      {#each app.overview.collections as c (c)}
        <button class:active={app.view === 'library' && app.collection === c} onclick={() => goCollection(c)} {...lab(tipLabel(c, app.overview.games.filter((g) => g.tags?.includes(c)).length))}>
          <Icon name="favorites" /><span class="nm" title={c}>{c}</span> <small>{app.overview.games.filter((g) => g.tags?.includes(c)).length}</small>
        </button>
      {/each}
      </div>
      {/if}
    {/if}
  </nav>
  <div class="navthumb" class:show={thumb.show} style="top: {thumb.top}px; height: {thumb.height}px" aria-hidden="true"></div>
  </div>

  <div class="dock">
    <div class="tiles" role="group" aria-label="App">
      {#each APP as t (t.view)}
        <button class="tile" class:active={app.view === t.view} aria-current={app.view === t.view ? 'page' : undefined} title={rail ? undefined : t.title} onclick={() => (app.view = t.view)} {...lab(t.title)}>
          <Icon name={t.icon} size={20} />
          <span>{t.label}</span>
        </button>
      {/each}
    </div>

    <div class="addrow">
      <button class="addbtn" onclick={pickRomFiles} disabled={app.busy} aria-busy={app.busy} {...lab(app.busy ? 'Importing…' : 'Add games')}>
        {#if app.busy}
          <span class="spin" aria-hidden="true"></span> Importing…
        {:else}
          <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="2" stroke-linecap="round" /></svg>
          Add games
        {/if}
      </button>
      <button class="more" bind:this={moreBtn} aria-label="More ways to add games" aria-haspopup="menu" aria-expanded={menu} disabled={app.busy} onclick={(e) => { e.stopPropagation(); menu = !menu; }}>
        <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><circle cx="3.5" cy="8" r="1.3" fill="currentColor" /><circle cx="8" cy="8" r="1.3" fill="currentColor" /><circle cx="12.5" cy="8" r="1.3" fill="currentColor" /></svg>
      </button>

      {#if menu}
        <div class="menu" role="menu" aria-label="Add games" tabindex="-1" onpointerdown={(e) => e.stopPropagation()}>
          <button role="menuitem" onclick={() => run(pickRomFiles)}>
            <Icon name="file" size={16} /><span>Import ROM files…</span>
          </button>
          <button role="menuitem" onclick={() => run(pickRomFolder)}>
            <Icon name="folder" size={16} /><span>Import a folder…</span>
          </button>
          <button role="menuitem" onclick={() => run(openPcWizard)} title="Install a Windows game from its setup.exe, with a wizard">
            <Icon name="windows" size={16} /><span>Install a Windows game…</span>
          </button>
          {#if steamLabel}
            <button role="menuitem" onclick={() => run(() => steamRow(moreBtn))} title={rowTitle(steam.status)}>
              <Icon name="store" size={16} /><span>{steamLabel}</span>
            </button>
          {/if}
          <div class="sep" role="separator"></div>
          {#if app.overview?.rom_dir}
            <div class="linked">
              <div class="lhead"><Icon name="link" size={14} /><span>Linked folder (read in place)</span></div>
              <div class="path mono" title={app.overview.rom_dir}>{app.overview.rom_dir}</div>
              <div class="acts">
                <button onclick={() => run(linkFolder)}>Change</button>
                <button onclick={() => run(unlinkFolder)}>Remove</button>
              </div>
            </div>
          {:else}
            <button role="menuitem" onclick={() => run(linkFolder)} title="Read games from a folder without copying them">
              <Icon name="link" size={16} /><span>Link a folder…</span>
            </button>
          {/if}
          <div class="sep" role="separator"></div>
          <button role="menuitem" onclick={() => run(() => openSettings('data'))} title="Back up, restore, export, and see what takes room on disk">
            <Icon name="data" size={16} /><span>Data and backup…</span>
          </button>
        </div>
      {/if}
    </div>

    {#if update.status === 'available' || update.status === 'installing'}
      <button class="upill" onclick={() => (app.dialog = 'about')} title="Open About to update">
        <span class="dot"></span>{update.status === 'installing' ? 'Updating…' : `Update ${update.version} available`}
      </button>
    {/if}
    {#if app.busy}
      <p class="hint" aria-live="polite">Copying games. Unpacking a disc from an archive can take a minute.</p>
    {:else if app.system}
      <p class="hint">Archives (.zip) go to {app.overview?.systems.find((s) => s.id === app.system)?.name}.</p>
    {:else}
      <p class="hint">Or drop files on the library.</p>
    {/if}
  </div>
  {#if !rail}<div
    class="grip"
    class:on={dragging}
    role="separator"
    aria-orientation="vertical"
    aria-label="Resize the sidebar"
    aria-valuemin={SIDEBAR_MIN}
    aria-valuemax={SIDEBAR_MAX}
    aria-valuenow={app.sidebarW}
    tabindex="0"
    title="Drag to resize, double-click to reset"
    onpointerdown={startDrag}
    onpointermove={drag}
    onpointerup={endDrag}
    onpointercancel={endDrag}
    ondblclick={() => setSidebarWidth(SIDEBAR_DEFAULT, true)}
    onkeydown={resizeKey}
  ></div>{/if}
</aside>

<div class="railtip" class:on={tip.on} class:fade={tip.fade} style="left: {tip.left}px; top: {tip.top}px" aria-hidden="true" bind:this={tipEl} use:portal><span class="tn">{tipParts.name}</span>{#if tipParts.rest}<span class="tc">{tipParts.rest}</span>{/if}</div>

<svelte:window onblur={() => { endDrag(); hideTip(); }} onpointerdown={() => (menu = false)} onkeydown={key} />
{#if dragging}<div class="dragshield"></div>{/if}

<style>
  aside {
    position: relative; min-width: 0; container: side / inline-size;
    /* a faint pink light from the mark at the top left, so the head of the sidebar has depth */
    background: radial-gradient(260px 150px at 40px 28px, color-mix(in srgb, var(--brand-magenta) 8%, transparent), transparent 75%), var(--surface);
    border-right: 1px solid var(--border);
    display: flex; flex-direction: column; padding: 0 10px 14px; gap: 8px; min-height: 0;
  }
  /* a thin strip on the sidebar's right edge: easy to grab, invisible until hovered */
  .grip { position: absolute; top: 0; right: -3px; bottom: 0; width: 7px; cursor: col-resize; z-index: 5; touch-action: none; }
  .grip::after { content: ""; position: absolute; top: 0; bottom: 0; left: 3px; width: 1px; background: transparent; transition: background .12s, box-shadow .12s; }
  .grip:hover::after, .grip:focus-visible::after, .grip.on::after { background: var(--accent); box-shadow: 0 0 0 1px color-mix(in srgb, var(--accent) 35%, transparent); }
  .grip:focus-visible { outline: none; }
  /* while dragging, keep the cursor and ignore what is underneath */
  .dragshield { position: fixed; inset: 0; z-index: 100; cursor: col-resize; user-select: none; }
  /* ---- the brand: the mark, the name, the tagline, over a soft light that comes from the mark ---- */
  .brand {
    position: relative; display: flex; align-items: center; gap: 12px; width: 100%;
    flex: none; box-sizing: border-box; height: var(--strip); margin: 0 0 8px; padding: 0 8px; background: none; border: 0; border-radius: 12px; text-align: left;
  }
  /* the foot line starts in the brand's magenta and fades out into the sidebar's own border colour */
  .brand::after {
    content: ""; position: absolute; left: 8px; right: 8px; bottom: 0; height: 1px;
    background: linear-gradient(90deg, color-mix(in srgb, var(--brand-magenta) 50%, var(--border)), var(--border) 45%, transparent);
  }
  .brand:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  /* the tile is nearly the colour of the sidebar, so it gets a rim of light and a pink shadow to stand off it */
  .mark img {
    display: block; border-radius: 22%;
    box-shadow: 0 0 0 1px rgb(255 255 255 / .1), 0 2px 6px rgb(0 0 0 / .5), 0 10px 22px -10px rgb(255 79 139 / .6);
    transition: transform .18s ease, box-shadow .18s ease;
  }
  .brand:hover .mark img { transform: translateY(-1px); box-shadow: 0 0 0 1px rgb(255 255 255 / .16), 0 3px 8px rgb(0 0 0 / .5), 0 14px 26px -10px rgb(255 79 139 / .85); }
  .brand:active .mark img { transform: translateY(0); }
  .words { display: flex; flex-direction: column; min-width: 0; }
  .name { font: 700 22px/1 var(--font-head); letter-spacing: -.025em; white-space: nowrap; }
  .name b { color: var(--brand-magenta); font-weight: 700; }
  .name .re { color: #f4f1ff; font-weight: 500; }
  .tag { margin-top: 7px; font: 600 8.5px/1 var(--font-body); letter-spacing: .14em; text-transform: uppercase; color: var(--muted); white-space: nowrap; }
  .tag em { font-style: normal; color: var(--accent); margin: 0 .5em; }
  /* a narrow sidebar keeps the mark and the name and drops the tagline */
  @container side (max-width: 190px) { .tag { display: none; } }
  @media (prefers-reduced-motion: reduce) { .mark img { transition: none; } .brand:hover .mark img { transform: none; } }
  .navwrap { position: relative; flex: 1; min-height: 0; display: flex; flex-direction: column; }
  nav { display: flex; flex-direction: column; gap: 2px; overflow-y: auto; overflow-x: hidden; flex: 1; min-height: 0; }
  /* no native scrollbar (it would take width and shift the icons): the overlay thumb below replaces it */
  nav::-webkit-scrollbar { display: none; width: 0; height: 0; }
  .navthumb {
    position: absolute; right: 2px; width: 4px; border-radius: 2px; pointer-events: none; z-index: 5;
    background: color-mix(in srgb, var(--text) 32%, transparent); opacity: 0; transition: opacity .3s;
  }
  .navthumb.show { opacity: 1; }
  @media (prefers-reduced-motion: reduce) { .navthumb { transition: none; } }
  .label { padding: 0 8px; margin: 4px 0; }
  /* the Home row (rail rule: no gap over 10 px between rows, so the hairline takes 9 px with the flex gaps): 36 px high, in the text colour (it is a door, not a filter), a hairline under it inset 8 px */
  nav button.homerow { flex: none; height: 36px; padding-top: 0; padding-bottom: 0; color: var(--text); }
  .homesep { flex: none; height: 1px; margin: 2px 8px; background: var(--border); }
  .grp { display: flex; flex-direction: column; gap: 2px; }
  /* effects: a system's own colour lights its row when it is open, and its icon lifts on hover */
  nav button[style*="--c"].active {
    background: linear-gradient(90deg, color-mix(in srgb, var(--c) 18%, transparent), color-mix(in srgb, var(--c) 3%, transparent) 70%, transparent);
    border-left-color: var(--c); color: var(--text);
    box-shadow: inset 14px 0 18px -16px var(--c);
  }
  nav button[style*="--c"].active small { color: var(--muted); }
  nav button { transition: background .14s, color .14s, border-color .14s, transform .14s; }
  nav button:not(.label):hover { transform: translateX(2px); }
  /* the rail keeps its icons on one centre line: hover shows the fill only (UI-06) */
  aside.rail nav button:not(.label):hover { transform: none; }
  .sysico { transition: transform .18s cubic-bezier(.3, 1.6, .5, 1), filter .18s; }
  nav button:hover .sysico { transform: scale(1.12) rotate(-4deg); filter: drop-shadow(0 0 6px color-mix(in srgb, currentColor 55%, transparent)); }
  @media (prefers-reduced-motion: reduce) {
    nav button, .sysico, .chev, nav .seek { transition: none; }
    nav button:not(.label):hover, nav button:hover .sysico { transform: none; }
  }
  /* a heading that opens and closes its group: the small capitals of the other headings, with a
     chevron, and a count on the right when the group has one */
  nav button.label.head {
    display: flex; align-items: center; gap: 6px; width: 100%; border: 0; border-radius: 6px; background: none; padding: 5px 8px; margin: 4px 0;
    font-size: 10px; letter-spacing: .08em; text-transform: uppercase; font-weight: 600; color: var(--muted);
  }
  nav button.label.head:hover { background: none; color: var(--text); }
  .chev { display: inline-block; font-size: 9px; width: 9px; transition: transform .12s; }
  .chev.shut { transform: rotate(-90deg); }
  .cnt { margin-left: auto; font-weight: 500; letter-spacing: 0; font-variant-numeric: tabular-nums; color: var(--faint); }
  /* the Systems heading: the title opens and closes the group, a magnifier at its end opens the search */
  .headrow { display: flex; align-items: center; gap: 2px; min-height: 30px; }
  .headrow nav button.label.head, .headrow .label.head { flex: none; width: auto; }
  .headrow .cnt { margin-left: auto; padding-right: 8px; }
  nav .seek {
    flex: none; display: grid; place-items: center; width: 26px; height: 26px; padding: 0; border: 0; border-radius: 7px;
    background: none; color: var(--faint); transition: color .14s, background .14s, transform .18s;
  }
  nav .seek:hover { background: var(--surface-2); color: var(--accent); transform: scale(1.1); }
  /* the field grows out of the magnifier to the width of the row: a magnifier, the text, the "with games" switch and a close button */
  .find {
    flex: 1; min-width: 0; display: flex; align-items: center; gap: 2px; height: 30px; padding: 0 3px 0 9px; border-radius: 9px; overflow: hidden;
    background: var(--surface-2); border: 1px solid color-mix(in srgb, var(--accent) 55%, var(--border)); color: var(--accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 12%, transparent);
  }
  .mag { flex: none; margin-right: 6px; }
  .find input { flex: 1; min-width: 0; height: 100%; padding: 0; border: 0; background: none; color: var(--text); font-size: 12.5px; }
  .find input::placeholder { color: var(--faint); }
  .find input:focus, .find input:focus-visible { outline: none; }
  .find button, nav .find button {
    flex: none; display: grid; place-items: center; width: 24px; height: 24px; padding: 0; border: 0; border-left: 0; border-radius: 6px; background: none; color: var(--faint);
  }
  .find button:hover { background: color-mix(in srgb, var(--text) 8%, transparent); color: var(--text); }
  .find button.only.on { color: var(--accent); background: color-mix(in srgb, var(--accent) 16%, transparent); }
  .none { margin: 4px 10px; color: var(--faint); font-size: 12px; }
  /* the fold button is a quiet square inside the sidebar, flush at the right end of the brand strip (4 px clear of the sidebar's border, the hover box never touches it), level with the name so the tagline stays clear (never on the edge, where it
     would collide with the corner of the page); it is always shown, quiet (--faint) until the pointer or the focus is on it */
  .fold {
    position: absolute; top: 8px; right: 4px; z-index: 6; width: 28px; height: 28px; display: grid; place-items: center; padding: 0;
    border-radius: 8px; border: 1px solid transparent; background: none; color: var(--faint); transition: color .12s, background .12s, border-color .12s;
  }
  /* a narrow sidebar (at its 180 px minimum the name ends 4 px past where the button starts): the brand tightens so the name and
     the button never overlap */
  @container side (max-width: 175px) {
    aside:not(.rail) .brand { gap: 8px; padding-left: 4px; }
  }
  .fold:hover { color: var(--text); background: var(--hover); border-color: var(--border); }
  .fold:active { background: var(--border); color: var(--text); }
  .fold:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
  /* ---- the rail: icons only ---- */
  aside.rail { padding: 0 6px 12px; }
  aside.rail .words, aside.rail .nm, aside.rail small, aside.rail .label.head, aside.rail .tile span, aside.rail .hint, aside.rail .upill { display: none; }
  aside.rail .brand { justify-content: center; padding: 0; }
  aside.rail nav button { justify-content: center; border-left-width: 0; border-radius: 8px; padding: 8px 0; }
  aside.rail .tiles { grid-template-columns: 1fr; }
  aside.rail .tile { padding: 9px 0; }
  aside.rail .addbtn { padding: 10px 0; font-size: 0; gap: 0; }
  aside.rail .more { display: none; }
  aside.rail .gap { margin-top: 8px; }
  /* the Systems heading has nothing to say in the rail (its count lives in the tooltips): it becomes a 9 px row with a hairline */
  aside.rail .headrow.gap { display: block; position: relative; flex: none; height: 9px; min-height: 0; margin-top: 0; }
  aside.rail .headrow > *:not(.sepline) { display: none; }
  .sepline { display: none; }
  aside.rail .sepline { display: block; position: absolute; left: 8px; right: 8px; top: 4px; height: 1px; background: var(--border); }
  /* in the rail there is no room beside the mark: the button is a full-width row under it, always shown */
  aside.rail .fold { position: static; width: 100%; height: 32px; margin: -2px 0 2px; }
  aside.rail .fold:hover { background: var(--hover); }
  .gap { margin-top: 16px; }
  nav button {
    display: flex; align-items: center; gap: 10px; text-align: left; background: none; border: 0; white-space: nowrap;
    border-left: 3px solid transparent; padding: 7px 8px; border-radius: 0 6px 6px 0; color: var(--muted);
  }
  nav button:hover { background: var(--hover); color: var(--text); }
  nav button.active { color: var(--accent); background: var(--surface-2); border-left-color: var(--accent); }
  nav button.off { opacity: .62; }
  /* the name takes the free space and is cut with an ellipsis; the count stays in its own column */
  .nm { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  small { flex: none; min-width: 2.2ch; text-align: right; color: var(--faint); font-variant-numeric: tabular-nums; }
  /* UI-10 C10: on the hover fill --faint is 3.73:1, --muted 5.11:1 (an active system row's count too: it is not the row's text colour) */
  nav button:hover small { color: var(--muted); }
  nav button :global(svg) { flex: none; opacity: .85; transition: opacity .12s; }
  nav button:hover :global(svg), nav button.active :global(svg) { opacity: 1; }
  .sysico { display: inline-flex; flex: none; }
  i { width: 8px; height: 8px; border-radius: 50%; flex: none; }
  /* the rail's tooltip: one box, fixed to the window (moved to <body>), never in the layout, never under the pointer */
  .railtip {
    position: fixed; z-index: 300; box-sizing: border-box; width: max-content; max-width: 280px; padding: 6px 10px;
    border-radius: 8px; border: 1px solid var(--border); background: var(--surface-2); box-shadow: 0 8px 24px rgb(0 0 0 / .5);
    font: 500 12.5px/1.3 var(--font-body); color: var(--text); overflow-wrap: anywhere;
    pointer-events: none; opacity: 0; visibility: hidden; transition: none;
  }
  .railtip.on { opacity: 1; visibility: visible; }
  .railtip.on.fade { transition: opacity .12s; }
  .railtip .tc { color: var(--muted); font-weight: 400; }
  @media (prefers-reduced-motion: reduce) { .railtip.on.fade { transition: none; } }
  /* ---- the dock: app screens and adding games, always at the bottom ---- */
  .dock { position: relative; display: flex; flex-direction: column; gap: 10px; padding: 12px 2px 2px; border-top: 1px solid var(--border); }
  .tiles { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .tile {
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 5px;
    padding: 10px 4px 8px; background: var(--surface-2); border: 1px solid var(--border); border-radius: 10px;
    color: var(--muted); font-size: 12px; transition: color .12s, border-color .12s, background .12s;
  }
  .tile :global(svg) { opacity: .9; }
  .tile:hover { color: var(--text); border-color: var(--faint); }
  .tile.active {
    color: var(--accent); border-color: color-mix(in srgb, var(--accent) 55%, var(--border));
    background: color-mix(in srgb, var(--accent) 9%, var(--surface-2));
  }
  .addrow { position: relative; display: flex; gap: 6px; }
  .addbtn {
    flex: 1; min-width: 0; display: flex; align-items: center; justify-content: center; gap: 8px;
    padding: 10px 12px; border: 0; border-radius: 10px; background: var(--accent); color: #090b10;
    font-weight: 700; font-size: 13px; transition: filter .12s, transform .06s;
  }
  .addbtn:hover:not(:disabled) { filter: brightness(1.08); }
  .addbtn:active:not(:disabled) { transform: translateY(1px); }
  .addbtn:disabled { opacity: .7; }
  .spin { width: 13px; height: 13px; border-radius: 50%; border: 2px solid color-mix(in srgb, #090b10 30%, transparent); border-top-color: #090b10; animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .more {
    flex: none; width: 40px; display: grid; place-items: center; border-radius: 10px;
    background: var(--surface-2); border: 1px solid var(--border); color: var(--muted);
  }
  .more:hover:not(:disabled), .more[aria-expanded="true"] { color: var(--text); border-color: var(--faint); }
  .more:disabled { opacity: .55; }
  .menu {
    position: absolute; left: 0; right: 0; bottom: calc(100% + 8px); z-index: 20;
    background: var(--surface-2); border: 1px solid var(--border); border-radius: 12px; padding: 6px;
    box-shadow: 0 12px 32px rgba(0,0,0,.45); display: flex; flex-direction: column; gap: 2px;
  }
  .menu > button { display: flex; align-items: center; gap: 10px; text-align: left; background: none; border: 0; padding: 9px 10px; border-radius: 8px; color: var(--text); font-size: 13px; }
  .menu > button:hover { background: color-mix(in srgb, var(--accent) 12%, transparent); color: var(--accent); }
  .menu > button :global(svg) { flex: none; opacity: .85; }
  .sep { height: 1px; background: var(--border); margin: 4px 2px; }
  .upill { display: flex; align-items: center; gap: 8px; margin: 0 0 8px; padding: 7px 10px; border-radius: 9px; border: 1px solid color-mix(in srgb, var(--accent) 50%, var(--border)); background: color-mix(in srgb, var(--accent) 10%, transparent); color: var(--accent); font-size: 12px; text-align: left; }
  .upill:hover { background: color-mix(in srgb, var(--accent) 18%, transparent); }
  .upill .dot { width: 7px; height: 7px; border-radius: 50%; background: var(--accent); flex: none; }
  .hint { color: var(--faint); font-size: 11px; margin: 0 2px; line-height: 1.4; }
  .linked { padding: 6px 10px 6px; }
  .lhead { display: flex; align-items: center; gap: 6px; color: var(--muted); font-size: 11px; }
  .path { display: block; margin: 6px 0 4px; font-size: 11px; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .acts { display: flex; gap: 14px; }
  .acts button { background: none; border: 0; padding: 2px 0; color: var(--muted); font-size: 12px; }
  .acts button:hover { color: var(--accent); }
</style>
