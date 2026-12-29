<script>
  /** Home with no games at all (R35, V63): the Library's first-run words over the brand scene, the first button focused. */
  import { onMount } from 'svelte';
  import { app, pickRomFiles, pickRomFolder, openPcWizard, runDemo, refresh } from '../../lib/store.svelte.js';
  import { WELCOME } from '../../lib/welcome.js';
  import { playLook } from '../../lib/playLock.js';
  import { homeStatus } from '../../lib/homeState.svelte.js';
  import LockLabel from '../LockLabel.svelte';

  const ov = $derived(app.overview);
  const look = $derived(playLook(app, null)); // the demo
  const noFolder = $derived(!ov?.rom_dir && !ov?.games?.length);
  let first = $state();
  let buttons = $state();
  const measure = () => (homeStatus.emptyFloor = buttons?.getBoundingClientRect().bottom ?? 0);
  $effect(() => {
    // the texts above it can change its place without changing its size, so the whole section is watched
    const seen = new ResizeObserver(measure);
    for (const el of [buttons, ...buttons.parentElement.children]) seen.observe(el);
    measure();
    return () => seen.disconnect();
  });
  onMount(() => first?.focus({ preventScroll: true }));
</script>

<svelte:window onresize={measure} />

<section class="empty" aria-label="First run">
  <h1>{noFolder ? WELCOME.titleFirst : WELCOME.titleNone}</h1>
  <p>
    {#if noFolder}{WELCOME.leadFirst}{:else}vuretro found no games it recognizes{#if ov?.rom_dir} in {ov.rom_dir}{/if}. Import some ROMs to get started.{/if}
  </p>
  <div class="buttons" bind:this={buttons}>
    <button bind:this={first} class="b main" data-zone="welcome" onclick={pickRomFiles}>{WELCOME.importRoms}</button>
    <button class="b" data-zone="welcome" onclick={pickRomFolder}>{WELCOME.importFolder}</button>
    <button class="b" data-zone="welcome" onclick={openPcWizard}>{WELCOME.addWindows}</button>
    {#if ov?.rom_dir}<button class="b" data-zone="welcome" onclick={refresh}>Rescan</button>{/if}
    {#if ov?.demo_available}<button class="b" class:held={look} data-zone="welcome" aria-disabled={look ? 'true' : undefined} title={look?.label} onclick={runDemo}>{#if look}<LockLabel {look} />{:else}Try the demo{/if}</button>{/if}
  </div>
</section>

<style>
  .empty { position: absolute; inset: 0; z-index: 3; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; padding: calc(var(--sy) + 80 * var(--u)) var(--sx) var(--sy); gap: calc(20 * var(--u)); }
  h1 { font-size: calc(56 * var(--u)); line-height: calc(64 * var(--u)); font-weight: 700; }
  p { margin: 0; max-width: calc(900 * var(--u)); font-size: calc(24 * var(--u)); line-height: calc(32 * var(--u)); color: var(--text-2); overflow-wrap: anywhere; }
  .buttons { display: flex; flex-wrap: wrap; justify-content: center; gap: calc(16 * var(--u)); margin-top: calc(12 * var(--u)); }
  .b { --s: 1; height: calc(72 * var(--u)); padding: 0 calc(36 * var(--u)); border: 0; border-radius: calc(36 * var(--u)); font-size: calc(26 * var(--u)); font-weight: 600; background: color-mix(in srgb, var(--text) 14%, var(--surface-2)); color: var(--text); transform: scale(var(--s)); transition: transform .15s; }
  .b.main { background: var(--accent); color: #090b10; }
  .b.held { display: inline-flex; align-items: center; gap: calc(12 * var(--u)); max-width: calc(600 * var(--u)); background: #131724; color: var(--text-2); outline: 1.5px solid rgba(232, 234, 240, .3); cursor: not-allowed; }
  .b:hover:not(.held) { filter: brightness(1.12); }
  .b:focus-visible, :global(:root[data-input='pad']) .b:focus { --s: 1.04; outline: none; box-shadow: 0 0 0 calc(var(--gap) / var(--s)) var(--bg), 0 0 0 calc((var(--gap) + var(--ring)) / var(--s)) var(--accent); }
</style>
