<script>
  /**
   * The row of tiles (R9-R17). One track moves by the focus (the current tile stays at the left anchor, D2) and only the
   * tiles near it exist in the DOM (R14): the position of tile i is arithmetic (i x pitch), so nothing is measured.
   * Only transform changes while it moves (no layout), never width, left or margin.
   * UI-32: the mouse (or a finger or pen) can grab the row and pull it sideways. The pure rules are in homeDrag.js; this file reads
   * the pointer events, writes one transform per frame and ends the drag in every way it can end (Esc, blur, a menu, leaving Home...).
   */
  import { untrack } from 'svelte';
  import { shelfWindow, wheelSteps, PITCH, SHELF_BUFFER } from '../../lib/homeLayout.js';
  import { canDrag, trackOffset, IDLE, dragPress, dragMove, dragRelease, dragCancel, isDragging, viewIndex } from '../../lib/homeDrag.js';
  import { markerFor } from '../../lib/homeShelf.js';
  import Tile from './Tile.svelte';

  let {
    list = [], cur = 0, tab = 'games', covers = {}, icons = {}, u = 1, locked = false, still = false, dragging = $bindable(false), view = $bindable(null),
    onpick, onplay, oncontext, onstep, onrefocus,
  } = $props();

  // SHELF_BUFFER (20) tiles on each side (not the default 15): while dragging the strip is up to half a pitch off a tile, the same window at rest means nothing mounts at the first drag frame (TA ruling), and 20 fills 32:9 up to the right fade (UI-39 VF19)
  const win = $derived(shelfWindow(view ?? cur, list.length, { buffer: SHELF_BUFFER }));
  const tiles = $derived(list.slice(win.start, win.end).map((game, k) => ({ game, index: win.start + k })));
  const now = Date.now() / 1000;
  const grab = $derived(canDrag(list.length));
  let acc = 0;

  let shelfEl;
  let st = IDLE; // the drag state: plain, not reactive (only `off` and `drag` are drawn)
  let press = null; // what the shelf was at the press, to see what changed under the drag
  let off = $state(0); // px added to the resting transform (rubber-banded)
  let drag = $state(false); // the threshold is crossed and the pointer is down
  let pid = null;
  let lastX = 0;
  let raf = 0;
  let captured = false;
  let swallowUntil = 0;

  function wheel(e) {
    if (drag) return; // two inputs must not move one track (DRG17); the half step of before is dropped at the end of the drag
    const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    const r = wheelSteps(acc, d);
    acc = r.acc;
    if (r.steps) onstep(r.steps);
  }

  // ---- the drag -------------------------------------------------------------------------------------------------
  function onpointerdown(e) {
    if (e.button !== 0 || !e.isPrimary || locked || typeof window === 'undefined' || !window.PointerEvent) return;
    if (st.phase !== 'idle') finish(); // a release that never came: start over
    swallowUntil = 0;
    const s = dragPress(e.clientX, { start: cur, count: list.length, pitch: PITCH * u });
    if (s.phase === 'idle') return;
    // nothing is taken over yet (no capture, the default is left alone): a plain click must reach its tile unchanged (DRG12)
    st = s;
    press = { n: list.length, path: list[cur]?.path ?? null, u, tab };
    pid = e.pointerId;
    lastX = e.clientX;
    acc = 0;
    arm();
  }

  function arm() {
    window.addEventListener('pointermove', onmove, { passive: true });
    window.addEventListener('pointerup', onup);
    window.addEventListener('pointercancel', onlost);
    window.addEventListener('blur', cancel);
    window.addEventListener('keydown', onkey, true);
    document.addEventListener('visibilitychange', onhidden);
  }
  function disarm() {
    window.removeEventListener('pointermove', onmove);
    window.removeEventListener('pointerup', onup);
    window.removeEventListener('pointercancel', onlost);
    window.removeEventListener('blur', cancel);
    window.removeEventListener('keydown', onkey, true);
    document.removeEventListener('visibilitychange', onhidden);
  }

  function onmove(e) {
    if (e.pointerId !== pid) return;
    if (e.buttons === 0) return cancel(); // the release was lost (outside the window, an app switch)
    lastX = e.clientX;
    if (!raf) raf = requestAnimationFrame(frame);
  }

  function frame() {
    raf = 0;
    if (st.phase === 'idle') return;
    const was = isDragging(st);
    st = dragMove(st, lastX);
    if (!isDragging(st)) return;
    if (!was) begin();
    off = trackOffset(st);
    const v = viewIndex(st);
    if (v !== view) view = v;
  }

  /** The frame where the threshold is crossed: only now the pointer is captured (an earlier capture would take the click from its tile). */
  function begin() {
    try {
      shelfEl.setPointerCapture(pid);
      captured = true;
    } catch {
      /* the window listeners keep the drag going without it */
    }
    drag = true;
    dragging = true;
    document.documentElement.dataset.dragging = '';
  }

  /** Back to rest: nothing of the drag is left, in the component, in Home, or on the root element. */
  function finish() {
    st = IDLE;
    press = null;
    disarm();
    if (raf) cancelAnimationFrame(raf);
    raf = 0;
    if (captured) {
      try {
        shelfEl?.releasePointerCapture(pid);
      } catch {
        /* not held any more */
      }
    }
    captured = false;
    pid = null;
    acc = 0;
    drag = false;
    off = 0;
    view = null;
    dragging = false;
    delete document.documentElement.dataset.dragging;
  }

  function onup(e) {
    if (e.pointerId !== pid) return;
    const { result } = dragRelease(st, e.clientX); // the x of the event, not the last frame's: the last pixels count
    finish();
    if (result.kind !== 'drag') return; // a click goes on to its tile as it always did
    swallowUntil = performance.now() + 250;
    if (result.changed) onpick(result.index); // one pick per drag (DRG14)
    else onrefocus?.(); // the press moved the focus to a tile: put it back on the current one
  }

  /** The drag is lost: back to the start tile, no pick, no refocus. */
  function cancel() {
    if (st.phase === 'idle') return;
    if (dragCancel(st).result.crossed) swallowUntil = performance.now() + 250;
    finish();
  }
  function onlost(e) {
    if (e.pointerId === pid) cancel();
  }
  const onhidden = () => {
    if (document.visibilityState === 'hidden') cancel();
  };

  const STOLEN = ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End', '/'];
  /** Capture keydown, only while a drag runs: Esc is used up by the cancel (it does not also leave Home); the keys that move the shelf are dropped (DRG17, DRG23). */
  function onkey(e) {
    if (!isDragging(st)) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      cancel();
    } else if (!e.metaKey && !e.ctrlKey && !e.altKey && STOLEN.includes(e.key)) {
      e.preventDefault();
      e.stopPropagation();
    }
  }

  /** The click that follows the release of a drag never reaches a tile; a keyboard click (detail 0) and a click 250 ms later do (DRG13). */
  function swallow(e) {
    if (e.detail > 0 && performance.now() < swallowUntil) {
      e.stopPropagation();
      e.preventDefault();
    }
  }

  // What changed under the drag ends it (R15, DRG24, DRG27): the list, the tab, the scale, a menu, the focus moved by something else.
  $effect(() => {
    const n = list.length, path = list[cur]?.path ?? null, scale = u, t = tab, l = locked, c = cur;
    untrack(() => {
      if (st.phase === 'idle') return;
      if (l || n !== press.n || path !== press.path || scale !== press.u || t !== press.tab || c !== st.start) cancel();
    });
  });
  // The shelf goes away (the user leaves Home, the list empties): no stuck dragging state, cursor or listener (DRG24).
  $effect(() => () => {
    if (st.phase !== 'idle' || document.documentElement.dataset.dragging !== undefined) finish();
  });
</script>

<div
  bind:this={shelfEl} class="shelf" class:grab role="presentation" onwheel={wheel} {onpointerdown} onclickcapture={swallow}
  onlostpointercapture={() => captured && cancel()} ondragstart={(e) => e.preventDefault()} data-shelf
>
  <div class="track" class:dragging={drag} class:still style="transform: translateX(calc({20 - cur * PITCH} * var(--u) + {off}px))">
    {#each tiles as t (t.game.path)}
      <Tile
        game={t.game} index={t.index} current={t.index === cur} grow={t.index === cur && !drag} lit={t.index === (view ?? cur)} cover={covers[t.game.path] ?? null} icon={icons[t.game.path]} {u}
        marker={markerFor(t.game, tab === 'games' && t.index === 0, now)}
        onclick={() => (t.index === cur ? onplay() : onpick(t.index))} oncontextmenu={(e) => oncontext(e, t.index)}
      />
    {/each}
  </div>
  <div class="frame" data-frame aria-hidden="true"></div>
</div>

<style>
  .shelf {
    position: absolute; left: var(--sx); right: var(--sx); top: calc(var(--sy) + 80 * var(--u)); height: calc(var(--band) * var(--u)); overflow: hidden; z-index: 2;
    -webkit-mask-image: linear-gradient(to right, #000 calc(100% - 48 * var(--u)), transparent); mask-image: linear-gradient(to right, #000 calc(100% - 48 * var(--u)), transparent);
  }
  /* UI-32: the grab hand over the whole row (tiles too: the global button cursor is a pointer); the pointer never scrolls or selects here */
  .shelf { touch-action: none; -webkit-user-select: none; user-select: none; }
  .shelf.grab, .shelf.grab :global(.tile) { cursor: grab; }
  /* the whole page shows the closed hand while the button is down and the threshold is crossed, also outside the shelf (it does not depend on capture) */
  :global(:root[data-dragging]), :global(:root[data-dragging] *) { cursor: grabbing !important; }
  /* UI-39: the one selection frame, fixed at the left slot and outside the moving track: the tile inside it is the selected one, at rest and while dragging.
     Same box and ring as the enlarged tile (TILE x 1.12); no state, no transition, not tied to the input mode or the window focus. */
  .frame {
    position: absolute; left: calc(20 * var(--u)); top: calc(20 * var(--u)); width: calc(var(--tile) * var(--u)); height: calc(var(--tile) * var(--u));
    border-radius: calc(16 * var(--u)); transform: scale(var(--focus-scale)); pointer-events: none; z-index: 3;
    box-shadow: 0 0 0 calc(var(--gap) / var(--focus-scale)) var(--bg), 0 0 0 calc((var(--gap) + var(--ring)) / var(--focus-scale)) var(--accent);
  }
  @media (forced-colors: active) { .frame { box-shadow: none; outline: 3px solid Highlight; outline-offset: 3px; } }
  .track.dragging, .track.still { transition: none; } /* UI-40: a new list after a system change replaces the strip at once, no slide */
  .track { position: absolute; left: 0; top: 0; width: 0; height: 100%; will-change: transform; transition: transform .22s cubic-bezier(.2, .8, .2, 1); }
</style>
