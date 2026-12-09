<script>
  /** A small name box for "Rename…" on Home (the Library renames inline in its details panel, Home has none). */
  import { onMount } from 'svelte';
  let { game, onsave, oncancel } = $props();
  let name = $state(game.title);
  let input = $state();
  onMount(() => { input?.focus(); input?.select(); });
  function onkeydown(e) {
    if (e.key === 'Escape') { e.preventDefault(); oncancel(); }
    else if (e.key === 'Enter' && e.target === input) { e.preventDefault(); onsave(name); }
  }
</script>

<svelte:window {onkeydown} />

<div class="veil" role="presentation" onmousedown={oncancel}>
  <div class="box" role="dialog" aria-modal="true" aria-label="Rename {game.title}" tabindex="-1" onmousedown={(e) => e.stopPropagation()}>
    <h2>Rename</h2>
    <input bind:this={input} bind:value={name} aria-label="Name in the library" autocomplete="off" spellcheck="false" />
    <p>Leave it empty to use the original name.</p>
    <div class="row">
      <button class="b" onclick={oncancel}>Cancel</button>
      <button class="b main" onclick={() => onsave(name)}>Save</button>
    </div>
  </div>
</div>

<style>
  .veil { --u: var(--home-u, 1px); position: fixed; inset: 0; z-index: 95; display: grid; place-items: center; background: rgba(9, 11, 16, .55); }
  .box { width: calc(640 * var(--u)); max-width: 92vw; display: flex; flex-direction: column; gap: calc(16 * var(--u)); padding: calc(28 * var(--u)); border-radius: calc(20 * var(--u)); background: var(--surface-2); border: 1px solid var(--border); box-shadow: 0 calc(16 * var(--u)) calc(48 * var(--u)) rgba(0, 0, 0, .6); }
  h2 { font-size: calc(32 * var(--u)); }
  input { height: calc(64 * var(--u)); padding: 0 calc(20 * var(--u)); border-radius: calc(16 * var(--u)); border: 1px solid var(--border); background: var(--bg); font-size: calc(24 * var(--u)); user-select: text; }
  input:focus { outline: 2px solid var(--accent); outline-offset: 2px; }
  p { margin: 0; color: var(--text-2); font-size: calc(20 * var(--u)); }
  .row { display: flex; justify-content: flex-end; gap: calc(12 * var(--u)); }
  .b { height: calc(56 * var(--u)); padding: 0 calc(28 * var(--u)); border: 0; border-radius: calc(28 * var(--u)); font-size: calc(22 * var(--u)); font-weight: 600; background: color-mix(in srgb, var(--text) 14%, var(--surface-2)); color: var(--text); }
  .b.main { background: var(--accent); color: #090b10; }
  .b:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
</style>
