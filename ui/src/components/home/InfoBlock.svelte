<script>
  /**
   * The title block under the shelf and the progress panel at the bottom right (R36-R40). Every text comes from
   * homeInfo.js; nothing is computed here, so a fact is shown once and the empty cases cannot drift from the spec.
   */
  import Icon from '../Icon.svelte';

  /** `info` is the result of homeInfo; `thumb` the newest save state's picture when it is usable (null: none or implausible). */
  /** `title` and `line` default to the game's own; Home passes those of the tile under the frame while the shelf is dragged (UI-39): plain text swap. */
  let { game, info, hasSlots = false, thumb = null, title = game.title, line = info.infoLine } = $props();
  // "Play time 12h 40m": the label and its value are two spans with a space between, so the text reads as one line
  const split = (t) => {
    const m = /^(Play time|Save states) (.+)$/.exec(t ?? '');
    return m ? { label: m[1], value: m[2] } : { label: t, value: null };
  };
  const time = $derived(split(info.playTime));
  const saves = $derived(split(info.saveStates));
</script>

<div class="caption" data-caption>
  <h2 title={title}>{title}</h2>
  <p>{line}</p>
</div>

<div class="panel" class:wide={hasSlots} role="group" aria-label="Progress">
  {#if hasSlots}
    <div class="thumb" role="img" aria-label="Newest save state">
      {#if thumb}<img src={thumb} alt="" draggable="false" />{:else}<Icon name="stack" size={48} />{/if}
    </div>
  {/if}
  <div class="rows">
    {#if info.unavailable}
      <div class="row warn"><Icon name="lock" size={28} /><span><b>Unavailable</b> {info.unavailable}</span></div>
    {/if}
    {#if info.playTime}
      <div class="row" class:dim={!time.value}><Icon name="timer" size={28} /><span>{#if time.value}<span class="l">{time.label}</span> <b>{time.value}</b>{:else}{time.label}{/if}</span></div>
    {/if}
    {#if info.saveStates}
      <div class="row" class:dim={!saves.value}><Icon name="stack" size={28} /><span>{#if saves.value}<span class="l">{saves.label}</span> <b>{saves.value}</b>{:else}{saves.label}{/if}</span></div>
    {/if}
  </div>
</div>

<style>
  .caption { position: absolute; left: var(--sx); top: calc(var(--sy) + var(--cap) * var(--u)); width: calc(100% - 2 * var(--sx) - 584 * var(--u)); z-index: 3; }
  h2 { font-family: var(--font-head); font-size: calc(40 * var(--u)); line-height: calc(48 * var(--u)); font-weight: 700; margin: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: var(--text); }
  p { margin: calc(4 * var(--u)) 0 0; font-size: calc(24 * var(--u)); line-height: calc(32 * var(--u)); font-weight: 500; color: var(--text-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .panel {
    position: absolute; right: var(--sx); bottom: calc(var(--sy) + 56 * var(--u)); width: calc(400 * var(--u)); display: flex; align-items: center; gap: calc(24 * var(--u)); z-index: 3;
    padding: calc(20 * var(--u)) calc(24 * var(--u)); border-radius: calc(20 * var(--u)); background: rgba(15, 18, 26, .86);
    box-shadow: inset 0 0 0 1px var(--border); /* the 1 px border is inside the 196u (V37): a real border would add 2 px */
  }
  .panel.wide { width: calc(560 * var(--u)); }
  .thumb { flex: none; width: calc(208 * var(--u)); height: calc(156 * var(--u)); border-radius: calc(12 * var(--u)); background: #131724; display: grid; place-items: center; overflow: hidden; color: var(--text-2); }
  .thumb img { width: 100%; height: 100%; object-fit: contain; image-rendering: pixelated; }
  .rows { display: flex; flex-direction: column; gap: calc(12 * var(--u)); min-width: 0; flex: 1; }
  .row { display: flex; align-items: center; gap: calc(12 * var(--u)); min-height: calc(36 * var(--u)); font-size: calc(24 * var(--u)); line-height: 1.25; color: var(--text); }
  .row :global(svg) { flex: none; width: calc(28 * var(--u)); height: calc(28 * var(--u)); color: var(--text-2); }
  .row .l { color: var(--text-2); }
  .row b { font-weight: 700; color: var(--text); }
  .row.dim { color: var(--text-2); }
  .row.warn { align-items: flex-start; }
  .row.warn span { min-width: 0; overflow-wrap: anywhere; }
</style>
