<script>
  /** One tile of the shelf (R9, R11-R13, R70, R79): TILE x TILE design pixels (184, homeLayout.js), the picture contained over a backdrop made from it. */
  import Icon from '../Icon.svelte';
  import { colorOf } from '../../lib/systems.js';
  import { imageKind, isPixelated } from '../../lib/imageKind.js';
  import { tileBackdrop } from '../../lib/heroCanvas.js';
  import ArtPlate from '../ArtPlate.svelte';
  import { PITCH, TILE, ART_SLOT, ART_SLOT_TOP, ART_TITLE_TOP, ART_TITLE_H, ART_TITLE_SIDE } from '../../lib/homeLayout.js';

  // UI-PCART: `icon` is the game's exe icon (a data URL; null = none, undefined = not known yet), `u` the size of a design pixel in CSS px
  let { game, index, current = false, grow = false, lit = false, cover = null, icon = null, u = 1, marker = null, onclick, oncontextmenu } = $props();
  // a Windows game with no cover of its own gets the icon plate, or the generated one; every other tile is as it was
  const art = $derived(game.system === 'windows' && !cover);
  let natural = $state(null);
  const pix = $derived(natural ? isPixelated(imageKind(natural.w, natural.h)) : false);
  // the picture box is as big as the picture inside the tile (one side 100 %), so it is never cut or stretched (V22)
  const side = $derived(natural ? Math.min(1, natural.w / natural.h) : 1);
  const aspect = $derived(natural ? `${natural.w} / ${natural.h}` : '1');
  const name = $derived(game.blocked ? `${game.title}, unavailable: ${game.blocked}` : game.title);
</script>

<button
  class="tile" class:current class:grow class:lit data-zone="shelf" data-tile={index} data-current={current ? '' : undefined} aria-current={current ? 'true' : undefined} tabindex={current ? 0 : -1}
  aria-label={name} style="left: calc({index * PITCH} * var(--u)); --c: {colorOf(game.system)}" {onclick} {oncontextmenu}
>
  {#if cover}
    <canvas class="backdrop" use:tileBackdrop={cover} aria-hidden="true"></canvas>
    <img
      class="art" class:pix src={cover} alt="" aria-hidden="true" draggable="false"
      style="width: calc({TILE * side} * var(--u)); aspect-ratio: {aspect}" onload={(e) => (natural = { w: e.currentTarget.naturalWidth, h: e.currentTarget.naturalHeight })}
    />
  {:else if art}
    <span class="artbg">
      <span class="slot" style="left: calc({(TILE - ART_SLOT) / 2} * var(--u)); top: calc({ART_SLOT_TOP} * var(--u)); width: calc({ART_SLOT} * var(--u)); height: calc({ART_SLOT} * var(--u))">
        <ArtPlate title={game.title} {icon} side={ART_SLOT * u} />
      </span>
      <span class="title" style="left: calc({ART_TITLE_SIDE} * var(--u)); right: calc({ART_TITLE_SIDE} * var(--u)); top: calc({ART_TITLE_TOP} * var(--u)); height: calc({ART_TITLE_H} * var(--u))">{game.title}</span>
    </span>
  {:else}
    <span class="ph">
      <svg class="mark" viewBox="0 0 1024 1024" aria-hidden="true" focusable="false">
        <g transform="translate(60 0)" fill="none" stroke="currentColor" stroke-width="92" stroke-linecap="round" stroke-linejoin="round"><polyline points="292,252 602,512 292,772" /></g>
        <rect x="342" y="466" width="150" height="92" rx="20" fill="currentColor" />
      </svg>
      <span class="ico"><Icon name={game.system} size={60} /></span>
      <em>{game.title}</em>
    </span>
  {/if}
  {#if game.blocked}
    <span class="chip off" class:artchip={art}><Icon name="lock" size={20} />Unavailable</span>
  {:else if marker}
    <span class="chip {marker === 'New' ? 'new' : 'go'}">{marker}</span>
  {/if}
</button>

<style>
  .tile {
    --s: 1; position: absolute; top: calc(20 * var(--u)); width: calc(var(--tile) * var(--u)); height: calc(var(--tile) * var(--u)); padding: 0; border: 0;
    border-radius: calc(16 * var(--u)); overflow: hidden; background: #131724; color: var(--text); display: grid; place-items: center;
    transform: scale(var(--s)); transform-origin: center; transition: transform .2s cubic-bezier(.2, .8, .2, 1); contain: layout paint style;
  }
  /* UI-39: `current` is the tab stop (and sits above its neighbours); `grow` is the enlarged look (not while dragging); `lit` is the tile in the frame (full brightness) */
  .tile.current { z-index: 2; }
  .tile.grow { --s: var(--focus-scale, 1.12); }
  .tile:not(.current):hover { --s: 1.04; outline: 2px solid rgba(232, 234, 240, .72); }
  .tile:active { transform: scale(calc(var(--s) * .97)); filter: brightness(.85); }
  /* UI-32: while a drag is on the strip moves under a pointer that stays down: no hover, no pressed look, and no tile takes the pointer (VD12, VD13) */
  /* UI-39: dimming is a black overlay (22 % alpha = 0.78 of every colour), only its opacity changes: no filter pass per tile; the chip (z-index 1) stays above it */
  .tile::after { content: ''; position: absolute; inset: 0; z-index: 0; background: #000; opacity: .22; pointer-events: none; transition: opacity .2s; }
  .tile.lit::after, .tile:not(.lit):hover::after { opacity: 0; }
  :global(:root[data-dragging]) .tile:not(.lit):hover::after { opacity: .22; }
  :global(:root[data-dragging]) .tile { pointer-events: none; }
  :global(:root[data-dragging]) .tile:not(.current):hover { --s: 1; outline: none; }
  :global(:root[data-dragging]) .tile:active { transform: scale(var(--s)); filter: none; }
  /* UI-39: the ring is the one fixed frame of the Shelf, not a ring on each tile; the browser's own outline stays off */
  .tile:focus, .tile:focus-visible { outline: none; }
  .backdrop { position: absolute; inset: 0; width: 100%; height: 100%; opacity: .6; transform: scale(1.3); image-rendering: auto; }
  .art { position: relative; display: block; height: auto; image-rendering: auto; border-radius: calc(4 * var(--u)); }
  .art.pix { image-rendering: pixelated; }
  .ph {
    position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: calc(10 * var(--u)); padding: calc(16 * var(--u));
    background: linear-gradient(150deg, color-mix(in srgb, var(--c) 34%, #0f121a), color-mix(in srgb, var(--c) 8%, #090b10)); overflow: hidden;
  }
  /* UI-PCART: the same backdrop as .ph (the system colour), the plate and one title line over it */
  .artbg {
    position: absolute; inset: 0; overflow: hidden;
    background: linear-gradient(150deg, color-mix(in srgb, var(--c) 34%, #0f121a), color-mix(in srgb, var(--c) 8%, #090b10));
  }
  .slot { position: absolute; display: block; }
  .title {
    position: absolute; display: block; font-weight: 600; font-size: calc(22 * var(--u)); line-height: calc(28 * var(--u)); text-align: center; color: var(--text);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .mark { position: absolute; width: calc(170 * var(--u)); height: calc(170 * var(--u)); right: calc(-34 * var(--u)); bottom: calc(-40 * var(--u)); color: var(--c); opacity: .09; }
  .ico { position: relative; color: var(--c); display: grid; }
  .ico :global(svg) { width: calc(60 * var(--u)); height: calc(60 * var(--u)); stroke-width: 1.4; }
  em {
    position: relative; font-style: normal; font-weight: 600; font-size: calc(22 * var(--u)); line-height: 1.25; text-align: center; color: var(--text);
    display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; max-width: 100%; overflow-wrap: anywhere;
  }
  .chip {
    position: absolute; z-index: 1; height: calc(30 * var(--u)); padding: 0 calc(10 * var(--u)); border-radius: calc(15 * var(--u)); display: inline-flex; align-items: center; gap: calc(6 * var(--u));
    font-size: calc(20 * var(--u)); font-weight: 700; color: #090b10; line-height: 1;
  }
  .chip.go, .chip.new { left: calc(12 * var(--u)); top: calc(12 * var(--u)); }
  .chip.go { background: #ffb347; }
  .chip.new { background: #ff4f8b; }
  .chip.off { left: calc(12 * var(--u)); bottom: calc(12 * var(--u)); background: var(--bg); color: var(--text); outline: 1.5px solid var(--text-2); }
  /* on an art tile the bottom-left corner is the title line: the chip goes to the top-left, where Continue and New go (they never show together) */
  .chip.off.artchip { top: calc(12 * var(--u)); bottom: auto; max-width: calc(156 * var(--u)); white-space: nowrap; overflow: hidden; }
  .chip.off :global(svg) { width: calc(20 * var(--u)); height: calc(20 * var(--u)); }
</style>
