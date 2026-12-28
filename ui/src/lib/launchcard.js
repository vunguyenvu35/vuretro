// The launch card never shows tool output: the raw `pc-preparing` line is turned into one plain status
// string (screen spec UI-LAUNCHCARD-TEXT, section 4). First match wins; the order matters, because
// "Installing corefonts (winetricks)" holds "winetricks" but must read "Installing fonts".
const GENERIC = 'Getting things ready';
const STEPS = [
  // the beginning of LINE_PUTTING_BACK (wine_installer.rs); first, for the names of the renderers before follow it
  [["putting back wine's own direct3d libraries"], "Putting Wine's own graphics parts back"],
  [['cabextract', 'helper tool'], 'Getting a helper tool for Windows components'],
  [['trying the windows components again'], 'Installing Windows runtimes'],
  [['corefonts', 'fonts'], 'Installing fonts'],
  [['runtimes', 'vcrun', 'dotnet', 'd3dcompiler', 'xact', 'physx', 'directx'], 'Installing Windows runtimes'],
  [['winetricks'], 'Setting up Windows components for this game'],
  [['making the windows of the game', 'making a windows to copy'], 'Preparing a Windows for this game'],
  [['renderer', 'dxmt', 'dxvk', 'd3dmetal', 'cnc-ddraw', 'getting the'], 'Getting the graphics parts'],
  [['running', 'starting'], 'Starting the game'],
];

/** The human status for a raw preparation line; hashes, versions and paths are never echoed. */
export function stepText(line) {
  if (typeof line !== 'string' || !line || line.length > 200) return GENERIC;
  const l = line.toLowerCase();
  for (const [keys, text] of STEPS) if (keys.some((k) => l.includes(k))) return text;
  return GENERIC;
}
