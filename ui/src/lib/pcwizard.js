// The logic of the wizard that installs a Windows game, with no UI in it: which steps there are,
// when the person can go on, and the profile that the choices make. The screens are in
// `components/PcWizard.svelte`. See docs/09-user-guide/PC-INSTALL.md.

/** The steps, in order. `agreement` is left out when the person agreed before (it is asked once). */
export const STEP_IDS = ['intro', 'agreement', 'advanced', 'requirements', 'destination', 'install', 'summary'];

export const STEP_TITLES = {
  intro: 'Introduction',
  agreement: 'Agreement',
  advanced: 'Advanced settings',
  requirements: 'Requirements',
  destination: 'Destination',
  install: 'Install and configure',
  summary: 'Summary',
};

/** The lists the choices are made from, with every list there when the backend sent less (an
 *  older backend does not know the newer ones: the screen must still open). */
export function normalizeOptions(o) {
  const list = (v) => (Array.isArray(v) ? v : []);
  return {
    windows: list(o?.windows),
    window_modes: list(o?.window_modes),
    renderers: list(o?.renderers),
    dependencies: list(o?.dependencies),
    sizes: list(o?.sizes),
    scalings: list(o?.scalings),
    // WIZ-ARCHIVE: the archive formats the build can unpack (empty: the wizard takes no archive)
    archive_formats: list(o?.archive_formats),
  };
}

/** The state of a new wizard. `agreed`: the person agreed to the risk on this computer before. */
export function newWizard({ agreed = false } = {}) {
  return {
    mode: 'install', // 'install', or 'settings' (the choices of a game that is in the library)
    step: 'intro',
    agreed,
    accepted: agreed,
    installer: null, // what the app found out about the file: { file, name, kind, silent, size, preinstalled }
    preinstalled: false, // what the person says the file is: a game that is there already, or an installer
    name: '',
    windows: '', // '' leaves it to Wine
    window: '', // '' leaves it to the app (it looks at what the game uses)
    renderer: '',
    dependencies: [],
    engine: '', // '' is the one the app fetches
    hostAccess: false,
    size: '', // '' leaves the size to the game, a size such as '1024x768', or 'custom' (sizeW and sizeH)
    sizeW: '1024',
    sizeH: '768',
    keepAspect: true,
    scaling: '', // '' leaves it to the app, 'smooth' or 'basic'
    program: '', // the program Play starts (settings mode); '' leaves it as it is
    running: false,
    log: [],
    archive: null, // the job of an archive that was unpacked: { job, pick, plan }; null for a plain installer
    longWait: false, // the unpacked game is 2 GB or more (the Install step says the wait is long)
    result: null, // what was installed
    archiveError: null, // { title, body } of an install that failed on the archive path (shown as a notice block)
    error: '',
  };
}

/** The steps this wizard goes through. */
export function stepsOf(w) {
  if (w.mode === 'settings') return ['advanced'];
  return STEP_IDS.filter((s) => !(s === 'agreement' && w.agreed));
}

/** The step after the current one, or null at the end. */
export function nextStep(w) {
  const steps = stepsOf(w);
  return steps[steps.indexOf(w.step) + 1] ?? null;
}

/** The step before the current one, or null at the start. */
export function prevStep(w) {
  const steps = stepsOf(w);
  const i = steps.indexOf(w.step);
  return i > 0 ? steps[i - 1] : null;
}

/** Whether a name can be given to a game: something is in it besides spaces. */
export function nameValid(name) {
  const n = (name ?? '').trim();
  return n.length > 0 && n.length <= 120 && !/[\u0000-\u001f]/.test(n);
}

/** Whether the person can go on from the current step; `why` says what is missing when not.
 * `asking`: the question about an archive is open (lib/pcarchive.js); a row is always chosen, so Next answers. */
export function canGoNext(w, { asking = false } = {}) {
  switch (w.step) {
    case 'agreement':
      return w.accepted ? { ok: true } : { ok: false, why: 'Tick the box to go on' };
    case 'advanced':
      return sizeValid(w) ? { ok: true } : { ok: false, why: `The size is a number from ${SIZE_MIN} to ${SIZE_MAX} for each side` };
    case 'requirements':
      return w.installer || asking ? { ok: true } : { ok: false, why: 'Choose the installer of the game' };
    case 'destination':
      return nameValid(w.name) ? { ok: true } : { ok: false, why: 'Give the game a name' };
    case 'install':
      if (w.running) return { ok: false, why: 'The installer is running' };
      return w.result ? { ok: true } : { ok: false, why: w.error || 'The game is not installed yet' };
    default:
      return { ok: true };
  }
}

/** Whether Back is allowed: not while the installer runs, and not once the game is installed
 * (going on from the Advanced step again would install it a second time). */
export function canGoBack(w) {
  if (w.running || w.result) return false;
  if (w.step === 'summary') return false;
  return prevStep(w) !== null;
}

const orNull = (s) => (s && s.length ? s : null);

/** The smallest and the biggest side of a window the app accepts. */
export const SIZE_MIN = 320;
export const SIZE_MAX = 7680;

const side = (n) => /^\d{1,4}$/.test(String(n).trim()) && Number(n) >= SIZE_MIN && Number(n) <= SIZE_MAX;

/** Whether the size that is chosen can be used (a typed size must be whole numbers in range). */
export function sizeValid(w) {
  return w.size !== 'custom' || (side(w.sizeW) && side(w.sizeH));
}

/** The size the choices make, `WxH`, or '' to leave it to the game. */
export function sizeOf(w) {
  if (w.size === 'custom') return sizeValid(w) ? `${Number(w.sizeW)}x${Number(w.sizeH)}` : '';
  return w.size;
}

/** The profile (what the backend keeps) that the choices of the wizard make. */
export function profileFrom(w) {
  return {
    name: (w.name ?? '').trim(),
    windows: orNull(w.windows),
    window: orNull(w.window),
    renderer: orNull(w.renderer),
    dependencies: [...w.dependencies],
    overrides: [],
    env: {},
    engine: orNull(w.engine),
    size: orNull(sizeOf(w)),
    keep_aspect: w.keepAspect ? null : false,
    scaling: orNull(w.scaling),
    host_access: !!w.hostAccess,
    // only an install has a file to say something about
    preinstalled: w.mode === 'install' && w.installer ? !!w.preinstalled : null,
    installer: null,
    program: null,
    notes: '',
  };
}

/** The choices of the wizard from a profile that was kept (to change it later). */
export function applyProfile(w, p, presets = []) {
  if (!p) return w;
  w.name = p.name ?? '';
  w.windows = p.windows ?? '';
  w.window = p.window ?? '';
  w.renderer = p.renderer ?? '';
  w.dependencies = [...(p.dependencies ?? [])];
  w.engine = p.engine ?? '';
  w.hostAccess = !!p.host_access;
  w.program = p.program ?? '';
  w.keepAspect = p.keep_aspect !== false;
  w.scaling = p.scaling ?? '';
  const size = p.size ?? '';
  if (!size || presets.includes(size)) {
    w.size = size;
  } else {
    // a size of their own: the two sides go to the two boxes
    const [a, b] = size.split('x');
    w.size = 'custom';
    w.sizeW = a ?? '';
    w.sizeH = b ?? '';
  }
  return w;
}

/** A kept profile with the choices of the wizard on it (what it holds besides them stays). */
export function mergeProfile(kept, w) {
  const mine = profileFrom(w);
  return {
    ...(kept ?? {}),
    ...mine,
    name: mine.name || kept?.name || '',
    overrides: kept?.overrides ?? [],
    env: kept?.env ?? {},
    installer: kept?.installer ?? null,
    program: orNull(w.program) ?? kept?.program ?? null,
    notes: kept?.notes ?? '',
  };
}

/** What to say about the kind of installer. */
export function installerText(info) {
  if (!info) return '';
  const names = {
    setupfactory: 'Setup Factory',
    installshield: 'InstallShield',
    inno: 'Inno Setup',
    nsis: 'NSIS',
    msi: 'Windows Installer package',
    unknown: 'an installer the app does not know',
  };
  const how = info.silent ? 'It can be run without questions.' : 'You will follow it in its own window.';
  return `${names[info.kind] ?? info.kind}. ${how}`;
}

/** The sentence under the working card of the Install step (T70, T71 of the WIZ-ARCHIVE screen
 *  spec). `longWait` comes from the backend (the unpacked size is 2 GB or more): the page repeats no
 *  number. */
export function installWaitText(longWait) {
  return longWait === true
    ? 'This can take a long time for a big game. Do not close the app. You can cancel. The installer works in the background, so the window can look still.'
    : 'This can take a while, and the window can look still for a while: the installer works in the background. Do not close the app.';
}
