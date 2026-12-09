<script>
  /**
   * The row of tiles (R9-R17). One track moves by the focus (the current tile stays at the left anchor, D2) and only the
   * tiles near it exist in the DOM (R14): the position of tile i is arithmetic (i x pitch), so nothing is measured.
   * Only transform changes while it moves (no layout), never width, left or margin.
   */
  import { shelfWindow, wheelSteps } from '../../lib/homeLayout.js';
  import { markerFor } from '../../lib/homeShelf.js';
  import Tile from './Tile.svelte';

  let { list = [], cur = 0, tab = 'games', covers = {}, onpick, onplay, oncontext, onstep } = $props();

  const win = $derived(shelfWindow(cur, list.length));
  const tiles = $derived(list.slice(win.start, win.end).map((game, k) => ({ game, index: win.start + k })));
  const now = Date.now() / 1000;
  let acc = 0;

  function wheel(e) {
    const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    const r = wheelSteps(acc, d);
    acc = r.acc;
    if (r.steps) onstep(r.steps);
  }
</script>

<div class="shelf" role="presentation" onwheel={wheel} data-shelf>
  <div class="track" style="transform: translateX(calc({20 - cur * 244} * var(--u)))">
    {#each tiles as t (t.game.path)}
      <Tile
        game={t.game} index={t.index} current={t.index === cur} cover={covers[t.game.path] ?? null}
        marker={markerFor(t.game, tab === 'games' && t.index === 0, now)}
        onclick={() => (t.index === cur ? onplay() : onpick(t.index))} oncontextmenu={(e) => oncontext(e, t.index)}
      />
    {/each}
  </div>
</div>

<style>
  .shelf {
    position: absolute; left: var(--sx); right: var(--sx); top: calc(var(--sy) + 80 * var(--u)); height: calc(256 * var(--u)); overflow: hidden; z-index: 2;
    -webkit-mask-image: linear-gradient(to right, #000 calc(100% - 48 * var(--u)), transparent); mask-image: linear-gradient(to right, #000 calc(100% - 48 * var(--u)), transparent);
  }
  .track { position: absolute; left: 0; top: 0; width: 0; height: 100%; will-change: transform; transition: transform .22s cubic-bezier(.2, .8, .2, 1); }
</style>
