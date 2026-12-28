<script>
  /**
   * STEAM-1: the Steam dialog, one dialog in five states (screen spec 2.2, 4.2, 6): intro,
   * working, sign in, ready, failed. It asks no question and has no field: the sign-in is in
   * Steam's own window. Closing never stops the setup.
   */
  import { STEPS, stepRows, failure, NEED_TEXT } from '../lib/steam.js';
  import { formatBytes } from '../lib/layout.js';
  import { dialogSign } from '../lib/steamOpening.js';

  let {
    phase = null,
    step = null,
    percent = null,
    issue = null,
    incomplete = false,
    failedAt = 0,
    /** what the sign-in step says (STEAM-STARTING-1, screen spec 4.1) */
    signin = dialogSign('idle'),
    onsetup = () => {},
    onclose = () => {},
    onstop = () => {},
    onopen = () => {},
    onretry = () => {},
    onreveal = () => {},
  } = $props();

  const TITLES = { intro: 'Set up Steam', working: 'Setting up Steam', signin: 'Sign in to Steam', ready: 'Steam is ready', failed: 'Setting up Steam' };
  const WORDS = { done: 'done', now: 'in progress', todo: 'not started', fail: 'failed' };

  let rows = $derived(stepRows({ phase, step, percent, failedAt }));
  let notice = $derived(phase === 'failed' ? failure(issue, formatBytes) : null);
  let current = $derived(rows.find((r) => r.state === 'now'));
  // the live region says the step, never each percentage
  let spoken = $derived(phase === 'working' && current ? current.label : '');

  let box = $state();
  let focusBtn = $state();
  let openBtn = $state(); // takes the focus itself: WebKit gives a clicked button none
  $effect(() => {
    phase;
    focusBtn?.focus();
  });

  $effect(() => {
    if (signin.state === 'failed') openBtn?.scrollIntoView({ block: 'nearest' }); // a log row can make the box scroll
  });

  function onkeydown(e) {
    if (!phase) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      onclose();
    } else if (e.key === 'Tab' && box) {
      // focus stays in the dialog
      const all = [...box.querySelectorAll('button:not([disabled])')];
      if (!all.length) return;
      const first = all[0];
      const last = all[all.length - 1];
      if (e.shiftKey && document.activeElement === first) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && document.activeElement === last) {
        e.preventDefault();
        first.focus();
      } else if (!box.contains(document.activeElement)) {
        e.preventDefault();
        first.focus();
      }
    }
  }
</script>

<svelte:window {onkeydown} />

{#snippet logrow(log, shown)}
  <div class="logrow"><span class="lbl">Log</span><button class="sb" onclick={() => onreveal(log)}>Show in folder</button></div>
  <div class="path">{shown ?? log}</div>
{/snippet}

{#if phase}
  <div class="scrim" role="presentation">
    <div class="sd" bind:this={box} role="dialog" aria-modal="true" aria-labelledby="steam-dlg-title" tabindex="-1">
      <div class="hd">
        <span class="chip" aria-hidden="true">
          <svg viewBox="0 0 16 16" width="20" height="20"><path d="M3.2 5.5h9.6l-.7 8H3.9l-.7-8z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" /><path d="M5.8 7V4.6a2.2 2.2 0 014.4 0V7" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" /></svg>
        </span>
        <h2 id="steam-dlg-title">{TITLES[phase]}</h2>
      </div>

      {#if phase === 'intro'}
        <p class="lead">Vuretro installs Steam for Windows from Valve and runs it on this Mac. You then sign in and install your games in Steam’s own window, and they appear in your library by themselves.</p>
        {#if incomplete}<p class="again">The last setup stopped before it finished. It picks up where it stopped.</p>{/if}
        <ul class="facts">
          <li>
            <svg viewBox="0 0 16 16" width="18" height="18" aria-hidden="true"><rect x="3.5" y="7" width="9" height="7" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.4" /><path d="M5.5 7V5a2.5 2.5 0 015 0v2" fill="none" stroke="currentColor" stroke-width="1.4" /></svg>
            <span>You sign in only in Steam’s window, with your password or with the QR code in the Steam mobile app. Vuretro never sees your password.</span>
          </li>
          <li>
            <svg viewBox="0 0 16 16" width="18" height="18" aria-hidden="true"><rect x="2" y="4" width="12" height="8" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.4" /><circle cx="11" cy="8" r=".9" fill="currentColor" /></svg>
            <span>{NEED_TEXT}</span>
          </li>
          <li>
            <svg viewBox="0 0 16 16" width="18" height="18" aria-hidden="true"><circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="1.4" /><path d="M8 4.8V8l2.2 1.4" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" /></svg>
            <span>Takes a few minutes. You can keep using Vuretro meanwhile.</span>
          </li>
        </ul>
      {:else}
        <ol class="steps" aria-label="Steps">
          {#each rows as row, i (i)}
            <li class={row.state} aria-current={row.state === 'now' ? 'step' : undefined}>
              <span class="g" aria-hidden="true">
                {#if row.state === 'done'}
                  <svg viewBox="0 0 16 16" width="16" height="16"><path d="M3 8.5l3.2 3.2L13 4.8" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" /></svg>
                {:else if row.state === 'fail'}
                  <svg viewBox="0 0 16 16" width="16" height="16"><path d="M4 4l8 8M12 4l-8 8" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" /></svg>
                {:else}
                  <i></i>
                {/if}
              </span>
              <span>{row.label}<span class="vh"> ({WORDS[row.state]})</span></span>
              {#if row.detail}<span class="det">{row.detail}</span>{/if}
              {#if phase === 'working' && row.state === 'now'}
                <div class="bar">
                  {#if row.percent !== null}<span style="width: {row.percent}%"></span>{:else}<span class="busy"></span>{/if}
                </div>
              {/if}
            </li>
          {/each}
        </ol>
        <p class="vh" aria-live="polite">{spoken}</p>
      {/if}

      {#if phase === 'working'}
        <p class="foot">You can close this window. Setup keeps going, and Steam’s window opens when it is ready.</p>
      {:else if phase === 'signin' && signin.state === 'failed'}
        <div class="notice" role="alert"><span class="w" aria-hidden="true">⚠</span><b>{signin.title}</b><span>{signin.text}</span></div>
        {#if signin.log}{@render logrow(signin.log, signin.logShown)}{/if}
      {:else if phase === 'signin'}
        <div class="callout">
          {#if signin.state === 'opening'}
            <div class="say" role="status" aria-live="polite">
              <b>{signin.title}</b>
              <div class="bar" role="progressbar" aria-label={signin.label}><span class="busy"></span></div>
              {signin.text}
            </div>
          {:else}
            <div class="say">{signin.text}</div>
          {/if}
          <small>Vuretro never sees your password. If Steam asks for a code, it is in your email or in the Steam mobile app.</small>
        </div>
      {:else if phase === 'ready'}
        <p class="lead">Install your games in Steam’s window. When Steam has finished installing a game, it appears in your library by itself, under PC (Windows).</p>
      {:else if phase === 'failed' && notice}
        <div class="notice" role="alert"><span class="w" aria-hidden="true">⚠</span><b>{notice.title}</b><span>{notice.line}</span></div>
        {#if issue?.log}{@render logrow(issue.log, issue.logShown)}{/if}
      {/if}

      <div class="btns">
        {#if phase === 'intro'}
          <button class="b" onclick={onclose}>Cancel</button>
          <button class="b primary" bind:this={focusBtn} onclick={onsetup}>Set up Steam</button>
        {:else if phase === 'working'}
          <button class="b quiet" onclick={onstop}>Stop setup</button>
          <span class="sp"></span>
          <button class="b" bind:this={focusBtn} onclick={onclose}>Close</button>
        {:else if phase === 'signin'}
          <button class="b" bind:this={openBtn} onclick={() => (openBtn.focus(), onopen())}>{signin.button}</button>
          <button class="b" bind:this={focusBtn} onclick={onclose}>Close</button>
        {:else if phase === 'ready'}
          <button class="b primary" bind:this={focusBtn} onclick={onclose}>Close</button>
        {:else}
          <button class="b" onclick={onclose}>Close</button>
          <button class="b primary" bind:this={focusBtn} onclick={onretry}>Try again</button>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; background: rgba(5, 7, 12, .6); display: grid; place-items: center; z-index: 60; }
  .sd { width: min(480px, calc(100vw - 40px)); max-height: 86vh; overflow-x: hidden; overflow-y: auto; background: var(--surface); border: 1px solid var(--border); border-radius: 14px; padding: 24px; text-align: left; }
  .sd:focus { outline: none; }
  .hd { display: flex; align-items: center; gap: 12px; }
  .chip { flex: none; width: 36px; height: 36px; border-radius: 10px; display: grid; place-items: center; color: var(--accent); background: color-mix(in srgb, var(--accent) 15%, transparent); }
  h2 { margin: 0; font: 600 18px/24px var(--font-head); letter-spacing: -.01em; }
  .lead { margin: 16px 0 0; font-size: 14px; line-height: 21px; color: var(--text-2); }
  .again { margin: 8px 0 0; font-size: 12px; line-height: 17px; color: var(--muted); }
  .facts { list-style: none; margin: 16px 0 0; padding: 0; display: grid; gap: 10px; }
  .facts li { display: grid; grid-template-columns: 18px minmax(0, 1fr); column-gap: 10px; font-size: 13px; line-height: 19px; color: var(--text-2); }
  .facts li svg { color: var(--muted); margin-top: .5px; }
  .steps { list-style: none; margin: 16px 0 0; padding: 0; display: grid; gap: 4px; }
  .steps li { display: grid; grid-template-columns: 20px minmax(0, 1fr); column-gap: 10px; align-items: start; padding: 6px 0; font-size: 13px; line-height: 20px; color: var(--muted); }
  .g { width: 20px; height: 20px; display: grid; place-items: center; }
  .done .g { color: var(--ok); }
  /* li.now / li.fail: they must outrank `.steps li` (DEF-STEAM1-02) */
  .steps li.now { color: var(--text); font-weight: 600; }
  .now .g i { width: 16px; height: 16px; box-sizing: border-box; border-radius: 50%; border: 2.5px solid color-mix(in srgb, var(--accent) 25%, transparent); border-top-color: var(--accent); display: block; animation: spin .9s linear infinite; }
  .todo .g i { width: 8px; height: 8px; box-sizing: border-box; border-radius: 50%; border: 1.5px solid var(--muted); display: block; }
  .steps li.fail { color: var(--text); font-weight: 600; }
  .fail .g { color: var(--bad); }
  .det { grid-column: 2; font-weight: 400; font-size: 12px; line-height: 17px; color: var(--muted); margin-top: 2px; }
  .bar { grid-column: 2; height: 6px; border-radius: 99px; background: color-mix(in srgb, var(--text) 12%, transparent); overflow: hidden; margin-top: 8px; }
  .bar span { display: block; height: 100%; background: var(--accent); border-radius: 99px; }
  .bar .busy { width: 35%; animation: slide 1.2s ease-in-out infinite alternate; }
  .callout { margin-top: 16px; padding: 12px 14px; border-radius: 10px; border: 1px solid color-mix(in srgb, var(--accent) 40%, var(--border)); background: color-mix(in srgb, var(--accent) 8%, var(--surface)); font-size: 13px; line-height: 19px; color: var(--text); }
  .say { min-height: 79px; } /* the tallest state, so that the buttons stay where they are */
  .say b { display: block; font-weight: 600; }
  .say .bar { margin: 8px 0; }
  .callout small { display: block; margin-top: 6px; font-size: 12px; line-height: 17px; color: var(--text-2); }
  .notice { margin-top: 16px; padding: 12px 14px; border-radius: 10px; border: 1px solid var(--bad); background: color-mix(in srgb, var(--bad) 6%, var(--surface)); display: grid; grid-template-columns: 18px minmax(0, 1fr); column-gap: 10px; font-size: 13px; line-height: 19px; }
  .notice .w { grid-column: 1; grid-row: 1 / 3; color: var(--bad); font-weight: 700; }
  .notice b { grid-column: 2; grid-row: 1; font-weight: 600; color: var(--text); }
  .notice span:not(.w) { grid-column: 2; grid-row: 2; color: var(--text-2); }
  .logrow { margin-top: 12px; display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .lbl { font-size: 12px; line-height: 17px; color: var(--muted); }
  .path { margin-top: 4px; font: 12px/17px var(--font-mono); color: var(--text); overflow-wrap: anywhere; user-select: text; -webkit-user-select: text; }
  .foot { margin: 16px 0 0; font-size: 12px; line-height: 17px; color: var(--muted); }
  .btns { display: flex; justify-content: flex-end; gap: 10px; margin-top: 24px; }
  .sp { flex: 1; }
  .b { height: 36px; padding: 0 16px; border-radius: 10px; font: 600 13px var(--font-body); border: 1px solid var(--border); background: var(--surface-2); color: var(--text); display: inline-flex; align-items: center; cursor: pointer; }
  .b:hover { background: color-mix(in srgb, var(--surface-2) 70%, var(--text) 6%); }
  .b.primary { background: var(--accent); border-color: var(--accent); color: #090b10; }
  .b.primary:hover { filter: brightness(1.08); }
  .b.quiet { background: none; border-color: transparent; color: var(--muted); padding: 0 10px; }
  .b.quiet:hover { color: var(--text); background: color-mix(in srgb, var(--text) 8%, transparent); }
  .b:focus-visible, .sb:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .sb { flex: none; height: 28px; padding: 0 12px; border-radius: 8px; border: 1px solid var(--border); background: color-mix(in srgb, var(--text) 8%, transparent); color: var(--text); font: 500 12px var(--font-body); display: inline-flex; align-items: center; cursor: pointer; }
  .sb:hover { background: color-mix(in srgb, var(--text) 16%, transparent); }
  .vh { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; border: 0; }
  @keyframes spin { to { transform: rotate(360deg); } }
  @keyframes slide { from { margin-left: 0; } to { margin-left: 65%; } }
  @media (prefers-reduced-motion: reduce) {
    .now .g i { animation: none; }
    .bar .busy { animation: none; margin-left: 32.5%; opacity: .6; }
  }
</style>
