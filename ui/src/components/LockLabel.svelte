<script>
  // PLAY-LOCK-01: the words of a Play button that cannot start a game now (playLook), with the shape that goes with them.
  import Icon from './Icon.svelte';
  let { look } = $props();
</script>

{#if look.icon === 'lock'}<Icon name="lock" size={14} />{:else if look.icon === 'dot'}<i class="dot" aria-hidden="true"></i>{/if}<span class="t">{look.label}</span>

<style>
  .dot { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--accent); }
  .t { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
