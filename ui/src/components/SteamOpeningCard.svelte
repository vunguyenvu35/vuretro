<script>
  // STEAM-STARTING-1 (screen spec docs/03-design/STEAM-STARTING-1/screen-spec.md 2, 7): one place for "Steam is opening" and,
  // after it, for the notice that this Steam runs without the Dock fix. Off Home it stands beside the sidebar, so Add games
  // stays free; on Home in the slot above Play. What shows, and when, is decided in steamOpening.js.
  import { OPENING_HIDE, NOTICE_DISMISS } from '../lib/steamOpening.js';

  /** `side`: the sidebar's width in px; `moving`: it is folding; `onhold(true|false)`: the pointer or the
   * focus is in the notice; `above`: on Home, the height of the Playing banner it stands on; `lift`: off Home, px above its usual place;
   * `floor`: on Home, px from the bottom that another card takes; `onfocuslost()`: the X that had the focus went with its card. */
  let { opening = null, notice = null, side = 0, moving = false, home = false, above = null, lift = 0, floor = 0, onhide, ondismiss, onhold, onfocuslost } = $props();

  const over = $derived(!home ? `${lift}px` : above === null ? '0px' : `calc(${above}px + 12 * var(--home-u, 1px))`);
  let pointer = false;
  let focus = false;
  const hold = (p, f) => {
    pointer = p;
    focus = f;
    onhold(p || f);
  };
  $effect(() => {
    if (!notice) pointer = focus = false;
  });
  let focused = null;
  $effect.pre(() => {
    opening, notice; // before the page is drawn again
    focused = document.activeElement?.closest('.so') ? document.activeElement : null;
  });
  $effect(() => {
    opening, notice; // and after it
    if (focused && !focused.isConnected) onfocuslost();
    focused = null;
  });
  function onkeydown(e) {
    if (e.key !== 'Escape' || e.defaultPrevented) return;
    e.preventDefault();
    ondismiss();
  }
</script>

{#if opening}
  <div class={['so', { home, moving }]} style="--side: {side}px; --over: {over}; --floor: {floor}px" role="status" aria-live="polite" data-no-pad>
    <div class="head">
      <strong class="title">{opening.title}</strong>
      <button class="x" onclick={onhide} aria-label={OPENING_HIDE}>✕</button>
    </div>
    <div class="track" role="progressbar" aria-label={opening.label}><span class="busy"></span></div>
    <p class="text">{opening.text}</p>
  </div>
{:else if notice}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <!-- a status card, not a control: the listeners only hold its time and let Esc close it from inside; the button is the X -->
  <div
    class={['so', 'note', { home, moving }]}
    style="--side: {side}px; --over: {over}; --floor: {floor}px"
    role="status"
    aria-live="polite"
    data-no-pad
    onmouseenter={() => hold(true, focus)}
    onmouseleave={() => hold(false, focus)}
    onfocusin={() => hold(pointer, true)}
    onfocusout={() => hold(pointer, false)}
    {onkeydown}
  >
    <svg class="ico" viewBox="0 0 20 20" aria-hidden="true"><circle cx="10" cy="10" r="7.4" fill="none" stroke="currentColor" stroke-width="1.6" /><path d="M10 9.2v4.2M10 6.5v.01" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" /></svg>
    <p class="text"><strong>{notice.text}</strong>{#if notice.more}{' '}{notice.more}{/if}</p>
    <button class="x" onclick={ondismiss} aria-label={NOTICE_DISMISS}>✕</button>
  </div>
{/if}

<style>
  .so {
    position: fixed; left: calc(var(--side) + 20px); bottom: calc(20px + var(--over)); z-index: 40; box-sizing: border-box; width: min(350px, calc(100vw - var(--side) - 40px));
    display: flex; flex-direction: column; gap: 8px; padding: 12px 14px; border-radius: 12px; border: 1px solid var(--border);
    background: var(--surface); box-shadow: 0 8px 28px rgba(0, 0, 0, .35); color: var(--text); animation: so-in .2s ease-out;
  }
  .so.moving { transition: left .24s cubic-bezier(.3, .8, .3, 1); }
  @keyframes so-in { from { opacity: 0; } }
  .head { display: flex; align-items: center; gap: 8px; height: 24px; }
  .title { flex: 1; min-width: 0; font-size: 13px; line-height: 19px; font-weight: 600; }
  .x { flex: none; width: 24px; height: 24px; padding: 0; display: grid; place-items: center; border: 0; border-radius: 7px; background: none; color: var(--muted); font-size: 11px; cursor: pointer; }
  .x:hover { background: color-mix(in srgb, var(--text) 8%, transparent); color: var(--text); }
  .x:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
  .track { height: 6px; border-radius: 99px; background: color-mix(in srgb, var(--text) 12%, transparent); overflow: hidden; }
  .busy { display: block; height: 100%; width: 35%; background: var(--accent); animation: slide 1.2s ease-in-out infinite alternate; }
  @keyframes slide { from { margin-left: 0; } to { margin-left: 65%; } }
  .text { flex: 1; min-width: 0; margin: 0; font-size: 13px; line-height: 19px; color: var(--text-2); overflow-wrap: anywhere; }
  .text strong { font-weight: 600; color: var(--text); }

  .so.note { flex-direction: row; align-items: flex-start; }
  .note .ico { flex: none; width: 18px; height: 18px; margin-top: 3px; color: var(--muted); }
  .note .text { padding-top: 2px; }

  /* on Home: the banner slot, scaled by Home's --u (as SteamWaitCard's .sw.sh) */
  .so.home {
    --u: var(--home-u, 1px); --gap: max(2px, calc(3 * var(--u))); --ring: max(3px, calc(4 * var(--u)));
    --foot: max(calc(5vh + 152 * var(--u) + var(--over)), var(--floor));
    left: 5vw; bottom: var(--foot); z-index: 4; width: var(--home-slot, calc(760 * var(--u))); gap: calc(12 * var(--u));
    max-height: calc(95vh - 311.04 * var(--u) - var(--gap) - var(--ring) - var(--foot)); /* its highest line stays */ overflow-y: auto;
    padding: calc(16 * var(--u)) calc(16 * var(--u)) calc(20 * var(--u)) calc(24 * var(--u));
    border: 0; border-radius: calc(20 * var(--u)); box-shadow: inset 0 0 0 1px var(--border), 0 8px 28px rgba(0, 0, 0, .35);
  }
  .home .head { height: calc(40 * var(--u)); }
  .home .title { font-size: calc(24 * var(--u)); line-height: calc(30 * var(--u)); }
  .home .x { width: calc(40 * var(--u)); height: calc(40 * var(--u)); border-radius: calc(10 * var(--u)); font-size: calc(18 * var(--u)); }
  .home .x:focus-visible { outline: none; box-shadow: inset 0 0 0 var(--ring) var(--accent); }
  .home .track { height: calc(8 * var(--u)); }
  .home .text { font-size: calc(20 * var(--u)); line-height: calc(28 * var(--u)); }
  .home.note .ico { width: calc(24 * var(--u)); height: calc(24 * var(--u)); margin-top: calc(8 * var(--u)); }
  .home.note .text { padding-top: calc(6 * var(--u)); }

  @media (prefers-reduced-motion: reduce) {
    .so, .so.moving { animation: none; transition: none; }
    .busy { animation: none; margin-left: 32.5%; opacity: .6; }
  }
</style>
