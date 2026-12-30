<script>
  import { api } from '../lib/api.js';
  import { backupMade, restoreDone, restoreStopped } from '../lib/backupNotices.svelte.js';
  import { restoringData } from '../lib/dataNotices.svelte.js';
  import { app } from '../lib/store.svelte.js';
  import { toast, confirmDialog } from '../lib/ui.svelte.js';
  import { backupFileName, formatBytes } from '../lib/layout.js';
  import { beforeGame, question, refused } from '../lib/backupText.js';

  let saves = $state(true);
  let covers = $state(false);
  let busy = $state(false);

  /** These errors have several lines to act on (screen spec of BACKUP-SYSTEM-1, 3b and 3c). */
  const LONG_ERROR = 20000;

  async function run(job, errorMs) {
    busy = true;
    try {
      await job();
    } catch (e) {
      const { text, kind } = refused(e);
      toast(text, kind, kind === 'error' ? errorMs : undefined);
    }
    busy = false;
  }

  /** Back up or Restore (`work`): not during a game, which is said before a file window opens. */
  function start(work, job) {
    const no = beforeGame(app, work);
    if (no) toast(no);
    else run(job, LONG_ERROR);
  }

  /** While `call` works no game can be played (REQ-BACKUP-07c). */
  async function working(work, call) {
    app.dataWork = work;
    try {
      return await call();
    } catch (e) {
      app.dataWork = null;
      throw e;
    }
  }

  const backUp = () =>
    start('backup', async () => {
      const dest = await api.pickSavePath('Save a backup', backupFileName(), 'zip', 'Vuretro backup');
      if (!dest) return;
      const s = await working('backup', () => api.createBackup(dest, saves, covers));
      app.dataWork = null;
      if (!backupMade(s)) toast(`Backup saved: ${s.files} files, ${formatBytes(s.bytes)}\n${s.path}`);
    });

  const restore = () =>
    start('restore', async () => {
      const src = await api.pickBackupFile();
      if (!src) return;
      const m = await api.inspectBackup(src);
      const ok = await confirmDialog({
        title: 'Restore this backup?',
        ...question(m, new Date(m.created * 1000).toLocaleString()),
        confirmLabel: 'Restore',
        danger: true,
      });
      if (!ok) return;
      // what waits to be saved is dropped by the restore: the page must not call that saved
      restoringData(true);
      const s = await working('restore', () => api.restoreBackup(src)).catch((e) => {
        restoringData(false);
        restoreStopped(e?.cards_kept);
        throw e;
      });
      // `dataWork` stays until the reload: a game must not start in between
      if (!restoreDone(s)) return void (app.dialog = 'restored');
      toast(`Restored ${s.files} files. Reloading…`);
      setTimeout(() => location.reload(), 900);
    });

  const exportCsv = () =>
    run(async () => {
      const dest = await api.pickSavePath('Export the library', 'vuretro-library.csv', 'csv', 'Spreadsheet (CSV)');
      if (!dest) return;
      const n = await api.exportLibrary(dest);
      toast(`Exported ${n} games to ${dest}`);
    });
</script>

<h2 class="group">Backup and export</h2>
<div class="panel">
  <div class="row">
    <div class="txt">
      <div class="t">Back up</div>
      <div class="d">
        Saves your settings, favorites, collections, controls, cheats and game names in one file. Not in it: games, BIOS files, and the
        saves of Windows, Steam and native games.
      </div>
      <div class="opts">
        <label><input type="checkbox" bind:checked={saves} /> <span>Saves and save states of console games <span class="quiet">(and Dreamcast and PS2 memory cards, if you have any)</span></span></label>
        <label><input type="checkbox" bind:checked={covers} /> Cover pictures <span class="muted">(large; previews can be made again)</span></label>
      </div>
    </div>
    <button class="btn primary" disabled={busy} onclick={backUp}>Back up…</button>
  </div>
  <div class="row">
    <div class="txt">
      <div class="t">Restore</div>
      <div class="d">Bring back a backup, for example on a new computer. A copy of your current state is kept first.</div>
    </div>
    <button class="btn" disabled={busy} onclick={restore}>Restore…</button>
  </div>
  <div class="row">
    <div class="txt">
      <div class="t">Export the game list</div>
      <div class="d">A spreadsheet (CSV) with every game, its system, play time, favorite and collections.{app.overview ? ` ${app.overview.games.length} games.` : ''}</div>
    </div>
    <button class="btn" disabled={busy} onclick={exportCsv}>Export…</button>
  </div>
</div>

<style>
  .group { font: 600 12px var(--font-body); text-transform: uppercase; letter-spacing: .1em; color: var(--muted); margin: 36px 4px 10px; }
  .panel { background: var(--surface); border: 1px solid var(--border); border-radius: 14px; overflow: hidden; }
  .row { display: flex; align-items: center; gap: 18px; padding: 16px 18px; border-bottom: 1px solid var(--border); }
  .row:last-child { border-bottom: 0; }
  .txt { flex: 1; min-width: 0; }
  .t { font-weight: 600; }
  .d { color: var(--muted); font-size: 12px; margin-top: 2px; max-width: 64ch; }
  .opts { display: flex; flex-direction: column; gap: 6px; margin-top: 10px; font-size: 13px; }
  .opts label { display: flex; align-items: center; gap: 8px; cursor: pointer; }
  .muted { color: var(--faint); }
  .quiet { color: var(--muted); }
</style>
