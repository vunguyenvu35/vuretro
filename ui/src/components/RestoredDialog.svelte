<script>
  // BACKUP-SYSTEM-1, VBK-16: the page could not keep these over its reload, so they are read before it; Close reloads
  import Modal from './Modal.svelte';

  let { cards, onclose } = $props();
</script>

<Modal title={cards[0].title} {onclose}>
  {#each cards as c, i (c.key)}
    <section>
      {#if i}<h3>{c.title}</h3>{/if}
      <p>{c.body}</p>
      <span class="label">{c.label}</span>
      <span class="names">{c.path}</span>
    </section>
  {/each}
</Modal>

<style>
  section { width: 100%; text-align: left; font-size: 13px; line-height: 19px; overflow-wrap: anywhere; }
  h3 { margin: 0 0 6px; font-size: 14px; }
  p { margin: 0 0 8px; color: var(--text-2); }
  .label { display: block; color: var(--muted); font-size: 12px; }
  .names { display: block; white-space: pre-wrap; font-family: var(--font-mono); font-size: 12px; user-select: text; -webkit-user-select: text; }
</style>
