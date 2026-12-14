<script>
  /**
   * Home's System menu (UI-40, screen-spec 4, 6): a drop-down under the System button with "All" and the systems that have games.
   * Radio rows (one choice), a check mark on the current one, the count of games of each. It stands outside Home's root, which is
   * inert while it is open (R51), and owns its keys: Up/Down/Home/End move one row without wrapping, Enter/Space (a real button) chooses,
   * Escape closes with no change, Tab closes and moves on. The pad's directions come in through `step` (Home's onCommand).
   */
  import { onMount } from 'svelte';
  import Icon from '../Icon.svelte';
  import { colorOf } from '../../lib/systems.js';
  import { menuMove } from '../../lib/homeSystem.js';

  // `anchor`: the button's right edge and the bar's bottom, in px of the window
  let { rows = [], value = null, anchor = { right: 0, barBottom: 0 }, onchoose, onclose } = $props();

  let list = $state();
  const rowEls = () => (list ? [...list.querySelectorAll('[role="menuitemradio"]')] : []);
  const at = () => rowEls().indexOf(document.activeElement);

  /** Move the focus by a key name ('up' | 'down' | 'home' | 'end'); the pad calls it too. */
  export function step(key) {
    const els = rowEls();
    const to = menuMove(Math.max(0, at()), els.length, key);
    els[to]?.focus({ preventScroll: false });
  }

  onMount(() => {
    const els = rowEls();
    (els.find((e) => e.getAttribute('aria-checked') === 'true') ?? els[0])?.focus({ preventScroll: true });
  });

  function onkeydown(e) {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      onclose('esc');
    } else if (e.key === 'Tab') {
      e.preventDefault();
      onclose(e.shiftKey ? 'tab-back' : 'tab');
    } else if (e.key === 'ArrowUp' || e.key === 'ArrowDown' || e.key === 'Home' || e.key === 'End') {
      e.preventDefault();
      step(e.key);
    } else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault(); // nothing sideways inside the menu
    }
  }
</script>

<svelte:window {onkeydown} onresize={() => onclose('resize')} onblur={() => onclose('blur')} />

<!-- one layer for the whole window: a click anywhere outside the menu closes it and is not passed on; the bar stays unveiled (the veil starts below it) -->
<div class="layer" role="presentation" onmousedown={(e) => e.preventDefault()} onclick={() => onclose('outside')} oncontextmenu={(e) => { e.preventDefault(); onclose('outside'); }}>
  <div class="veil" style="top: {anchor.barBottom}px"></div>
</div>
<div class="menu" role="menu" aria-label="System" bind:this={list} style="top: calc({anchor.barBottom}px + 8 * var(--u)); right: calc(100vw - {anchor.right}px); max-height: calc(100vh - 5vh - {anchor.barBottom}px - 8 * var(--u))">
  {#each rows as r, i (r.id ?? 'all')}
    <button class="row" class:on={(value ?? null) === r.id} role="menuitemradio" aria-checked={(value ?? null) === r.id} tabindex="-1" data-system-row={r.id ?? 'all'} onclick={() => onchoose(r.id)}>
      <span class="ico" style="color: {r.id ? colorOf(r.id) : 'var(--text-2)'}"><Icon name={r.id ?? 'all'} size={24} /></span>
      <span class="nm">{r.name}</span>
      <span class="cnt">{r.count}</span>
      <span class="tick" aria-hidden="true">{#if (value ?? null) === r.id}<svg viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>{/if}</span>
    </button>
    {#if i === 0 && rows.length > 1}<div class="sep" role="separator"></div>{/if}
  {/each}
</div>

<style>
  .layer { position: fixed; inset: 0; z-index: 90; }
  .veil { position: absolute; left: 0; right: 0; bottom: 0; background: rgba(9, 11, 16, .55); }
  .menu {
    --u: var(--home-u, 1px);
    position: fixed; z-index: 91; width: calc(400 * var(--u)); max-width: calc(100vw - 10vw); box-sizing: border-box;
    overflow-y: auto; overscroll-behavior: contain; scrollbar-width: thin;
    padding: calc(8 * var(--u)); border-radius: calc(20 * var(--u)); background: var(--surface-2); border: 1px solid var(--border);
    box-shadow: 0 calc(16 * var(--u)) calc(48 * var(--u)) rgba(0, 0, 0, .6); animation: sysmenu .16s ease-out; color: var(--text);
  }
  @keyframes sysmenu { from { opacity: 0; transform: translateY(calc(8 * var(--u))); } }
  @media (prefers-reduced-motion: reduce) { .menu { animation: none; } }
  .row {
    width: 100%; height: calc(56 * var(--u)); padding: 0 calc(16 * var(--u)); gap: calc(12 * var(--u)); border: 0; border-radius: calc(12 * var(--u)); background: none;
    display: flex; align-items: center; color: var(--text); font-size: calc(24 * var(--u)); font-weight: 500; text-align: left;
  }
  .row:hover { background: rgba(232, 234, 240, .14); }
  .row.on { background: rgba(232, 234, 240, .14); font-weight: 700; }
  .ico { flex: none; width: calc(24 * var(--u)); height: calc(24 * var(--u)); display: inline-flex; }
  .ico :global(svg) { width: 100%; height: 100%; }
  .nm { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .cnt { flex: none; font-size: calc(20 * var(--u)); font-weight: 500; color: var(--text-2); text-align: right; font-variant-numeric: tabular-nums; }
  .tick { flex: none; width: calc(24 * var(--u)); height: calc(24 * var(--u)); display: inline-flex; color: var(--text); }
  .tick :global(svg) { width: 100%; height: 100%; }
  .sep { height: 1px; margin: calc(6 * var(--u)) calc(12 * var(--u)); background: var(--border); }
  .row:focus-visible, :global(:root[data-input='pad']) .row:focus {
    outline: none; box-shadow: 0 0 0 max(2px, calc(3 * var(--u))) var(--surface-2), 0 0 0 max(5px, calc(7 * var(--u))) var(--accent);
  }
</style>
