<script>
  import { ctx, closeMenu } from '../lib/ui.svelte.js';
  import { placeMenu } from '../lib/menuAnchor.js';

  let el = $state();
  let subEl = $state();
  let pos = $state({ x: 0, y: 0 });
  /** The open flyout: which item it belongs to, and where it goes. */
  let sub = $state(null);
  let subPos = $state({ x: 0, y: 0 });
  /** Set when the menu opened from a button had to be shortened to fit (it then scrolls). */
  let maxHeight = $state(null);
  let above = $state(false);
  /** The side of the last placement, so a menu that grows later does not jump while it still fits. */
  let lastAbove;

  $effect(() => {
    if (!ctx.open) sub = null;
  });

  // Place the flyout beside the menu (or on its left when there is no room), inside the window.
  $effect(() => {
    if (!sub || !subEl || !el) return;
    sub.index; ctx.items[sub.index]?.children?.length;
    const { width, height } = subEl.getBoundingClientRect();
    const m = el.getBoundingClientRect();
    const pad = 20;
    const right = m.right - 4;
    const x = right + width > window.innerWidth - pad ? Math.max(pad, m.left - width + 4) : right;
    subPos = { x, y: Math.max(pad, Math.min(sub.top, window.innerHeight - height - pad)) };
  });

  function openSub(i, btn, focusFirst = false) {
    sub = { index: i, top: btn.getBoundingClientRect().top - 7 };
    if (focusFirst) queueMicrotask(() => requestAnimationFrame(() => subEl?.querySelector('button:not(:disabled)')?.focus()));
  }

  // Keep the menu inside the window: measure it, then place it (menuAnchor.js: a menu opened from a
  // button goes below it or above it and never over it; a right-click menu is only clamped).
  $effect(() => {
    if (!ctx.open || !el) {
      lastAbove = undefined;
      maxHeight = null;
      above = false;
      return;
    }
    ctx.items.length; // items can be added after it opened (the drives): measure again
    const rect = el.getBoundingClientRect();
    // a capped menu reports its capped height: the natural one is its scroll height plus the border
    const height = ctx.anchor ? el.scrollHeight + (el.offsetHeight - el.clientHeight) : rect.height;
    const r = placeMenu(ctx, { width: rect.width, height }, { width: window.innerWidth, height: window.innerHeight }, 20, lastAbove);
    pos = { x: r.x, y: r.y };
    maxHeight = r.maxHeight;
    above = r.above;
    lastAbove = ctx.anchor ? r.above : undefined;
    el.querySelector('button:not(:disabled)')?.focus({ preventScroll: true });
  });

  function run(item) {
    if (item.disabled || item.children) return;
    closeMenu();
    item.action?.();
  }

  function onkeydown(e) {
    if (!ctx.open) return;
    const inSub = !!subEl?.contains(document.activeElement);
    if (e.key === 'Escape' || (e.key === 'ArrowLeft' && inSub)) {
      e.preventDefault();
      if (inSub) {
        const i = sub.index;
        sub = null;
        el.querySelectorAll('button')[ctx.items.slice(0, i).filter((x) => !x.separator).length]?.focus();
        return;
      }
      return closeMenu();
    }
    if (e.key === 'ArrowRight' && !inSub && document.activeElement?.dataset.sub != null) {
      e.preventDefault();
      return openSub(+document.activeElement.dataset.sub, document.activeElement, true);
    }
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
    e.preventDefault();
    const items = [...(inSub ? subEl : el).querySelectorAll('button:not(:disabled)')];
    const i = items.indexOf(document.activeElement);
    const next = e.key === 'ArrowDown' ? (i + 1) % items.length : (i - 1 + items.length) % items.length;
    items[next]?.focus();
  }
</script>

<svelte:window {onkeydown} onresize={closeMenu} onblur={closeMenu} />

{#if ctx.open}
  <!-- a transparent layer catches the click that dismisses the menu -->
  <div class="scrim" role="presentation" onmousedown={closeMenu} oncontextmenu={(e) => { e.preventDefault(); closeMenu(); }}></div>
  <div class="menu" class:above role="menu" bind:this={el} style="left:{pos.x}px; top:{pos.y}px{maxHeight ? `; max-height:${maxHeight}px` : ''}" oncontextmenu={(e) => e.preventDefault()}>
    {#if ctx.title}<div class="mtitle">{ctx.title}</div>{/if}
    {#each ctx.items as it, i (i)}
      {#if it.separator}
        <div class="sep" role="separator"></div>
      {:else}
        <button
          role="menuitem" class:danger={it.danger} class:open={sub?.index === i} disabled={it.disabled}
          data-sub={it.children ? i : undefined} aria-haspopup={it.children ? 'menu' : undefined}
          onmouseenter={(e) => (it.children ? openSub(i, e.currentTarget) : (sub = null))}
          onclick={(e) => (it.children ? openSub(i, e.currentTarget, true) : run(it))}
        >
          <span class="l">{it.label}</span>
          {#if it.children}<span class="chev" aria-hidden="true">›</span>{:else if it.hint}<kbd>{it.hint}</kbd>{/if}
        </button>
      {/if}
    {/each}
  </div>
  {#if sub && ctx.items[sub.index]?.children}
    <div class="menu flyout" role="menu" bind:this={subEl} style="left:{subPos.x}px; top:{subPos.y}px" oncontextmenu={(e) => e.preventDefault()}>
      {#each ctx.items[sub.index].children as it, i (i)}
        {#if it.separator}
          <div class="sep" role="separator"></div>
        {:else}
          <button role="menuitem" disabled={it.disabled} onclick={() => run(it)}>
            <span class="l">{it.label}</span>
            {#if it.hint}<kbd>{it.hint}</kbd>{/if}
          </button>
        {/if}
      {/each}
    </div>
  {/if}
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 90; }
  .menu {
    position: fixed; z-index: 91; min-width: 220px; max-width: 320px; padding: 6px;
    max-height: calc(100vh - 40px); overflow-y: auto; overscroll-behavior: contain;
    background: color-mix(in srgb, var(--surface-2) 92%, transparent); backdrop-filter: blur(14px);
    border: 1px solid var(--border); border-radius: 12px;
    box-shadow: 0 18px 50px rgba(0, 0, 0, .6), 0 2px 0 rgba(255, 255, 255, .03) inset;
    animation: pop .12s cubic-bezier(.3, .8, .2, 1); transform-origin: top left;
  }
  .menu.above { transform-origin: bottom left; }
  @keyframes pop { from { opacity: 0; transform: scale(.97); } }
  .mtitle { padding: 6px 10px 8px; color: var(--faint); font-size: 11px; text-transform: uppercase; letter-spacing: .07em; max-width: 280px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  button { width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 18px; background: none; border: 0; border-radius: 8px; padding: 7px 10px; color: var(--text); font-size: 13px; text-align: left; }
  button:hover:not(:disabled), button:focus-visible { background: color-mix(in srgb, var(--accent) 16%, transparent); outline: none; }
  button.danger { color: var(--bad); }
  button.danger:hover:not(:disabled), button.danger:focus-visible { background: color-mix(in srgb, var(--bad) 16%, transparent); }
  button:disabled { color: var(--faint); }
  kbd { font: 600 11px var(--font-mono); color: var(--faint); background: none; border: 0; padding: 0; }
  .flyout { z-index: 92; }
  button.open:not(:disabled) { background: color-mix(in srgb, var(--accent) 16%, transparent); }
  .chev { color: var(--faint); font-size: 16px; line-height: 1; }
  .sep { height: 1px; background: var(--border); margin: 5px 4px; }
</style>
