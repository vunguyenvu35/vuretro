<script>
  // STEAM-1 slice 3 (screen spec docs/03-design/STEAM-1/screen-spec.md 2.7, 4.3, 7 W1-W5): while Play waits for Steam
  // and for the game Steam starts. A variant of the setup card (`.banner.prep`): it appears 1 s after Play when the game
  // is not running yet, changes state in place from the `pc-preparing` lines L1-L3, takes no focus and blocks nothing.
  // Off Home it sits where the setup card does; on Home in the banner slot, as the Playing banner and the quick-exit card.
  import { waitState, waitCard, WAIT_DELAY_MS } from '../lib/steamPlay.js';

  /** `wait`: {path, title, since} while a Steam game is being started (null otherwise); `line`: the last `pc-preparing`; `drawn`: whether the card is there. */
  let { wait = null, line = null, home = false, delay = WAIT_DELAY_MS, drawn = $bindable(false), onopensteam, onstop } = $props();

  let late = $state(delay <= 0);
  $effect(() => {
    if (!wait) {
      late = delay <= 0;
      return;
    }
    const left = delay - (Date.now() - (wait.since ?? Date.now()));
    if (left <= 0) {
      late = true;
      return;
    }
    late = false;
    const t = setTimeout(() => (late = true), left);
    return () => clearTimeout(t);
  });

  const c = $derived(wait && late ? waitCard(waitState(line) ?? (wait.restored ? 'W2b' : null), wait.title) : null);
  $effect(() => {
    drawn = !!c;
  });
</script>

{#if c}
  <div class={['sw', home && 'sh']} role="status" aria-live="polite">
    <strong class="title">{c.title}</strong>
    <div class="track" role="progressbar" aria-label={c.label}><span class="busy"></span></div>
    {#if c.body}<p class="body">{c.text}</p>{:else}<small class="note">{c.text}</small>{/if}
    <div class="actions">
      {#if c.openSteam}<button class="b" onclick={onopensteam}>Open Steam</button>{/if}
      <button class="b" onclick={onstop}>Stop waiting</button>
    </div>
  </div>
{/if}

<style>
  /* 4.3, off Home: the setup card's place and anatomy */
  .sw {
    position: fixed; left: 20px; bottom: 20px; z-index: 40; box-sizing: border-box; width: min(350px, calc(100vw - 40px));
    display: flex; flex-direction: column; gap: 8px; padding: 12px 14px; border-radius: 12px; border: 1px solid var(--border);
    background: var(--surface); box-shadow: 0 8px 28px rgba(0, 0, 0, .35); color: var(--text); animation: sw-in .2s ease-out;
  }
  @keyframes sw-in { from { opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { .sw { animation: none; } }
  .sw :is(.title, .body, .note) { min-width: 0; overflow-wrap: anywhere; margin: 0; }
  .title { font-size: 13px; line-height: 19px; font-weight: 600; color: var(--text); }
  .track { height: 6px; border-radius: 99px; background: color-mix(in srgb, var(--text) 12%, transparent); overflow: hidden; }
  .track .busy { display: block; height: 100%; width: 35%; background: var(--accent); animation: slide 1.2s ease-in-out infinite alternate; }
  @keyframes slide { from { margin-left: 0; } to { margin-left: 65%; } }
  @media (prefers-reduced-motion: reduce) { .track .busy { animation: none; margin-left: 32.5%; opacity: .6; } }
  .note { font-size: 12px; line-height: 17px; color: var(--muted); }
  .body { font-size: 13px; line-height: 19px; color: var(--text-2); }
  .actions { margin-top: 2px; display: flex; justify-content: flex-end; gap: 8px; }
  .b {
    height: 28px; padding: 0 12px; border-radius: 8px; border: 1px solid var(--border); background: color-mix(in srgb, var(--text) 8%, transparent);
    color: var(--text); font-size: 12px; font-weight: 500; cursor: pointer;
  }
  .b:hover { background: color-mix(in srgb, var(--text) 16%, transparent); }
  .b:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }

  /* 4.3, on Home: the banner slot, scaled by Home's --u (as the quick-exit card on Home, PC-QUICKEXIT-1 3.2) */
  .sw.sh {
    --u: var(--home-u, 1px); --gap: max(2px, calc(3 * var(--u))); --ring: max(3px, calc(4 * var(--u)));
    left: 5vw; bottom: calc(5vh + 152 * var(--u)); z-index: 4; width: var(--home-slot, calc(760 * var(--u)));
    max-height: calc(90vh - 463.04 * var(--u) - var(--gap) - var(--ring)); overflow-y: auto;
    gap: calc(12 * var(--u)); padding: calc(16 * var(--u)) calc(16 * var(--u)) calc(20 * var(--u)) calc(24 * var(--u));
    border: 0; border-radius: calc(20 * var(--u)); box-shadow: inset 0 0 0 1px var(--border), 0 8px 28px rgba(0, 0, 0, .35);
  }
  .sh .title { font-size: calc(24 * var(--u)); line-height: calc(30 * var(--u)); }
  .sh .track { height: calc(8 * var(--u)); }
  .sh :is(.note, .body) { font-size: calc(20 * var(--u)); line-height: calc(28 * var(--u)); color: var(--text-2); }
  .sh .actions { gap: calc(12 * var(--u)); margin-top: 0; }
  .sh .b { height: calc(40 * var(--u)); padding: 0 calc(16 * var(--u)); border: 0; border-radius: calc(10 * var(--u)); box-shadow: inset 0 0 0 1px var(--border); font-size: calc(20 * var(--u)); font-weight: 600; }
  .sh .b:focus-visible { outline: none; box-shadow: 0 0 0 var(--gap) var(--bg), 0 0 0 calc(var(--gap) + var(--ring)) var(--accent); }
</style>
