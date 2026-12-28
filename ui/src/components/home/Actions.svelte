<script>
  /** The Play button and the round "..." beside it (R31-R34, R75, R76); both act on the game the focus is on. */
  import Icon from '../Icon.svelte';
  // `pill`: what it says instead while a game is open or starting (homePill); it stays focusable then, so the pad never loses it
  let { game, action, pill = null, open = false, onplay, onmore, play = $bindable(), more = $bindable() } = $props();
</script>

<div class="actions" data-actions>
  <button
    bind:this={play} class={['play', pill?.kind]} class:blocked={pill ? pill.kind === 'locked' : !!action.reason} data-zone="actions" data-play
    disabled={!pill && action.disabled} aria-disabled={pill && pill.kind !== 'stop' ? 'true' : undefined} aria-label={pill?.name} onclick={onplay}
  >
    {#if pill}
      {#if pill.kind === 'locked'}<Icon name="lock" size={28} />{:else if pill.kind === 'stop'}<i class="square" aria-hidden="true"></i>{/if}<span class="words">{pill.words[0]}<span class="title">{pill.words[1]}</span>{pill.words[2]}</span>
    {:else}
      {#if action.reason}<Icon name="lock" size={28} />{/if}{action.label}
    {/if}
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
  .play:hover:not(:disabled, [aria-disabled]) { filter: brightness(1.08); }
  .play:active:not(:disabled, [aria-disabled]) { transform: scale(.97); filter: brightness(.9); }
  .play:focus-visible, :global(:root[data-input='pad']) .play:focus { --s: 1.04; outline: none; box-shadow: 0 0 0 calc(var(--gap) / var(--s)) var(--bg), 0 0 0 calc((var(--gap) + var(--ring)) / var(--s)) var(--accent); }
  .play:disabled, .play[aria-disabled] { cursor: not-allowed; }
  .play.blocked { background: #131724; color: var(--text-2); outline: 1.5px solid rgba(232, 234, 240, .3); }
  .play.starting { background: color-mix(in srgb, var(--accent) 42%, #131724); color: var(--text); }
  .play.stop { background: #131724; color: var(--text); outline: 2px solid var(--bad); outline-offset: -2px; }
  .play.stop:focus-visible, :global(:root[data-input='pad']) .play.stop:focus { outline: 2px solid var(--bad); outline-offset: -2px; }
  .square { flex: none; width: calc(20 * var(--u)); height: calc(20 * var(--u)); border-radius: calc(4 * var(--u)); background: var(--bad); }
  .stop, .locked, .starting { max-width: min(calc(600 * var(--u)), calc(var(--home-slot, 100vw) - 88 * var(--u))); } /* and "..." stays left of the progress panel */
  .words { min-width: 0; display: flex; white-space: pre; line-height: 1.3; }
  .title { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .play :global(svg) { flex: none; }
  .play :global(svg) { width: calc(28 * var(--u)); height: calc(28 * var(--u)); }
  .more { width: calc(72 * var(--u)); border-radius: 50%; background: color-mix(in srgb, var(--text) 14%, var(--surface-2)); color: var(--text); display: grid; place-items: center; padding: 0; }
  .more:hover { background: color-mix(in srgb, var(--text) 24%, var(--surface-2)); }
  .more:active { transform: scale(.94); }
  .more svg { width: calc(28 * var(--u)); height: calc(28 * var(--u)); fill: currentColor; }
  .more[aria-expanded='true'] { box-shadow: inset 0 0 0 calc(3 * var(--u)) var(--accent); }
  .more:focus-visible, :global(:root[data-input='pad']) .more:focus { outline: none; box-shadow: 0 0 0 var(--gap) var(--bg), 0 0 0 calc(var(--gap) + var(--ring)) var(--accent); }
</style>
