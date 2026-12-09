<script>
  /** The Play button and the round "..." beside it (R31-R34, R75, R76); both act on the game the focus is on. */
  import Icon from '../Icon.svelte';
  let { game, action, open = false, onplay, onmore, play = $bindable(), more = $bindable() } = $props();
</script>

<div class="actions" data-actions>
  <button bind:this={play} class="play" class:starting={action.label === 'Starting…'} class:blocked={!!action.reason} data-zone="actions" data-play disabled={action.disabled} onclick={onplay}>
    {#if action.reason}<Icon name="lock" size={28} />{/if}{action.label}
  </button>
  <button bind:this={more} class="more" data-zone="actions" data-more aria-label={`More actions for ${game.title}`} aria-haspopup="menu" aria-expanded={open} onclick={onmore}>
    <svg viewBox="0 0 28 28" aria-hidden="true" focusable="false"><circle cx="6" cy="14" r="2.4" /><circle cx="14" cy="14" r="2.4" /><circle cx="22" cy="14" r="2.4" /></svg>
  </button>
</div>

<style>
  .actions { position: absolute; left: var(--sx); bottom: calc(var(--sy) + 56 * var(--u)); height: calc(72 * var(--u)); display: flex; align-items: center; gap: calc(16 * var(--u)); z-index: 4; }
  button { height: calc(72 * var(--u)); border: 0; transition: transform .15s; }
  .play {
    --s: 1; min-width: calc(280 * var(--u)); padding: 0 calc(40 * var(--u)); border-radius: calc(36 * var(--u)); background: var(--accent); color: #090b10;
    font-size: calc(28 * var(--u)); font-weight: 700; line-height: 1; display: inline-flex; align-items: center; justify-content: center; gap: calc(12 * var(--u)); transform: scale(var(--s));
  }
  .play:hover:not(:disabled) { filter: brightness(1.08); }
  .play:active:not(:disabled) { transform: scale(.97); filter: brightness(.9); }
  .play:focus-visible, :global(:root[data-input='pad']) .play:focus { --s: 1.04; outline: none; box-shadow: 0 0 0 calc(var(--gap) / var(--s)) var(--bg), 0 0 0 calc((var(--gap) + var(--ring)) / var(--s)) var(--accent); }
  .play:disabled { cursor: not-allowed; }
  .play.blocked { background: #131724; color: var(--text-2); outline: 1.5px solid rgba(232, 234, 240, .3); }
  .play.starting { background: color-mix(in srgb, var(--accent) 42%, #131724); color: var(--text); }
  .play :global(svg) { width: calc(28 * var(--u)); height: calc(28 * var(--u)); }
  .more { width: calc(72 * var(--u)); border-radius: 50%; background: color-mix(in srgb, var(--text) 14%, var(--surface-2)); color: var(--text); display: grid; place-items: center; padding: 0; }
  .more:hover { background: color-mix(in srgb, var(--text) 24%, var(--surface-2)); }
  .more:active { transform: scale(.94); }
  .more svg { width: calc(28 * var(--u)); height: calc(28 * var(--u)); fill: currentColor; }
  .more[aria-expanded='true'] { box-shadow: inset 0 0 0 calc(3 * var(--u)) var(--accent); }
  .more:focus-visible, :global(:root[data-input='pad']) .more:focus { outline: none; box-shadow: 0 0 0 var(--gap) var(--bg), 0 0 0 calc(var(--gap) + var(--ring)) var(--accent); }
</style>
