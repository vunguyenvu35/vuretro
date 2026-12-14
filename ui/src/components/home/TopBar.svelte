<script>
  /**
   * Home's top bar (R41-R45, screen-spec 3.2): the way out, the tabs (or the filter field), search, settings and the clock.
   * Everything is a real button so the pad finds it; the clock is plain text and never a tab stop.
   */
  import { onMount } from 'svelte';
  import Icon from '../Icon.svelte';
  import { clockText, msToNextMinute } from '../../lib/homeInfo.js';

  let {
    tabs = [], tab = 'games', empty = false, searchOpen = false, query = $bindable(''),
    system = { shown: false }, systemOpen = false,
    onback, onsettings, onsearch, ontab, oninput, onsystem,
  } = $props();

  let field = $state();
  export function focusField() { field?.focus(); field?.select?.(); }

  // the clock: one timer, set to the next whole minute (R44, R45); nothing else on Home keeps a timer at idle
  let now = $state(new Date());
  onMount(() => {
    let t;
    const arm = () => {
      t = setTimeout(() => { now = new Date(); arm(); }, msToNextMinute(Date.now()));
    };
    arm();
    return () => clearTimeout(t);
  });
  const time = $derived(clockText(now));

  // UI-40: the System button is the one flexible item of the bar. Its value is cut with an ellipsis when it does not fit, and the full name
  // is a `title` only while it is cut (screen-spec 11.2).
  let valEl = $state();
  let cut = $state(false);
  $effect(() => {
    system.text;
    if (!valEl) return;
    const check = () => (cut = valEl.scrollWidth > valEl.clientWidth + 1);
    check();
    const ro = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(check);
    ro?.observe(valEl);
    return () => ro?.disconnect();
  });
  const showSystem = $derived(!empty && !!system.shown);

  // Last resort (screen-spec 15.1): when a future label or font still does not fit, the strip scrolls sideways and keeps the selected tab in view.
  // Never needed with four tabs at the minimum window; it moves only the strip, never the page.
  let strip = $state();
  $effect(() => {
    tab; tabs.length;
    const el = strip?.querySelector('[aria-selected="true"]');
    if (!strip || !el || strip.scrollWidth <= strip.clientWidth) return;
    const left = el.offsetLeft - strip.offsetLeft;
    if (left < strip.scrollLeft) strip.scrollLeft = left;
    else if (left + el.offsetWidth > strip.scrollLeft + strip.clientWidth) strip.scrollLeft = left + el.offsetWidth - strip.clientWidth;
  });
</script>

<header class="bar" data-bar>
  <button class="pill back" data-zone="topbar" aria-label="Back to the Library" onclick={onback}>
    <svg viewBox="0 0 28 28" aria-hidden="true" focusable="false"><path d="M17 6l-8 8 8 8" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" /></svg>
    <span>Library</span>
  </button>

  {#if !empty}
    <i class="sep" aria-hidden="true"></i>
    {#if searchOpen}
      <label class="field" class:before-sys={showSystem}>
        <Icon name="search" size={28} />
        <input bind:this={field} bind:value={query} data-zone="topbar" placeholder="Search games" aria-label="Search games" autocomplete="off" spellcheck="false" {oninput} />
        <kbd>Esc</kbd>
      </label>
    {:else}
      <div class="tabs" class:before-sys={showSystem} role="tablist" aria-label="Shelf" bind:this={strip}>
        {#each tabs as t (t.id)}
          <button class="pill tab" role="tab" data-zone="topbar" data-tab={t.id} aria-selected={tab === t.id} tabindex={tab === t.id ? 0 : -1} onclick={() => ontab(t.id)}>{t.label}</button>
        {/each}
      </div>
    {/if}
  {/if}

  {#if showSystem}
    <button
      class="pill sys" class:chosen={system.chosen} class:open={systemOpen} data-zone="topbar" data-system aria-haspopup="menu" aria-expanded={systemOpen}
      aria-label={system.label} title={cut && !system.prefix ? (system.value ?? system.text) : undefined} onclick={onsystem}
    >
      <span class="val" bind:this={valEl}>{#if system.prefix}<span class="pre">System:</span> <b>All</b>{:else}{system.text}{/if}</span>
      <svg class="chev" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M6 9l6 6 6-6" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" /></svg>
    </button>
  {/if}

  <div class="right" class:after-sys={showSystem}>
    {#if !empty}
      <button class="pill icon" data-zone="topbar" data-search aria-label="Search" onclick={onsearch}><Icon name="search" size={28} /></button>
    {/if}
    <button class="pill icon" data-zone="topbar" data-settings aria-label="Settings" onclick={onsettings}><Icon name="settings" size={28} /></button>
    <time class="clock" datetime={now.toISOString()}>{time}</time>
  </div>
</header>

<style>
  .bar { position: absolute; left: var(--sx); right: var(--sx); top: var(--sy); height: calc(56 * var(--u)); display: flex; align-items: center; z-index: 5; color: var(--text); }
  .pill { flex: none; white-space: nowrap; height: calc(56 * var(--u)); border: 0; border-radius: calc(28 * var(--u)); background: transparent; color: var(--text-2); font-size: calc(24 * var(--u)); font-weight: 500; display: inline-flex; align-items: center; justify-content: center; position: relative; padding: 0; transition: transform .15s; }
  .pill:hover { background: rgba(232, 234, 240, .14); color: var(--text); }
  .pill:active { transform: scale(.96); }
  .back { padding: 0 calc(20 * var(--u)) 0 calc(12 * var(--u)); gap: calc(4 * var(--u)); color: var(--text-2); }
  .back svg { width: calc(28 * var(--u)); height: calc(28 * var(--u)); }
  .sep { flex: none; width: 1px; height: calc(28 * var(--u)); margin: 0 calc(16 * var(--u)); background: rgba(232, 234, 240, .28); }
  /* the only flexible item of the bar (15.1): it can shrink and scroll sideways without a scrollbar, never wrap */
  .tabs { display: flex; gap: calc(8 * var(--u)); min-width: 0; overflow-x: auto; scrollbar-width: none; }
  .tabs::-webkit-scrollbar { display: none; }
  .before-sys { margin-right: calc(8 * var(--u)); } /* UI-40: never closer than 8u to the System button, even when the button is at its minimum width */
  .tab { --tab-pad: calc(28 * var(--u)); padding: 0 var(--tab-pad); }
  .tab[aria-selected='true'] { font-weight: 700; color: var(--text); background: rgba(232, 234, 240, .14); }
  /* the underline is as wide as the label: its inset is the tab's own padding (V10) */
  .tab[aria-selected='true']::after { content: ''; position: absolute; left: var(--tab-pad); right: var(--tab-pad); bottom: calc(6 * var(--u)); height: calc(3 * var(--u)); border-radius: 2px; background: var(--accent); }
  .right { flex: none; margin-left: auto; display: flex; align-items: center; gap: calc(8 * var(--u)); }
  .right.after-sys { margin-left: 0; }
  .icon { width: calc(56 * var(--u)); color: var(--text); }
  /* UI-40 (screen-spec 3): a pill with a 2 px outline so it reads as a button and not as a tab; chosen adds a fill; only this item shrinks (weight 100000 against the tab strip's 1: the strip is the last resort), never below 96u */
  .sys { flex: 0 100000 auto; min-width: calc(96 * var(--u)); max-width: calc(340 * var(--u)); margin-left: auto; margin-right: calc(8 * var(--u)); padding: 0 calc(12 * var(--u)) 0 calc(20 * var(--u)); gap: calc(8 * var(--u)); justify-content: flex-start; font-size: calc(24 * var(--u)); }
  .sys::before { content: ''; position: absolute; inset: 0; border-radius: inherit; pointer-events: none; box-shadow: inset 0 0 0 max(2px, calc(2 * var(--u))) rgba(232, 234, 240, .46); }
  .sys .val { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text); font-weight: 700; }
  .sys .pre { font-weight: 500; color: var(--text-2); }
  .sys:hover .pre { color: var(--text); }
  .sys.chosen, .sys.open { background: rgba(232, 234, 240, .14); }
  .sys.open { background: rgba(232, 234, 240, .24); }
  .sys:active { background: rgba(232, 234, 240, .24); }
  .sys .chev { flex: none; width: calc(24 * var(--u)); height: calc(24 * var(--u)); transition: transform .15s; }
  .sys.open .chev { transform: rotate(180deg); }
  .sys.open { color: var(--text); }
  .clock { flex: none; white-space: nowrap; line-height: calc(32 * var(--u)); margin-left: calc(16 * var(--u)); text-align: right; font-size: calc(24 * var(--u)); font-weight: 500; color: var(--text); font-variant-numeric: tabular-nums; }
  /* a narrow bar (window under 1280 css px wide, 15.1, V9-V11): tighter tabs and separator, and no minimum width for the clock */
  @media (max-width: 1279.98px) {
    .tab { --tab-pad: calc(16 * var(--u)); }
    .sep { margin: 0 calc(8 * var(--u)); }
  }
  @media (min-width: 1280px) { .clock { min-width: calc(72 * var(--u)); } }
  .field { height: calc(56 * var(--u)); width: calc(640 * var(--u)); max-width: 100%; display: flex; align-items: center; gap: calc(12 * var(--u)); padding: 0 calc(20 * var(--u)); border-radius: calc(28 * var(--u)); background: rgba(232, 234, 240, .14); color: var(--text); }
  .field input { flex: 1; min-width: 0; height: 100%; background: none; border: 0; outline: none; color: var(--text); font-size: calc(24 * var(--u)); user-select: text; }
  .field input::placeholder { color: var(--text-2); }
  .field kbd { font: 700 calc(20 * var(--u)) var(--font-mono); color: var(--text-2); }
  /* the ring (screen-spec 5.1): a dark gap, then the accent line; it appears at once */
  .pill:focus-visible, :global(:root[data-input='pad']) .pill:focus { outline: none; box-shadow: 0 0 0 var(--gap) var(--bg), 0 0 0 calc(var(--gap) + var(--ring)) var(--accent); }
  .field:focus-within { box-shadow: 0 0 0 var(--gap) var(--bg), 0 0 0 calc(var(--gap) + var(--ring)) var(--accent); }
</style>
