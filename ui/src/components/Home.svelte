<script>
  import { app } from '../lib/store.svelte.js';
  import { onMount } from 'svelte';

  // Step 4 of UI-09 W3: the shell only. This placeholder is what mounts in the new `home` view; the shelf, the
  // hero, the info block and the real top bar replace it in step 5. It keeps the one way out that must exist now:
  // the "‹ Library" button (R4), first in the tab order and focused so Enter and the pad's A leave Home.
  let back = $state();
  onMount(() => back?.focus({ preventScroll: true }));
</script>

<section class="home" aria-label="Home screen">
  <header>
    <button bind:this={back} class="back" onclick={() => (app.view = 'library')}>‹ Library</button>
  </header>
</section>

<style>
  .home { flex: 1; min-width: 0; min-height: 0; background: var(--bg); display: flex; flex-direction: column; }
  header { height: var(--strip); display: flex; align-items: center; padding: 0 24px; }
  .back { height: 40px; padding: 0 16px; border-radius: 20px; border: 1px solid var(--border); background: var(--surface-2); color: var(--text); }
  .back:focus-visible { outline: 3px solid var(--accent); outline-offset: 2px; }
</style>
