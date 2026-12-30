<script>
  // PC-QUICKEXIT-1 (screen spec docs/03-design/PC-QUICKEXIT-1/screen-spec.md): a Windows game closed by itself right after
  // it started. Information only: it takes no focus, blocks nothing and stays until X, Esc / B, the next launch or the next
  // quick exit (2.2). Off Home it sits in the Playing banner's corner; on Home in the banner / toast slot (2.1).
  import { cardText, QX_BUTTON, QX_DISMISS } from '../lib/quickExit.js';

  /** `qx`: the `quickExit` of `game-exited` (null: nothing drawn); `title`: the game's library title or null. */
  // `above`: the height of the Playing banner while a game is open; the card stands on it (STEAM-STARTING-1 6.1). `size`: its own.
  // STEAM-1 2.8 / 2.9: a Steam game's card has an Open Steam row under the body, and a failed Play through Steam has the log
  // row only when there is a log
  let { qx, title = null, home = false, covered = false, ondismiss, onreveal, onopensteam = () => {}, onfocuslost = () => {}, onshow = () => {}, data = null, floor = null, above = null, size = $bindable(null) } = $props();
  // SEC-AUDIT-1.3: `data`, a card of dataNotices.js or backupNotices.js, stands here with its own words instead of `qx`; `floor`: on Home without games,
  // the bottom of the lowest button in px: the card is under it; `onshow(path)`: its Show in folder; `onfocuslost()`: the button that had the focus went with the card
  const uid = $props.id();
  const t = $derived(data ? { ...data, button: QX_BUTTON } : qx ? cardText(qx, title) : null);

  let focused = null;
  $effect.pre(() => {
    void t;
    focused = document.activeElement?.closest('.qx') ? document.activeElement : null;
  });
  $effect(() => {
    void t;
    if (focused && !focused.isConnected) onfocuslost();
    focused = null;
  });

  // 2.3: off Home the toast stack (Toasts.svelte) sits above the card, its lowest toast 10 px over the card's top (the stack's
  // own gap). The card publishes its border-box height + 10 as --qx-lift; on Home, or with no card, the lift is taken back.
  let box = $state(null);
  $effect(() => {
    const h = box?.[0]?.blockSize ?? 0;
    const lift = t && !home ? h + 10 + (above === null ? 0 : above + 10) : 0;
    const s = document.documentElement.style;
    if (lift) s.setProperty('--qx-lift', `${lift}px`);
    else s.removeProperty('--qx-lift');
    return () => s.removeProperty('--qx-lift');
  });

  $effect(() => {
    const b = t ? box?.[0] : null;
    size = b ? { width: b.inlineSize, height: b.blockSize } : null;
  });

  function onkeydown(e) {
    if (e.key === 'Escape' && !e.defaultPrevented) {
      e.preventDefault();
      ondismiss();
    }
  }
</script>

{#if t}
{#key data?.key}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <!-- a status card, not a control: the listener only lets Esc close it from inside; the buttons are Show in folder and the X -->
  <div class={['qx', home && 'qh', home && floor !== null && 'he', covered && 'covered']} style:--over={above === null ? null : home ? `calc(${above}px + 12 * var(--home-u, 1px))` : `${above + 10}px`} style:--he-floor={floor === null ? null : `${floor}px`} role="status" aria-live="polite" aria-labelledby="{uid}-t" bind:borderBoxSize={box} {onkeydown}>
    <span class="chip" aria-hidden="true">
      <svg viewBox="0 0 20 20"><path d="M10 3.2l7.2 12.6H2.8L10 3.2zM10 8.4v3.4m0 2.2v.01" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>
    </span>
    <strong class="title" id="{uid}-t">{t.title}</strong>
    <p class="body">{t.body}</p>
    {#if t.openSteam}
      <button class="reveal opensteam" onclick={onopensteam}>Open Steam</button>
    {/if}
    {#if t.path || t.show}
      <div class="logrow">
        <span class={['loglabel', t.mono && 'mono']}>{t.label}</span>
        {#if !data || t.show}
          <button class="reveal" onclick={() => (data ? onshow(t.show) : onreveal())}>{t.button}</button>
        {/if}
      </div>
      {#if t.path}<span class={['path', data && 'lines']}>{t.path}</span>{/if}
    {/if}
    <!-- screen spec 5: last in the DOM so Tab reaches "Show in folder" first; drawn in row 1, column 3 by its own grid place -->
    <button class="x" onclick={ondismiss} aria-label={QX_DISMISS}>✕</button>
  </div>
{/key}
{/if}

<style>
  /* 3.1: off Home, the Playing banner's corner, desktop px */
  .qx {
    position: fixed; right: 20px; bottom: calc(20px + var(--over, 0px)); z-index: 40; box-sizing: border-box; width: min(380px, calc(100vw - 40px)); max-height: calc(100vh - 40px - var(--over, 0px)); overflow-y: auto;
    display: grid; grid-template-columns: 30px minmax(0, 1fr) 24px; column-gap: 12px; align-items: start;
    background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 12px 12px 14px 14px; box-shadow: 0 8px 28px rgba(0, 0, 0, .35);
    color: var(--text); animation: qx-in .2s ease-out;
  }
  .qx.covered { visibility: hidden; }
  @keyframes qx-in { from { opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { .qx { animation: none; } }
  .qx :is(.title, .body, .loglabel, .path) { min-width: 0; overflow-wrap: anywhere; }
  .chip { width: 30px; height: 30px; border-radius: 9px; display: grid; place-items: center; color: var(--accent); background: color-mix(in srgb, var(--accent) 15%, transparent); }
  .chip svg { width: 18px; height: 18px; }
  .title { font-size: 13px; line-height: 19px; font-weight: 600; color: var(--text); padding-top: 5px; }
  .x { grid-row: 1; grid-column: 3; width: 24px; height: 24px; margin-top: 3px; padding: 0; display: grid; place-items: center; border: 0; border-radius: 7px; background: none; color: var(--muted); font-size: 11px; cursor: pointer; }
  .x:hover { background: color-mix(in srgb, var(--text) 8%, transparent); color: var(--text); }
  .x:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
  .body, .logrow, .path { grid-column: 2 / 4; }
  /* STEAM-1 4.4: the Open Steam row, left on the text column, 10 px under the body (Home 4u + the 8u row gap) */
  .opensteam { grid-column: 2 / 4; justify-self: start; margin-top: 10px; }
  .body { margin: 6px 0 0; font-size: 13px; line-height: 19px; font-weight: 400; color: var(--text-2); }
  .logrow { margin-top: 10px; display: flex; align-items: center; justify-content: space-between; gap: 8px; min-width: 0; }
  .loglabel { font-size: 12px; line-height: 17px; color: var(--muted); }
  .loglabel.mono { font-family: var(--font-mono); }
  .logrow:has(> .mono) { gap: 6px; } /* SEC-AUDIT-1.3, mockup 11: both file names in one line */
  .reveal {
    flex: none; height: 28px; padding: 0 12px; border-radius: 8px; border: 1px solid var(--border); background: color-mix(in srgb, var(--text) 8%, transparent);
    color: var(--text); font-size: 12px; font-weight: 500; cursor: pointer;
  }
  .reveal:hover { background: color-mix(in srgb, var(--text) 16%, transparent); }
  .reveal:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .path { margin-top: 4px; font-family: var(--font-mono); font-size: 12px; line-height: 17px; color: var(--text); user-select: text; -webkit-user-select: text; }

  .path.lines { white-space: pre-wrap; } /* BACKUP-SYSTEM-1: one name, or one console, on a line */

  /* 3.2: on Home, the banner / toast slot, scaled by Home's --u; its top stays 16u below the shelf's selection frame
     (frame bottom = 5vh + (100 + 184 + 11.04)u + gap + ring), so the tallest it may be is (Play top - 24u) - that line */
  .qx.qh {
    --u: var(--home-u, 1px); --gap: max(2px, calc(3 * var(--u))); --ring: max(3px, calc(4 * var(--u)));
    left: 5vw; right: auto; bottom: calc(5vh + 152 * var(--u) + var(--over, 0px)); z-index: 4; width: var(--home-slot, calc(760 * var(--u)));
    max-height: calc(90vh - 463.04 * var(--u) - var(--gap) - var(--ring) - var(--over, 0px));
    grid-template-columns: calc(36 * var(--u)) minmax(0, 1fr) calc(40 * var(--u)); column-gap: calc(12 * var(--u)); row-gap: calc(8 * var(--u));
    border: 0; border-radius: calc(20 * var(--u)); padding: calc(16 * var(--u)) calc(16 * var(--u)) calc(20 * var(--u)) calc(24 * var(--u));
    box-shadow: inset 0 0 0 1px var(--border), 0 8px 28px rgba(0, 0, 0, .35);
  }
  /* SEC-AUDIT-1.3: Home without games has no Play: at the bottom, and never higher than 8 px under the lowest button */
  .qx.he { bottom: 5vh; width: min(calc(1280 * var(--u)), 90vw); max-height: calc(95vh - var(--he-floor) - 8px); }
  .qh .chip { width: calc(36 * var(--u)); height: calc(36 * var(--u)); border-radius: calc(10 * var(--u)); }
  .qh .chip svg { width: calc(24 * var(--u)); height: calc(24 * var(--u)); }
  .qh .title { font-size: calc(24 * var(--u)); line-height: calc(30 * var(--u)); padding-top: calc(3 * var(--u)); }
  .qh .x { width: calc(40 * var(--u)); height: calc(40 * var(--u)); margin-top: calc(-2 * var(--u)); border-radius: calc(10 * var(--u)); font-size: calc(18 * var(--u)); }
  .qh .body { margin: 0; font-size: calc(20 * var(--u)); line-height: calc(28 * var(--u)); }
  .qh .logrow { margin-top: calc(4 * var(--u)); gap: calc(8 * var(--u)); }
  .qh .loglabel { font-size: calc(20 * var(--u)); line-height: calc(28 * var(--u)); }
  .qh .reveal { height: calc(40 * var(--u)); padding: 0 calc(16 * var(--u)); border: 0; border-radius: calc(10 * var(--u)); box-shadow: inset 0 0 0 1px var(--border); font-size: calc(20 * var(--u)); font-weight: 600; }
  .qh .opensteam { margin-top: calc(4 * var(--u)); }
  .qh .path { margin-top: calc(-4 * var(--u)); font-size: calc(20 * var(--u)); line-height: calc(28 * var(--u)); }
  /* the Home ring: a --bg gap, then the --accent ring (as Home's own controls) */
  .qh :is(.x, .reveal):focus-visible { outline: none; box-shadow: 0 0 0 var(--gap) var(--bg), 0 0 0 calc(var(--gap) + var(--ring)) var(--accent); }
</style>
