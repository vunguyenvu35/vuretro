<script>
  import { api } from '../lib/api.js';
  import { toast, confirmDialog } from '../lib/ui.svelte.js';
  import { formatBytes } from '../lib/layout.js';
  import { leftoverCopy } from '../lib/removal.js';
  import { steam, removeSteam } from '../lib/steam.svelte.js';
  import { storageLabel } from '../lib/steam.js';

  const GROUPS = {
    games: 'Windows games',
    leftover: 'Left behind by a removed game',
    engines: 'Engines (Wine)',
    cleanable: 'Can be cleaned',
    steam: 'Steam',
    roms: 'Games by system',
    cores: 'Cores',
    saves: 'Saves',
    other: 'Other',
  };

  /** A line under the title of a group, where the title alone does not say enough. */
  const HINTS = {
    leftover: 'These games are no longer in the library. Their files, their Windows and their saves are still here.',
    steam: 'Steam for Windows and the games it installed. To remove one game, use “Uninstall in Steam…” in the game’s menu.',
  };

  let report = $state(null);
  let busy = $state(false);

  async function load() {
    busy = true;
    try {
      report = await api.storageReport();
    } catch (e) {
      toast(String(e), 'error');
    }
    busy = false;
  }
  load();

  const grouped = $derived(
    Object.entries(GROUPS)
      .map(([key, title]) => {
        const items = (report?.items ?? []).filter((i) => i.group === key);
        return { key, title, items, bytes: items.reduce((n, i) => n + i.bytes, 0) };
      })
      .filter((g) => g.items.length)
      .sort((a, b) => b.bytes - a.bytes),
  );

  async function clean(item) {
    const ok = await confirmDialog(
      item.group === 'leftover'
        ? leftoverCopy(item, formatBytes)
        : {
            title: `Clean “${item.label}”?`,
            message: [
              `• Gives back about ${formatBytes(item.bytes)}.`,
              '• Nothing of yours is lost: the app makes it again when a game needs it, which takes a moment.',
              '• Close any game that is running first.',
            ].join('\n'),
            confirmLabel: 'Clean',
          },
    );
    if (!ok) return;
    busy = true;
    try {
      const freed = await api.cleanStorage(item.clean);
      toast(`Gave back ${formatBytes(freed)}.`);
    } catch (e) {
      toast(String(e), 'error');
    }
    await load();
  }

  // STEAM-1: Steam is removed with its own use case (closed first, its games with it), never by the generic clean
  async function removeSteamNow(item) {
    if (await removeSteam(item.bytes)) await load();
  }
</script>

<h2 class="group">Disk space</h2>
<div class="panel">
  <div class="row head">
    <div class="txt">
      <div class="t">{report ? formatBytes(report.total) : 'Measuring…'} <span class="muted">in the Vuretro data folder</span></div>
      <div class="d">
        To free room for a game, remove it from the library (its Windows, files and saves go with it). Engines and other
        things that are made again can be cleaned here. Copies that share their files on a Mac's disk are counted in
        full, so the sum can be more than the disk gives back.
      </div>
    </div>
    <button class="btn" disabled={busy} onclick={load}>{busy ? 'Measuring…' : 'Measure again'}</button>
  </div>
  {#each grouped as g (g.key)}
    <div class="gh"><span>{g.title}</span><span class="mono">{formatBytes(g.bytes)}</span></div>
    {#if HINTS[g.key]}<div class="gd">{HINTS[g.key]}</div>{/if}
    {#each g.items as item (item.group + item.label)}
      {@const label = item.group === 'steam' ? storageLabel(steam.status?.games ?? 0) : item.label}
      <div class="row item">
        <div class="txt">
          <div class="t small" class:cut={g.key !== 'cleanable'} title={label}>{label}</div>
          <div class="bar"><i style="width:{report.total > 0 ? Math.min(100, Math.max(2, (item.bytes / report.total) * 100)) : 0}%"></i></div>
        </div>
        <span class="mono size">{formatBytes(item.bytes)}</span>
        {#if item.group === 'steam'}
          <button class="btn" disabled={busy || steam.removing} onclick={() => removeSteamNow(item)}>{steam.removing ? 'Removing…' : 'Remove Steam…'}</button>
        {:else if item.clean}
          <button class="btn" disabled={busy} onclick={() => clean(item)}>Clean</button>
        {/if}
      </div>
    {/each}
  {/each}
</div>

<style>
  .group { font: 600 12px var(--font-body); text-transform: uppercase; letter-spacing: .1em; color: var(--muted); margin: 36px 4px 10px; }
  .panel { background: var(--surface); border: 1px solid var(--border); border-radius: 14px; overflow: hidden; }
  .row { display: flex; align-items: center; gap: 18px; padding: 12px 18px; border-bottom: 1px solid var(--border); }
  .row.head { padding: 16px 18px; }
  .row:last-child { border-bottom: 0; }
  .txt { flex: 1; min-width: 0; }
  .t { font-weight: 600; }
  .t.small { font-weight: 500; font-size: 13px; }
  /* names of folders and systems; the fixed labels of "Can be cleaned" say why cleaning is safe, so they wrap */
  .t.small.cut { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .d { color: var(--muted); font-size: 12px; margin-top: 2px; max-width: 64ch; }
  .muted { color: var(--faint); font-weight: 400; }
  .gh { display: flex; justify-content: space-between; padding: 8px 18px; background: var(--surface-2, rgba(255,255,255,.03)); color: var(--muted); font: 600 11px var(--font-body); text-transform: uppercase; letter-spacing: .08em; border-bottom: 1px solid var(--border); }
  .gd { padding: 8px 18px; color: var(--muted); font-size: 12px; border-bottom: 1px solid var(--border); }
  .bar { height: 4px; border-radius: 2px; background: var(--border); margin-top: 6px; overflow: hidden; }
  .bar i { display: block; height: 100%; background: var(--accent, #6aa0ff); }
  .size { min-width: 72px; text-align: right; font-size: 12px; color: var(--muted); }
</style>
