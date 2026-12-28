<script>
  import { app } from '../lib/store.svelte.js';
  import { toast, toasts } from '../lib/ui.svelte.js';
  import { api } from '../lib/api.js';
  import { shelfHolding } from '../lib/homeShelf.js';

  /** `canStop`: whether it has its Stop; a message then stands above it and does not hide it. `size`: its {width, height} in px while a game is open, else null; the cards that would meet it stand above it. */
  let { size = $bindable(null), canStop = $bindable(true) } = $props();
  let box = $state(null);
  $effect(() => {
    const b = app.playing ? box?.[0] : null;
    size = b ? { width: b.inlineSize, height: b.blockSize } : null;
  });

  // the keys that stop the game from anywhere (registered by the app while a game is open)
  const keys = /Mac/i.test(navigator.platform) ? '⌘⌥Q' : 'Ctrl+Alt+Q';

  // the whole text is also the title of the banner and of its lines
  const note = `${keys} stops it from anywhere`;
  const full = $derived(`Playing ${app.playing}. ${note}`);

  // on Home the open game's pill is the Stop; only a game with no tile there keeps this one (PLAY-LOCK-01 4.6)
  const stops = $derived(app.view !== 'home' || !shelfHolding(app.overview, { tab: 'games', query: '', system: null }, app.playingPath));
  $effect(() => {
    canStop = stops;
  });

  async function stop() {
    try {
      await api.stopGame();
    } catch (e) {
      toast(String(e), 'error');
    }
  }
</script>

{#if app.playing}
  <!-- on Home a toast takes the place of a banner without a Stop, which is not drawn meanwhile (it would show as half a line above the toast, 15.3) -->
  <div class="banner" class:onhome={app.view === 'home'} class:covered={!stops && toasts.length > 0} class:plain={!stops} role="status" aria-live="polite" title={full} bind:borderBoxSize={box}>
    <span class="name"
      ><span class="t" title="Playing {app.playing}"><strong>Playing</strong> {app.playing}</span><small title={note}>{note}</small></span
    >
    {#if stops}<button class="stop" onclick={stop}>Stop</button>{/if}
  </div>
{/if}

<style>
  .banner { position: fixed; right: 20px; bottom: 20px; z-index: 40; max-width: 360px; background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 10px 12px 10px 14px; box-shadow: 0 8px 28px rgba(0,0,0,.35); display: flex; align-items: center; gap: 12px; font-size: 13px; }
  /* on Home: left, in the open band above Play, inside the safe area (screen-spec V67, V104): one row of at most 80u, two lines that never wrap
     (the title line and the stop keys end in an ellipsis), as wide as the room left of the panel (`--home-slot`, set by Home) */
  .banner.onhome {
    --u: var(--home-u, 1px); left: 5vw; right: auto; bottom: calc(5vh + 152 * var(--u)); z-index: 4; box-sizing: border-box; height: calc(80 * var(--u));
    max-width: var(--home-slot, calc(760 * var(--u))); border: 0; box-shadow: inset 0 0 0 1px var(--border), 0 8px 28px rgba(0,0,0,.35);
    border-radius: calc(20 * var(--u)); padding: calc(12 * var(--u)) calc(16 * var(--u)) calc(12 * var(--u)) calc(24 * var(--u)); font-size: calc(24 * var(--u)); line-height: calc(30 * var(--u)); gap: calc(16 * var(--u));
  }
  .banner.onhome.plain { padding-right: calc(24 * var(--u)); }
  .banner.onhome.covered { opacity: 0; }
  .banner.onhome .name { min-width: 0; gap: 0; }
  .banner.onhome .t, .banner.onhome small { display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .banner.onhome small { font-size: calc(20 * var(--u)); line-height: calc(26 * var(--u)); color: var(--text-2); }
  .banner.onhome .stop { height: calc(48 * var(--u)); font-size: calc(18 * var(--u)); padding: 0 calc(20 * var(--u)); border-radius: calc(10 * var(--u)); }
  .name { overflow: hidden; display: flex; flex-direction: column; gap: 2px; }
  small { color: var(--muted); font-size: 11px; }
  .stop { flex: none; padding: 6px 14px; border-radius: 8px; border: 1px solid var(--border); background: color-mix(in srgb, var(--text) 8%, transparent); color: var(--text); cursor: pointer; }
  .stop:hover { background: color-mix(in srgb, var(--text) 16%, transparent); }
</style>
