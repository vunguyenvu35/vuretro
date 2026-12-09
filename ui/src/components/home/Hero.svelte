<script>
  /**
   * The full-bleed picture behind Home (R22-R30, R73). Two stacked layers cross-fade by opacity only. A layer is either
   * the generated scene (the logo, tinted by the system colour) or a picture: the 160x90 blurred pixels of homeHero.js
   * drawn into a canvas that the browser stretches (the second half of the blur), or, with the blur off, the picture
   * contained, dimmed and pixelated when it is a screenshot. Text never sits on it unprotected: the dim and the two
   * scrims are the ones of HERO_OVERLAY (contrast tested in homeHero.test.js).
   */
  import { tick, untrack } from 'svelte';
  import { heroSource, HERO_OVERLAY } from '../../lib/homeHero.js';
  import { imageKind, isPixelated } from '../../lib/imageKind.js';
  import { analyze, paint, verdictOf, slotPicture } from '../../lib/heroCanvas.js';
  import HomeScene from './HomeScene.svelte';

  /** `game` is the game the focus rests on (null: none); `slots` is `{ list, loaded }` for that game or null. */
  let { game = null, cover = null, slots = null, blur = true, fade = true } = $props();

  let layers = $state([{ kind: 'logo', color: null }, { kind: 'logo', color: null }]);
  let front = $state(0);
  let under = $state(-1);
  let canvases = $state([null, null]);
  let sig = '';
  let seq = 0;
  let timer;

  $effect(() => {
    const g = game, c = cover, s = slots, b = blur;
    const mine = ++seq;
    untrack(() => resolve(g, c, s, b, mine));
  });

  async function resolve(g, c, s, b, mine) {
    const pics = {};
    const dead = new Set();
    let item = { kind: 'logo', color: null };
    for (let step = 0; step < 5 && g; step++) {
      const src = heroSource(g, {
        cover: c,
        slots: s?.loaded ? s.list : [],
        thumb: (n) => pics[n],
        plausible: (cand) => (dead.has(cand.key) ? false : verdictOf(cand.key)),
      });
      if (src.kind === 'logo') { item = { kind: 'logo', color: src.color }; break; }
      if (!src.loaded) {
        // the newest slot's picture is read once (the panel shares the read)
        const pic = await slotPicture(g.path, src.slot, src.saved_at);
        if (mine !== seq) return;
        if (pic) pics[src.slot] = pic;
        else dead.add(src.key);
        continue;
      }
      const r = await analyze(src.key, src.src);
      if (mine !== seq) return;
      if (r.ok) { item = { kind: 'picture', key: r.key, pixels: r.pixels, gradient: r.gradient, natural: r.natural, src: src.src }; break; }
      dead.add(src.key);
    }
    if (mine !== seq) return;
    if (item.kind === 'logo' && g && !item.color) item = { kind: 'logo', color: heroSource(g, {}).color };
    await show(item, b);
  }

  async function show(item, b) {
    const next = `${item.kind}|${item.key ?? item.color}|${b}`;
    if (next === sig) return;
    sig = next;
    const back = 1 - front;
    layers[back] = { ...item, blur: b };
    await tick();
    if (item.kind === 'picture' && b) paint(canvases[back], item.pixels);
    clearTimeout(timer);
    if (!fade) {
      under = -1;
      front = back;
      return;
    }
    under = front;
    front = back;
    timer = setTimeout(() => (under = -1), 230);
  }

  const rgba = (a) => `rgba(${HERO_OVERLAY.base.join(',')},${a})`;
  const scrim = (p, dir) => `linear-gradient(${dir}, ${rgba(p.alpha)} 0, ${rgba(p.alpha)} ${p.solidTo * 100}%, ${rgba(0)} ${p.zeroAt * 100}%)`;
  const over = $derived(HERO_OVERLAY[layers[front]?.kind === 'picture' ? 'picture' : 'scene']);
  const isPicture = $derived(layers[front]?.kind === 'picture');
  const g1 = HERO_OVERLAY.glow[0], g2 = HERO_OVERLAY.glow[1];
  const glow = `radial-gradient(55% 45% at ${g1.x * 100}% ${g1.y * 100}%, rgba(${g1.color.join(',')},${g1.alpha}), transparent 70%), radial-gradient(45% 40% at ${g2.x * 100}% ${g2.y * 100}%, rgba(${g2.color.join(',')},${g2.alpha}), transparent 70%)`;
  const pixelated = (l) => l.natural && isPixelated(imageKind(l.natural.w, l.natural.h));
</script>

<div class="hero" class:nofade={!fade} aria-hidden="true" data-kind={layers[front]?.kind} data-blur={isPicture ? (layers[front].blur ? 'on' : 'off') : null}>
  {#each layers as l, i (i)}
    <div class="layer" class:front={front === i} class:under={under === i}>
      {#if l.kind === 'logo'}
        <HomeScene color={l.color} />
      {:else if l.blur}
        <canvas class="pic" bind:this={canvases[i]} width="160" height="90"></canvas>
      {:else}
        <div class="flat" style={l.gradient ? `background: linear-gradient(180deg, ${l.gradient.top}, ${l.gradient.bottom})` : ''}>
          <img class="stage" class:pix={pixelated(l)} src={l.src} alt="" style="width: min(100%, {l.natural.w * 4}px)" />
        </div>
      {/if}
    </div>
  {/each}
  {#if over.dim}<div class="dim" style="background: {rgba(over.dim)}"></div>{/if}
  <div class="scrim" style="background: {scrim(over.top, 'to bottom')}"></div>
  <!-- compact windows (height 700 or less) swap in the longer bottom scrim over a picture (V43b); the brand scene has a lighter one (15.8) -->
  <div class="scrim bottom" style="--normal: {scrim(over.bottom, 'to top')}; --compact: {scrim(over.bottomCompact ?? over.bottom, 'to top')}"></div>
  {#if isPicture}<div class="glow" style="background: {glow}"></div>{/if}
</div>

<style>
  .hero { position: absolute; inset: 0; overflow: hidden; background: var(--bg); z-index: 0; isolation: isolate; }
  .layer { position: absolute; inset: 0; opacity: 0; z-index: 0; }
  .layer.under { opacity: 1; z-index: 1; }
  .layer.front { opacity: 1; z-index: 2; transition: opacity .2s linear; }
  .nofade .layer.front { transition: none; }
  .pic { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; transform: scale(1.12); }
  .flat { position: absolute; inset: 0; display: grid; place-items: center; background: var(--bg); }
  .stage { max-height: 100%; object-fit: contain; opacity: .45; image-rendering: auto; -webkit-mask-image: radial-gradient(closest-side, #000 55%, transparent); mask-image: radial-gradient(closest-side, #000 55%, transparent); }
  .stage.pix { image-rendering: pixelated; }
  .dim, .scrim, .glow { position: absolute; inset: 0; z-index: 3; pointer-events: none; }
  .scrim.bottom { background: var(--normal); }
  @media (max-height: 700px) { .scrim.bottom { background: var(--compact); } }
</style>
