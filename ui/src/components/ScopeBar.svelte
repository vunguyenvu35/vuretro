<script>
  import { app } from '../lib/store.svelte.js';
  import Select from './Select.svelte';
  import { scopeOptions } from '../lib/scope.js';

  /**
   * What the screen below is about: every game, or one system. A page that does not serve every system says which ones it
   * does with `offers(system id)`, and gives in `scope` what it shows when the choice is one it leaves out; only a press changes the choice.
   */
  let { hint = '', offers = undefined, scope = undefined } = $props();

  const options = $derived(scopeOptions(app.overview, app.scope, offers));
</script>

<div class="scope">
  <span class="lab">Applies to</span>
  <Select bind:value={() => scope ?? app.scope, (v) => (app.scope = v)} {options} searchable ariaLabel="Settings apply to" minWidth={230} />
  {#if hint}<span class="hint">{hint}</span>{/if}
</div>

<style>
  .scope { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; margin: 4px 0 20px; padding: 10px 14px; background: var(--surface); border: 1px solid var(--border); border-radius: 12px; }
  .lab { color: var(--muted); font-size: 12px; text-transform: uppercase; letter-spacing: .08em; }
  .hint { color: var(--faint); font-size: 12px; }
</style>
