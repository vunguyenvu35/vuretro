// The logic of the wizard that installs a Windows game, with no UI in it: which steps there are,
// when the person can go on, and the profile that the choices make. The screens are in
// `components/PcWizard.svelte`. See docs/PC-INSTALL.md.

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

/** The state of a new wizard. `agreed`: the person agreed to the risk on this computer before. */
export function newWizard({ agreed = false } = {}) {
  return {
    mode: 'install', // 'install', or 'settings' (the choices of a game that is in the library)
    step: 'intro',
    agreed,
    accepted: agreed,
    installer: null, // what the app found out about the file: { file, name, kind, silent, size }
    name: '',
    windows: '', // '' leaves it to Wine
    window: '', // '' leaves it to the app (it looks at what the game uses)
    renderer: '',
    dependencies: [],
    engine: '', // '' is the one the app fetches
    hostAccess: false,
    running: false,
    log: [],
    result: null, // what was installed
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

/** Whether the person can go on from the current step; `why` says what is missing when not. */
export function canGoNext(w) {
  switch (w.step) {
    case 'agreement':
      return w.accepted ? { ok: true } : { ok: false, why: 'Tick the box to go on' };
    case 'requirements':
      return w.installer ? { ok: true } : { ok: false, why: 'Choose the installer of the game' };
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
    host_access: !!w.hostAccess,
    installer: null,
    program: null,
    notes: '',
  };
}

/** The choices of the wizard from a profile that was kept (to change it later). */
export function applyProfile(w, p) {
  if (!p) return w;
  w.name = p.name ?? '';
  w.windows = p.windows ?? '';
  w.window = p.window ?? '';
  w.renderer = p.renderer ?? '';
  w.dependencies = [...(p.dependencies ?? [])];
  w.engine = p.engine ?? '';
  w.hostAccess = !!p.host_access;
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
    program: kept?.program ?? null,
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
