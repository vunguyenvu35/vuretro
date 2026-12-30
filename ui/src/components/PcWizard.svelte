<script>
  // The wizard that installs a Windows game from its installer (the steps of docs/09-user-guide/PC-INSTALL.md),
  // and, in `settings` mode, the one screen that changes the choices of a game already in the
  // library. The rules of the steps are in lib/pcwizard.js.
  import { onMount, tick } from 'svelte';
  import { app, refresh, play, closePcWizard } from '../lib/store.svelte.js';
  import { toast, confirmDialog } from '../lib/ui.svelte.js';
  import { api } from '../lib/api.js';
  import { lockNote } from '../lib/playLock.js';
  import Select from './Select.svelte';
  import {
    newWizard, stepsOf, STEP_TITLES, nextStep, prevStep, canGoNext, canGoBack,
    profileFrom, applyProfile, mergeProfile, installerText, installWaitText, sizeValid, SIZE_MIN, SIZE_MAX, normalizeOptions,
  } from '../lib/pcwizard.js';
  import {
    newArchive, archiveReducer, isBusy, cancelAction, workingView, resultView, tightView, nextLabel, issueText,
    archiveInstall, summaryLine, routeFor, infoNote,
  } from '../lib/pcarchive.js';

  const cfg = app.pcWizard;
  const first = newWizard({ agreed: !!app.overview?.pc_install_agreed });
  first.mode = cfg.mode;
  if (cfg.mode === 'settings') first.step = 'advanced';
  let w = $state(first);
  // every list is there from the first moment (and when an older backend sends fewer of them)
  let options = $state(normalizeOptions(null));
  let engines = $state([]);
  let kept = $state(null); // what was kept for the game, in settings mode
  let saving = $state(false);
  let unlisten = null;
  let unlistenArchive = null;
  // the archive path (WIZ-ARCHIVE): the state of the unpack, one reducer (lib/pcarchive.js)
  let arc = $state(newArchive());
  const dispatch = (ev) => (arc = archiveReducer(arc, ev));
  const archives = $derived(options.archive_formats.length > 0);
  const busy = $derived(isBusy(arc));
  const card = $derived(workingView(arc));
  const found = $derived(resultView(arc));
  const tight = $derived(tightView(arc));
  const failure = $derived(arc.phase === 'failed' ? issueText(arc.issue, { format: arc.format }) : null);
  const note = $derived(infoNote(arc));
  let cardEl = $state();
  let cancelBtn = $state();
  let nextBtn = $state();
  let fileBtn = $state();
  let logEl = $state();
  let startedAt = $state(0);
  let now = $state(0);
  const elapsed = $derived(Math.max(0, Math.floor((now - startedAt) / 1000)));
  const clock = $derived(`${Math.floor(elapsed / 60)}:${String(elapsed % 60).padStart(2, '0')}`);
  const lastLine = $derived(w.log.length ? w.log[w.log.length - 1] : '');

  // a clock while the installer runs: the person sees that it is going on
  $effect(() => {
    if (!w.running && !busy) return;
    startedAt = now = Date.now();
    const t = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(t);
  });
  // the log shows its end
  $effect(() => {
    w.log.length;
    logEl?.scrollTo({ top: logEl.scrollHeight });
  });

  // where the focus goes when the archive stage changes (screen-spec 5)
  $effect(() => {
    const phase = arc.phase;
    if (w.step !== 'requirements') return;
    tick().then(() => {
      if (phase === 'listing' || phase === 'unpacking') cancelBtn?.focus();
      else if (phase === 'stopping') cardEl?.focus(); // the footer is off while the stop runs (R9)
      else if (phase === 'placed') nextBtn?.focus();
      else if (phase === 'failed' || phase === 'cancelled' || phase === 'declined') fileBtn?.focus();
    });
  });

  const steps = $derived(stepsOf(w));
  const gate = $derived(canGoNext(w));

  onMount(() => {
    (async () => {
      options = normalizeOptions(await api.pcOptions().catch(() => null));
      engines = await api.pcEngines().catch(() => []);
      if (cfg.mode === 'settings') {
        kept = await api.pcProfile(cfg.game.path);
        applyProfile(w, kept ?? { name: cfg.game.title }, options.sizes);
        w.name = kept?.name || cfg.game.title;
      }
    })().catch((e) => toast(String(e), 'error'));
    api.onPcInstallLog((line) => (w.log = [...w.log.slice(-200), line])).then((u) => (unlisten = u));
    api.onPcArchiveProgress((p) => dispatch({ type: 'progress', p })).then((u) => (unlistenArchive = u));
    return () => {
      unlisten?.();
      unlistenArchive?.();
    };
  });

  const windowsOptions = $derived([{ value: '', label: 'Automatic (Wine’s own)' }, ...options.windows.map(([v, l]) => ({ value: v, label: l }))]);
  const windowOptions = $derived([
    { value: '', label: 'Automatic (from what the game uses)' },
    ...options.window_modes.map((v) => ({ value: v, label: { frame: 'A window of its own (cnc-ddraw)', desktop: 'A virtual desktop', zoom: 'A window as big as the screen' }[v] ?? v })),
  ]);
  const rendererOptions = $derived([
    { value: '', label: 'Automatic' },
    ...options.renderers.map((v) => ({ value: v, label: { wined3d: 'Wine’s own (Direct3D up to 9)', dxvk: 'DXVK (Direct3D 10 and 11)', dxvk9: 'DXVK (Direct3D 9, like Need for Speed)', dxmt: 'DXMT (Direct3D 10 and 11 over Metal, Apple chips)', d3dmetal: 'D3DMetal (Apple’s Game Porting Toolkit, Apple chips)' }[v] ?? v })),
  ]);
  const sizeOptions = $derived([
    { value: '', label: 'Automatic (the game’s own)' },
    ...options.sizes.map((v) => ({ value: v, label: v.replace('x', ' × ') })),
    { value: 'custom', label: 'Custom…' },
  ]);
  const scalingOptions = $derived([
    { value: '', label: 'Automatic (plain, as before)' },
    ...options.scalings.map((v) => ({ value: v, label: { smooth: 'Smooth (scales the picture, OpenGL)', basic: 'Basic (plain, GDI)' }[v] ?? v })),
  ]);
  const sizeOk = $derived(sizeValid(w));
  const engineOptions = $derived([{ value: '', label: 'The one the app fetches' }, ...engines.filter((e) => e.id !== 'default').map((e) => (e.builtin
    // an engine the app manages is fetched when a game first uses it
    ? { value: e.id, label: e.name + (e.path ? '' : ' (downloaded on first use)') }
    : { value: e.id, label: e.id + (e.path ? '' : ' (not found)') }))]);

  /** `C:\Games\G\game.exe` → the name of the file, and the folder it is in */
  const fileName = (p) => p.split('\\').pop();
  const folderOf = (p) => p.split('\\').slice(0, -1).join('\\');

  async function browseProgram() {
    try {
      const start = await api.pcFolderPath(cfg.game.path, 'c-drive');
      const file = await api.pickProgramFile(start);
      if (!file) return;
      w.program = await api.pcProgramFromFile(cfg.game.path, file);
    } catch (e) {
      toast(String(e), 'error');
    }
  }

  function toggleDep(id) {
    w.dependencies = w.dependencies.includes(id) ? w.dependencies.filter((d) => d !== id) : [...w.dependencies, id];
  }

  async function chooseInstaller() {
    try {
      const file = await api.pickInstaller(options.archive_formats);
      if (!file) return;
      await releaseArchive();
      if (routeFor(file, options.archive_formats) === 'archive') return takeArchive(file);
      w.installer = await api.inspectPcInstaller(file);
      w.preinstalled = !!w.installer.preinstalled; // the guess of the app; the person can change it
      if (!w.name.trim()) w.name = w.installer.name;
    } catch (e) {
      toast(String(e), 'error');
    }
  }

  /** Look inside the archive, unpack it, and keep what it holds (REQ-WIZA-10..13). Every reply is
   *  checked against the pick it answers: a file chosen since, or a cancel, makes it stale. */
  async function takeArchive(file) {
    w.installer = null;
    w.archive = null;
    dispatch({ type: 'pick', file });
    const seq = arc.seq;
    try {
      const plan = await api.inspectPcArchive(file);
      dispatch({ type: 'planned', plan, seq });
      if (arc.seq !== seq || arc.phase !== 'unpacking') return;
      const outcome = await api.unpackPcArchive(file, plan.name);
      dispatch({ type: 'outcome', outcome, seq });
      if (arc.orphan) api.discardPcArchive(arc.orphan).catch(() => {});
      const a = archiveInstall(arc);
      if (a) {
        w.installer = a.installer;
        w.archive = { job: a.job, pick: a.pick, plan: arc.plan };
        w.preinstalled = !!a.installer.preinstalled;
        w.longWait = a.longWait;
        if (!w.name.trim()) w.name = a.name;
      }
    } catch (e) {
      dispatch({ type: 'failed', issue: e, seq });
    }
  }

  /** Remove the staging of an unpacked archive that will not be installed (idempotent). */
  async function releaseArchive() {
    const job = w.archive?.job;
    w.archive = null;
    w.installer = job ? null : w.installer;
    dispatch({ type: 'reset' });
    if (job) await api.discardPcArchive(job).catch(() => {});
  }

  async function cancelUnpack() {
    const action = cancelAction(arc);
    if (action === 'none') return;
    if (action === 'confirm') {
      const stop = await confirmDialog({
        title: 'Stop unpacking?',
        message: 'The files unpacked so far are deleted. Your library does not change and the archive stays where it is.',
        cancelLabel: 'Keep unpacking',
        confirmLabel: 'Stop and delete',
      });
      if (!stop || arc.phase !== 'unpacking') return;
    }
    const wasUnpacking = arc.phase === 'unpacking';
    dispatch({ type: 'cancel' });
    if (wasUnpacking) api.cancelPcArchive().catch(() => {});
  }

  async function addEngine() {
    try {
      const folder = await api.pickFolder('Choose the folder of an engine (a Wine build)');
      if (!folder) return;
      const e = await api.addPcEngine(folder);
      engines = await api.pcEngines();
      w.engine = e.id;
    } catch (e) {
      toast(String(e), 'error');
    }
  }

  let importing = $state(false);
  let gptkTried = false;
  // choosing D3DMetal looks for the toolkit first: the person is asked only if it is not found
  $effect(() => {
    if (w.renderer !== 'd3dmetal' || gptkTried) return;
    gptkTried = true;
    importing = true;
    api.autoImportGptk()
      .then((done) => done && toast(done))
      .catch((e) => toast(String(e), 'error'))
      .finally(() => (importing = false));
  });
  // D3DMetal is Apple's: the person gives their own copy (a .dmg, or its folder once opened)
  async function importGptk(folder) {
    try {
      const source = folder
        ? await api.pickFolder('Choose the folder of the Game Porting Toolkit')
        : await api.pickFile('Choose the Game Porting Toolkit (.dmg)', ['dmg']);
      if (!source) return;
      importing = true;
      toast(await api.importGptk(source));
    } catch (e) {
      toast(String(e), 'error');
    } finally {
      importing = false;
    }
  }

  async function removeEngine() {
    try {
      await api.removePcEngine(w.engine);
      w.engine = '';
      engines = await api.pcEngines();
    } catch (e) {
      toast(String(e), 'error');
    }
  }

  async function install() {
    w.running = true;
    w.error = '';
    w.archiveError = null;
    w.log = [];
    try {
      w.result = w.archive
        ? await api.installPcArchive(w.archive.job, w.archive.pick, profileFrom(w))
        : await api.installPcGame(w.installer.file, profileFrom(w));
      await refresh();
    } catch (e) {
      // an archive failure is an object ({kind}): read it with issueText, never String(e)
      if (w.archive) {
        // R6: an archive failure is the notice block of every failure of this feature
        w.archiveError = issueText(e, { format: arc.format });
        w.error = w.archiveError.title;
      } else {
        w.error = String(e);
      }
      // the unpacked files are removed when an install ends, so the archive must be chosen again
      if (w.archive) {
        w.archive = null;
        w.installer = null;
        dispatch({ type: 'reset' });
      }
    } finally {
      w.running = false;
    }
  }

  async function go() {
    if (!gate.ok) return;
    if (w.step === 'agreement') await api.setPcInstallAgreed(true);
    const to = nextStep(w);
    if (to === null) return;
    w.step = to;
    if (to === 'install') install();
  }

  function back() {
    const to = w.archiveError ? 'requirements' : prevStep(w); // after an archive install failure: the idle Requirements step
    if (to && canGoBack(w)) {
      w.step = to;
      w.error = '';
      w.archiveError = null;
    }
  }

  async function cancel() {
    if (busy) return cancelUnpack();
    if (w.running) await api.cancelPcInstall(w.name);
    else await releaseArchive();
    closePcWizard();
  }

  async function saveSettings() {
    saving = true;
    try {
      await api.setPcProfile(cfg.game.path, mergeProfile(kept, w));
      toast('Saved: it takes effect the next time the game starts');
      closePcWizard();
    } catch (e) {
      toast(String(e), 'error');
    } finally {
      saving = false;
    }
  }

  async function chooseProgram(p) {
    try {
      const profile = { ...w.result.profile, program: p };
      await api.setPcProfile(w.result.entry, profile);
      w.result = { ...w.result, program: p, profile };
    } catch (e) {
      toast(String(e), 'error');
    }
  }

  const locked = $derived(w.result ? lockNote(app, w.result.entry) : null); // PLAY-LOCK-01: another game is open or starting
  async function playNow() {
    await refresh();
    const g = app.overview?.games.find((x) => x.path === w.result.entry);
    closePcWizard();
    if (g) play(g);
  }

  function onkeydown(e) {
    if (e.key === 'Escape' && !e.defaultPrevented && !w.running) {
      e.preventDefault();
      cancel(); // while an archive is worked on this asks first from 2 GB (cancelUnpack)
    }
  }

  
  const archiveSummary = $derived(w.archive ? summaryLine({ plan: w.archive.plan, file: '' }) : null);
  const size = (n) => (n > 1e9 ? (n / 1e9).toFixed(1) + ' GB' : (n / 1e6).toFixed(0) + ' MB');
</script>

<svelte:window {onkeydown} />

<div class="scrim" role="presentation">
  <div class="wizard" role="dialog" aria-modal="true" aria-label={cfg.mode === 'settings' ? 'Settings of the game' : 'Add a Windows game'}>
    <nav aria-label="Steps">
      <h2>{cfg.mode === 'settings' ? 'Game settings' : 'Add a Windows game'}</h2>
      <ol>
        {#each steps as s (s)}
          <li class:now={s === w.step} class:done={steps.indexOf(s) < steps.indexOf(w.step)}><span class="dot"></span>{STEP_TITLES[s]}</li>
        {/each}
      </ol>
    </nav>

    <section class="panel">
      <h3>{STEP_TITLES[w.step]}{cfg.mode === 'settings' ? ` · ${cfg.game.title}` : ''}</h3>

      <div class="content">
        {#if w.step === 'intro'}
          <p>You are about to add a Windows game from its installer. vuretro makes a Windows of its own for the game, runs the installer in it, and sets the game up.</p>
          <p class="muted">Use a game you own. If a game checks for its original disc, it is told to you at the end: vuretro does not work around that.</p>
        {:else if w.step === 'agreement'}
          <p><strong>Running an installer is running a program from outside.</strong> Wine is not a sandbox: a game’s own Windows keeps its settings apart, but a program can still do harm. Install only games from sources you trust.</p>
          <p class="muted">By default the game cannot see your files: it has no <code>Z:</code> drive and its Documents folder is its own. You can change that in the advanced settings.</p>
          <label class="check"><input type="checkbox" bind:checked={w.accepted} /><span>I understand the risk and want to go on</span></label>
        {:else if w.step === 'advanced'}
          <div class="form">
            {#if cfg.mode === 'settings'}
              <div class="program">
                <span class="plabel">Program that Play starts</span>
                <div class="pfield">
                  {#if w.program}
                    <span class="pname" title={w.program}>{fileName(w.program)}</span>
                    <span class="pdir" title={w.program}>{folderOf(w.program)}</span>
                    {#if w.program !== (kept?.program ?? '')}
                      <button class="btn" type="button" onclick={() => (w.program = kept?.program ?? '')} aria-label="Back to the program Play starts now">Reset</button>
                    {/if}
                  {:else}
                    <span class="pdir grow">Not recorded: Play starts the program it finds</span>
                  {/if}
                  <button class="btn" type="button" onclick={browseProgram}>Browse…</button>
                </div>
              </div>
            {/if}
            <div class="two">
              <label>Windows version<Select bind:value={w.windows} options={windowsOptions} ariaLabel="Windows version" /></label>
              <label>Window<Select bind:value={w.window} options={windowOptions} ariaLabel="Window" /></label>
            </div>
            <div class="two">
              <label>Direct3D<Select bind:value={w.renderer} options={rendererOptions} ariaLabel="Direct3D renderer" /></label>
              <label>Engine (Wine)
                <span class="row">
                  <Select bind:value={w.engine} options={engineOptions} ariaLabel="Engine" />
                  <button class="btn" type="button" onclick={addEngine}>Add…</button>
                  {#if w.engine && !engines.find((e) => e.id === w.engine)?.builtin}<button class="btn" type="button" onclick={removeEngine}>Remove</button>{/if}
                </span>
              </label>
            </div>
            {#if w.renderer === 'd3dmetal'}
              <div class="card">
                <span class="muted small">D3DMetal is Apple’s and is not shipped with the app: import your own copy of the Game Porting Toolkit. It only runs on a Mac with an Apple chip.</span>
                <span class="row">
                  <button class="btn" type="button" disabled={importing} onclick={() => importGptk(false)}>{importing ? 'Importing…' : 'Import the .dmg…'}</button>
                  <button class="btn" type="button" disabled={importing} onclick={() => importGptk(true)}>or a folder…</button>
                </span>
              </div>
            {/if}
            <fieldset>
              <legend>Window size</legend>
              <div class="group">
              <div class="two">
                <label>Size
                  <Select bind:value={w.size} options={sizeOptions} ariaLabel="Window size" />
                </label>
                <label>Scaling
                  <Select bind:value={w.scaling} options={scalingOptions} ariaLabel="Scaling" />
                </label>
              </div>
              {#if w.size === 'custom'}
                <div class="sizebox">
                  <input type="number" inputmode="numeric" min={SIZE_MIN} max={SIZE_MAX} bind:value={w.sizeW} aria-label="Width" class:bad={!sizeOk} />
                  <span>×</span>
                  <input type="number" inputmode="numeric" min={SIZE_MIN} max={SIZE_MAX} bind:value={w.sizeH} aria-label="Height" class:bad={!sizeOk} />
                  <span class="muted small">pixels, {SIZE_MIN} to {SIZE_MAX}</span>
                </div>
              {/if}
              <label class="check"><input type="checkbox" bind:checked={w.keepAspect} /><span>Keep the proportions of the picture (black bars where they differ)</span></label>
              <p class="muted small">Forces the size of the window of games that open in a window of their own or on a virtual desktop. The picture is scaled to it only with Smooth scaling; the other choices keep it at the size of the game. It takes effect the next time the game starts.</p>
              </div>
            </fieldset>
            <fieldset>
              <legend>Libraries the game needs</legend>
              <div class="group">
              <div class="deps">
                {#each options.dependencies as [id, label] (id)}
                  <label class="check"><input type="checkbox" checked={w.dependencies.includes(id)} onchange={() => toggleDep(id)} /><span>{label}</span></label>
                {/each}
              </div>
              </div>
            </fieldset>
            {#if cfg.mode === 'install'}
              <label class="check"><input type="checkbox" bind:checked={w.hostAccess} /><span>Let the game see my files (less safe)</span></label>
            {/if}
          </div>
        {:else if w.step === 'requirements'}
          {#if archives}
            <p>Choose the game’s installer (a <code>setup.exe</code> or a <code>.msi</code>, with the files that come beside it), its disc image (an <code>.iso</code>), or an archive (a <code>.zip</code>, <code>.7z</code> or <code>.rar</code>). vuretro unpacks an archive first and sets up what is inside. A big game needs free disk space of about its unpacked size.</p>
          {:else}
            <p>You need the installer of the game (a <code>setup.exe</code> or a <code>.msi</code>, with the files that come beside it) or its disc image (an <code>.iso</code>). A game that comes as a <code>.zip</code>, <code>.7z</code> or <code>.rar</code> is added with Add games in the library instead.</p>
          {/if}
          {#if failure}
            <div class="notice error" role="alert">
              <strong>⚠ {failure.title}</strong>
              {#if failure.body}<span>{failure.body}</span>{/if}
              {#if failure.hint}<span>{failure.hint}</span>{/if}
            </div>
          {:else if note}
            <div class="notice info" role="status">{note}</div>
          {/if}
          {#if card}
            <div class="card working-card" role="status" aria-live="polite" tabindex="-1" bind:this={cardEl}>
              <div class="wrow">
                <span class="spinner" aria-hidden="true"></span>
                <div class="wtext">
                  <div class="wline1">
                    {#if card.stopping}<span>{card.title}</span>{:else if card.listing}<span class="wname">{card.title}</span>{:else}<span class="wlead">Unpacking <strong class="wname" title={card.file}>{card.file}</strong>…</span>{/if}
                    <span class="muted">{clock}</span>
                  </div>
                  {#if card.bytes}<div class="muted small">{card.bytes}</div>{/if}
                </div>
              </div>
              {#if card.fraction !== null}
                <div class="bar" aria-hidden="true"><div class="fill" style:width="{card.fraction * 100}%"></div></div>
              {/if}
              {#if card.assumed}<div class="muted small">{card.assumed}</div>{/if}
              {#if card.moved}<div class="muted small">{card.moved}</div>{/if}
              {#if card.longWait}<div class="muted small">{card.longWait}</div>{/if}
            </div>
          {:else}
            {#if !found}
              <div class="row"><button class="btn primary" type="button" class:ring={archives} bind:this={fileBtn} disabled={busy} onclick={chooseInstaller}>{archives ? 'Choose a file…' : 'Choose the installer…'}</button></div>
            {/if}
            {#if found}
              <div class="card result">
                <div class="lead ok">{found.lead}</div>
                <div class="file" title={found.path}>{found.path}</div>
                <div class="muted">{found.line3}</div>
              </div>
              {#if tight}
                <div class="warn" role="note"><strong>{tight.lead}</strong> {tight.body}</div>
              {/if}
              <div class="row"><button class="btn" type="button" class:ring={archives} bind:this={fileBtn} onclick={chooseInstaller}>Choose another file…</button></div>
            {:else if w.installer}
              <div class="card">
                <div class="file">{w.installer.file}</div>
                <div class="muted">{size(w.installer.size)} · {installerText(w.installer)}</div>
              </div>
              {#if !/\.iso$/i.test(w.installer.file)}
                <fieldset class="kind">
                  <legend>What is this file?</legend>
                  <label class="check"><input type="radio" name="filekind" checked={!w.preinstalled} onchange={() => (w.preinstalled = false)} /><span>An installer: run it to install the game</span></label>
                  <label class="check"><input type="radio" name="filekind" checked={w.preinstalled} onchange={() => (w.preinstalled = true)} /><span>A game that is installed already: copy its folder with its data</span></label>
                </fieldset>
              {/if}
            {/if}
          {/if}
        {:else if w.step === 'destination'}
          <label class="form">Name of the game<input type="text" bind:value={w.name} maxlength="120" /></label>
          <p class="muted">The game and its Windows are kept in the data folder of the app. Do not use the computer much while it installs: it can take several minutes.</p>
        {:else if w.step === 'install'}
          {#if w.running}
            <div class="working" role="status" aria-live="polite">
              <span class="spinner" aria-hidden="true"></span>
              <div>
                <div>Installing <strong>{w.name}</strong>… <span class="muted">{clock}</span></div>
                <div class="muted small">{lastLine || 'Starting'}</div>
              </div>
            </div>
            <p class="muted small">{installWaitText(w.longWait)}</p>
          {/if}
          {#if w.archiveError}
            <div class="notice error" role="alert">
              <strong>⚠ {w.archiveError.title}</strong>
              {#if w.archiveError.body}<span>{w.archiveError.body}</span>{/if}
              {#if w.archiveError.hint}<span>{w.archiveError.hint}</span>{/if}
            </div>
          {:else if w.error}<p class="bad">{w.error}</p>{/if}
          {#if w.result && !w.running}<p class="ok">Installed.</p>{/if}
          <pre class="log" bind:this={logEl}>{w.log.join('\n')}</pre>
        {:else if w.step === 'summary'}
          <p class="ok"><strong>{w.result.profile.name}</strong> is in your library.</p>
          <p class="muted">Play starts: <code>{w.result.program}</code></p>
          {#if w.result.programs.length > 1}
            <label class="form">If that is not the game, choose the program
              <Select value={w.result.program} options={w.result.programs.map((p) => ({ value: p, label: p }))} onchange={(p) => chooseProgram(p)} ariaLabel="Program" />
            </label>
          {/if}
          {#if w.result.protection.length}
            <div class="warn">
              <strong>This game checks for its original disc</strong> ({w.result.protection.join(', ')}). A disc image or a folder cannot give it what it looks for, so it may refuse to start. vuretro does not work around that.
            </div>
          {/if}
          {#if w.result.runtimes_failed}
            <div class="warn">The Windows runtimes could not be added. The game is added anyway; you can try again from the game’s settings.</div>
          {/if}
          {#each w.result.notes as n}<p class="muted">{n}</p>{/each}
          {#if archiveSummary}<p class="muted small">{archiveSummary}</p>{/if}
        {/if}
      </div>

      <footer>
        {#if w.step === 'summary' && locked}<span class="why">{locked}</span>{:else if !gate.ok && w.step !== 'install' && !busy}<span class="why">{gate.why}</span>{/if}
        <span class="grow"></span>
        {#if w.step !== 'summary'}<button class="btn" type="button" class:ring={archives} bind:this={cancelBtn} disabled={busy && arc.phase === 'stopping'} onclick={cancel}>{busy ? card?.cancelLabel : 'Cancel'}</button>{/if}
        {#if cfg.mode === 'settings'}
          <button class="btn primary" type="button" disabled={saving || !sizeOk} onclick={saveSettings}>Save</button>
        {:else if w.step === 'summary'}
          <button class="btn" type="button" onclick={closePcWizard}>Done</button>
          <button class="btn primary playnow" type="button" disabled={!!locked} onclick={playNow}>Play</button>
        {:else}
          <button class="btn" class:primary={!!w.archiveError} type="button" disabled={busy || !canGoBack(w)} onclick={back}>Back</button>
          {#if w.step === 'install' && w.error && w.installer}
            <button class="btn primary" type="button" onclick={install}>Try again</button>
          {:else}
            <button class="btn" class:primary={!w.archiveError} type="button" class:ring={archives} bind:this={nextBtn} disabled={busy || !gate.ok} onclick={go}>{w.step === 'install' ? 'Summary' : w.step === 'requirements' ? nextLabel(arc) : 'Next'}</button>
          {/if}
        {/if}
      </footer>
    </section>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; background: rgba(5, 7, 12, .6); display: grid; place-items: center; z-index: 60; }
  .wizard { width: min(860px, 94vw); height: min(620px, 92vh); display: grid; grid-template-columns: 210px minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); background: var(--surface); border: 1px solid var(--border); border-radius: 14px; overflow: hidden; }
  nav { padding: 22px 18px; background: var(--surface-2); border-right: 1px solid var(--border); }
  nav h2 { font-size: 15px; margin-bottom: 18px; }
  ol { list-style: none; padding: 0; margin: 0; display: grid; gap: 12px; }
  li { display: flex; align-items: center; gap: 10px; color: var(--faint); font-size: 13px; }
  li.now { color: var(--text); font-weight: 600; }
  li.done { color: var(--muted); }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--border); flex: none; }
  li.now .dot { background: var(--accent); }
  li.done .dot { background: var(--ok); }
  .panel { display: flex; flex-direction: column; min-width: 0; min-height: 0; padding: 22px 24px 18px; gap: 14px; }
  h3 { font-size: 17px; }
  .content { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; gap: 12px; padding-right: 4px; font-size: 14px; line-height: 1.5; }
  .muted { color: var(--muted); }
  .small { font-size: 12px; }
  .working { display: flex; align-items: center; gap: 12px; padding: 10px 12px; border: 1px solid var(--border); border-radius: 10px; background: var(--surface-2); }
  .spinner { flex: none; width: 18px; height: 18px; border-radius: 50%; border: 2.5px solid color-mix(in srgb, var(--accent) 25%, transparent); border-top-color: var(--accent); animation: spin .9s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  @media (prefers-reduced-motion: reduce) { .spinner { animation-duration: 2.4s; } }
  .ok { color: var(--ok); }
  .bad { color: var(--bad); }
  .warn { border: 1px solid var(--accent); border-radius: 10px; padding: 10px 12px; background: rgba(255, 179, 71, .08); }
  .form { display: grid; gap: 12px; }
  .form label:not(.check) { display: grid; gap: 4px; font-size: 12px; color: var(--muted); min-width: 0; }
  .program { display: grid; gap: 4px; min-width: 0; }
  .plabel { font-size: 12px; color: var(--muted); }
  .pfield { display: flex; align-items: center; gap: 10px; min-width: 0; padding: 4px 4px 4px 12px; border: 1px solid var(--border); border-radius: 8px; background: var(--bg); font-size: 13px; }
  .pname { font-weight: 600; white-space: nowrap; }
  .pdir { flex: 1; min-width: 0; color: var(--faint); font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sizebox { display: flex; align-items: center; gap: 8px; }
  .sizebox input { width: 96px; }
  input[type='number'] { padding: 8px 10px; background: var(--bg); color: var(--text); border: 1px solid var(--border); border-radius: 8px; font: inherit; font-variant-numeric: tabular-nums; }
  input[type='number']:focus-visible { outline: none; border-color: var(--accent); box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 16%, transparent); }
  input.bad { border-color: var(--bad); }
  .two { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 12px; }
  .deps { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 8px 16px; }
  input[type='text'] { padding: 8px 10px; background: var(--bg); color: var(--text); border: 1px solid var(--border); border-radius: 8px; font: inherit; }
  fieldset { border: 1px solid var(--border); border-radius: 10px; padding: 8px 14px 14px; margin: 0; min-width: 0; }
  /* what is in a group is spaced the same, whatever it is */
  .group { display: grid; gap: 12px; min-width: 0; }
  .group > p { margin: 0; line-height: 1.45; }
  legend { font-size: 12px; color: var(--muted); padding: 0 6px; }
  .check { display: flex; flex-direction: row; align-items: center; gap: 8px; color: var(--text); font-size: 13px; cursor: pointer; }
  .check input { flex: none; margin: 0; }
  .row { display: flex; gap: 8px; align-items: center; }
  .card { border: 1px solid var(--border); border-radius: 10px; padding: 10px 12px; display: grid; gap: 4px; }
  fieldset.kind { display: grid; gap: 8px; margin-top: 12px; }
  .file { font-family: var(--font-mono); font-size: 12px; word-break: break-all; }
  code { font-family: var(--font-mono); font-size: 12px; word-break: break-all; }
  .log { margin: 0; flex: 1; min-height: 120px; overflow: auto; background: var(--bg); border: 1px solid var(--border); border-radius: 8px; padding: 10px; font-family: var(--font-mono); font-size: 11.5px; white-space: pre-wrap; }
  footer { display: flex; align-items: center; gap: 8px; flex: none; padding-top: 4px; border-top: 1px solid var(--border); }
  @media (max-width: 720px) { .wizard { grid-template-columns: 1fr; } nav { display: none; } .two, .deps { grid-template-columns: 1fr; } }
  .grow { flex: 1; }
  .notice { display: grid; gap: 2px; padding: 10px 12px; border-radius: 10px; border: 1px solid var(--border); }
  .notice.error { border-color: var(--bad); background: color-mix(in srgb, var(--bad) 7%, var(--surface)); }
  .notice.info { background: var(--surface-2); }
  .working-card:focus { outline: none; }
  .working-card { gap: 8px; }
  .wrow { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .wtext { min-width: 0; flex: 1; display: grid; gap: 2px; }
  .wline1 { display: flex; gap: 6px; min-width: 0; align-items: baseline; }
  .wlead { display: flex; gap: 4px; min-width: 0; flex: 0 1 auto; white-space: nowrap; }
  .wname { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
  .bar { height: 8px; border-radius: 4px; background: var(--bg); border: 1px solid var(--border); overflow: hidden; box-sizing: border-box; }
  .fill { height: 100%; background: var(--accent); }
  .result { gap: 4px; }
  .result .lead { font-weight: 700; }
  .result .file { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  /* only the buttons of the archive path (screen-spec 5); the old wizard keeps the look it had */
  .btn.ring:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .playnow:disabled { opacity: .45; }
  .why { color: var(--faint); font-size: 12px; }
</style>
