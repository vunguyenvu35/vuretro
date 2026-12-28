<script>
  import { app } from '../lib/store.svelte.js';
  import { stepText } from '../lib/launchcard.js';
  import { isSteamLine } from '../lib/steamPlay.js';
  import { REASON_TEXT, NOTICE_TITLE, NOTICE_HOWTO, FOOTNOTE, FOOTNOTE_AGAIN, NOTICE_MS } from '../lib/baseRetry.js';

  /** STEAM-STARTING-1 6. `hideNotice`: another card wins over the components notice; it waits, and its time with it. `drawn`: the setup or download card is there; `size`: its {width, height} in px, else null. */
  let { hideNotice = false, drawn = $bindable(false), size = $bindable(null) } = $props();

  /** Shown while Play fetches a core the game needs, so the wait is never a silent one. */
  const d = $derived(app.downloading);
  const name = $derived(d ? d.core.replace(/_libretro$/, '') : '');
  // the lines of a Play through Steam belong to the Steam wait card (STEAM-1 2.7)
  const preparing = $derived(!!app.preparing && !d && app.preparing !== 'Starting' && !isSteamLine(app.preparing));
  $effect(() => {
    drawn = preparing || !!d;
  });
  let box = $state(null);
  $effect(() => {
    const b = preparing || d ? box?.[0] : null;
    size = b ? { width: b.inlineSize, height: b.blockSize } : null;
  });
  const notice = $derived(!preparing && !d ? app.baseNotice : null);
  const reason = $derived(notice ? (REASON_TEXT[notice.reason] ?? REASON_TEXT.component) : '');

  /** The notice goes after 12 s; the time stands still while the pointer or the focus is in it. */
  let held = $state(false);
  let left = NOTICE_MS;
  $effect(() => {
    if (!notice || held || hideNotice) return;
    const from = Date.now();
    const t = setTimeout(() => (app.baseNotice = null), left);
    return () => {
      clearTimeout(t);
      left = Math.max(0, left - (Date.now() - from));
    };
  });
  $effect(() => {
    if (hideNotice) held = false; // a card that is gone sends no "pointer left"
  });
  $effect(() => {
    if (!notice) left = NOTICE_MS;
  });
  const dismiss = () => (app.baseNotice = null);
</script>

{#if preparing}
  <div class="banner prep" role="status" aria-live="polite" bind:borderBoxSize={box}>
    <div class="line"><strong>Setting the game up…</strong></div>
    <div class="track" role="progressbar" aria-label="Setting the game up"><span class="busy"></span></div>
    <small class="status">{stepText(app.preparing)}</small>
    <small class="note">{app.retrying ? FOOTNOTE_AGAIN : FOOTNOTE}</small>
  </div>
{/if}

{#if notice && !hideNotice}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <!-- a status card, not a control: the listeners only pause the 12 s timer and let Esc close it from inside; the button is the X -->
  <div
    class="banner prep notice"
    role="status"
    aria-live="polite"
    onmouseenter={() => (held = true)}
    onmouseleave={() => (held = false)}
    onfocusin={() => (held = true)}
    onfocusout={() => (held = false)}
    onkeydown={(e) => e.key === 'Escape' && dismiss()}
  >
    <div class="head">
      <svg class="ico" viewBox="0 0 20 20" width="18" height="18" aria-hidden="true"><path d="M10 3.2l7.2 12.6H2.8L10 3.2zM10 8.4v3.4m0 2.2v.01" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>
      <strong>{NOTICE_TITLE}</strong>
      <button class="x" onclick={dismiss} aria-label="Dismiss">✕</button>
    </div>
    <small class="reason">{reason}</small>
    <small class="howto">{NOTICE_HOWTO}</small>
  </div>
{/if}

{#if d}
  <div class="banner" role="status" aria-live="polite" bind:borderBoxSize={box}>
    <div class="line"><strong>Getting the {name} core…</strong> <span>{d.percent}%</span></div>
    <div class="track"><span style="width:{d.percent}%"></span></div>
    <small>The game starts when it is ready. A large core can take a few minutes.</small>
  </div>
{/if}

<style>
  .banner { position: fixed; left: 20px; bottom: 20px; z-index: 40; width: 320px; background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 12px 14px; box-shadow: 0 8px 28px rgba(0,0,0,.35); display: flex; flex-direction: column; gap: 8px; }
  .banner.prep { width: min(350px, calc(100vw - 40px)); box-sizing: border-box; }
  .banner :is(strong, small, span, div) { min-width: 0; overflow-wrap: anywhere; word-break: normal; }
  .line { display: flex; justify-content: space-between; gap: 12px; font-size: 13px; }
  .line span { color: var(--muted); font-variant-numeric: tabular-nums; }
  .track { height: 6px; border-radius: 99px; background: color-mix(in srgb, var(--text) 12%, transparent); overflow: hidden; }
  .track span { display: block; height: 100%; background: var(--accent); transition: width .25s ease; }
  .head { display: flex; align-items: center; gap: 8px; font-size: 13px; color: var(--text); }
  .head strong { flex: 1; font-weight: 600; }
  .head .ico { flex: none; color: var(--accent); }
  .head .x { flex: none; width: 24px; height: 24px; display: grid; place-items: center; background: none; border: 0; border-radius: 6px; color: var(--muted); cursor: pointer; font-size: 12px; }
  .head .x:hover { background: color-mix(in srgb, var(--text) 12%, transparent); color: var(--text); }
  .head .x:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
  small { color: var(--muted); font-size: 12px; line-height: 1.4; }
.track .busy { width: 35%; animation: slide 1.2s ease-in-out infinite alternate; }
  @keyframes slide { from { margin-left: 0; } to { margin-left: 65%; } }
  @media (prefers-reduced-motion: reduce) { .track .busy { animation: none; margin-left: 32.5%; opacity: .6; } }
</style>
