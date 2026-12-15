<script>
  /**
   * UI-PCART: the picture of a Windows game that has no cover of its own, one component for every place (screen-spec 6). It fills its
   * parent, which is a square: the Home tile gives it 96u, the Library gives it 52 % of the card. An icon (PNG data URL) is drawn in a faint
   * plate, pixelated at a whole factor when small, smooth when big; without one the generated monogram plate is drawn. When the icon
   * arrives later the two cross-fade for 150 ms (opacity only; none under reduced motion).
   */
  import { fade } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import Icon from './Icon.svelte';
  import { plateGradient, initials, pngSize, iconRender } from '../lib/tileArt.js';
  import { ART_FADE_MS } from '../lib/homeLayout.js';

  /** `icon`: a data URL, `null` (none) or `undefined` (not known yet); `side`: the plate in CSS px when the parent knows it, else it is measured. */
  let { title, icon = null, side = null, dpr = null } = $props();
  let measured = $state(0);
  const px = $derived(side ?? measured);
  const ratio = $derived(dpr ?? (typeof devicePixelRatio === 'number' ? devicePixelRatio : 1));
  const size = $derived(icon ? pngSize(icon) : null);
  // a PNG whose header cannot be read is drawn smooth and contained rather than dropped
  const r = $derived(icon ? (size ? iconRender(size.w, size.h, { side: px, dpr: ratio }) : { mode: 'smooth', k: null, width: null, height: null }) : { mode: 'none' });
  const mono = $derived(initials(title));
  const ms = () => (typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : ART_FADE_MS);
</script>

<span class="plate" aria-hidden="true" data-art={r.mode === 'none' ? 'generated' : 'icon'} data-render={r.mode === 'none' ? undefined : r.mode} data-k={r.k ?? undefined} bind:clientWidth={measured}>
  {#if r.mode !== 'none'}
    <span class="layer ico" in:fade={{ duration: ms(), easing: cubicOut }}>
      <img
        class:pixel={r.mode === 'pixel'} src={icon} alt="" aria-hidden="true" draggable="false"
        style={r.mode === 'pixel' ? `width: ${r.width}px; height: ${r.height}px` : undefined}
      />
    </span>
  {:else}
    <span class="layer mono" data-initials={mono.kind} style="background: {plateGradient(title)}" out:fade={{ duration: ms(), easing: cubicOut }}>
      {#if mono.kind === 'windows'}<Icon name="windows" size={48} />{:else}<b class:emoji={mono.kind === 'emoji'}>{mono.text}</b>{/if}
    </span>
  {/if}
</span>

<style>
  /* radius 22 of 96 = 22.9167 %; the container makes the text size a share of the plate, so one rule fits the tile and the Library */
  .plate { position: relative; display: block; width: 100%; height: 100%; border-radius: 22.9167%; overflow: hidden; container-type: inline-size; }
  .layer { position: absolute; inset: 0; display: grid; place-items: center; }
  .ico { background: rgba(255, 255, 255, 0.08); }
  .ico img { display: block; max-width: 100%; max-height: 100%; width: 100%; height: 100%; object-fit: contain; image-rendering: auto; }
  .ico img.pixel { width: auto; height: auto; image-rendering: pixelated; }
  .mono { box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.14); color: #ffffff; }
  .mono b {
    font: 700 41.6667cqw / 1 var(--font-ui, system-ui), system-ui, sans-serif; letter-spacing: 0; max-width: 91.6667cqw; overflow: hidden; white-space: nowrap; text-align: center;
  }
  .mono b.emoji { font-weight: 400; }
  .mono :global(svg) { width: 50cqw; height: 50cqw; color: var(--c, #ffffff); }
  @media (forced-colors: active) { .mono { background: Canvas !important; color: CanvasText; } }
</style>
