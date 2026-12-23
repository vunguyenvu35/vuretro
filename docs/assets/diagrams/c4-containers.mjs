// Source of c4-containers.svg. Run: node docs/assets/diagrams/c4-containers.mjs
// Content mirrors ARCHITECTURE.md section 3 (C4 level 2). Style: docs/03-design/DIAGRAM-STYLE.md
// Redrawn 2026-12-23 (DOCREF-SAD-2): process 4, the Steam client (STEAM-1, ADR-008/011; merged 8ceb5d5, 5e3f3fc, 35150c3),
// and the Steam supervisor and front.rs in the shell.
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(1650, 860, 'vuretro containers (C4 level 2)',
  'The Player uses the Svelte UI in process 1. The UI talks to the Tauri shell (commands, menu, gamepad watcher, Steam supervisor, front.rs), which calls Rust crates. The crates spawn vuretro-runner (process 2, which loads a libretro core) or a Wine game (process 3), and on macOS start, follow and close the Steam client (process 4, long-lived, in its own prefix on Sikarugir 10.0). They read data files and read and write local storage.');
d.top += d.text(40, 44, ['vuretro containers: one app and the processes it starts'], { size: 26, weight: 700, anchor: 'start' });
// Boundaries
d.group(260, 80, 380, 440, 'Process 1: vuretro app (Tauri)');
d.group(860, 80, 380, 290, 'Process 2: vuretro-runner, one per game');
d.group(860, 400, 380, 120, 'Process 3: a Windows game');
d.group(860, 600, 380, 170, 'Process 4: Steam client (macOS), long-lived');
// Nodes
d.node('person', 40, 250, 170, 70, 'Player');
d.node('app', 290, 130, 320, 90, 'Svelte UI', ['ui/src, in the system webview']);
d.node('app', 290, 270, 320, 90, 'Tauri shell (Rust)', ['src-tauri: commands, menu, gamepad watcher,', 'Steam supervisor (watch), front.rs']);
d.node('app', 290, 410, 320, 90, 'Rust crates, in-process', ['core, library, controls, settings, play, procon']);
d.node('app', 890, 130, 320, 90, 'vuretro-runner', ['window, audio, pads, core loading']);
d.node('down', 890, 260, 320, 90, 'libretro core', ['third-party C library, dlopen']);
d.node('down', 890, 440, 320, 70, 'Wine + renderer', ['DXVK, DXMT or D3DMetal, engine']);
d.node('down', 890, 650, 320, 90, 'Steam client', ['steam.exe, steamwebhelper.exe, its games;', 'prefix native/steam, Sikarugir 10.0']);
d.node('store', 1330, 230, 280, 110, 'Local storage', ['data dir: library.json, settings.json,', 'saves, config, native/pc, logs']);
d.node('store', 200, 620, 320, 110, 'Data files', ['systems.json, pc_games.json, game_fixes.json,', 'game_windows.json, game_desktops.json']);
// Arrows
d.arrow([[210, 285], [250, 285], [250, 175], [290, 175]]);
d.arrow([[450, 220], [450, 270]], { both: true });
d.label(540, 245, ['Tauri commands,', 'events, JSON']);
d.arrow([[450, 360], [450, 410]]);
d.arrow([[610, 440], [700, 440], [700, 185], [890, 185]]);
d.label(700, 300, ['spawn,', 'command line']);
d.arrow([[890, 205], [800, 205], [800, 455], [610, 455]]);
d.label(800, 360, ['JSON lines', 'on stdout']);
d.arrow([[610, 495], [890, 495]]);
d.label(750, 495, ['spawn_native: wine,', 'game exe, env']);
d.arrow([[1050, 220], [1050, 260]]);
d.arrow([[1210, 175], [1470, 175], [1470, 230]], { both: true });
d.arrow([[590, 500], [590, 570], [1470, 570], [1470, 340]], { both: true });
d.label(1050, 570, ['read and write']);
d.arrow([[360, 500], [360, 620]]);
d.arrow([[540, 500], [540, 695], [890, 695]]);
d.label(715, 695, ['start, -applaunch, -shutdown;', 'probe of its processes']);
d.legend(40, 830, [['person', 'Person'], ['app', 'vuretro code'], ['down', 'Third-party or downloaded'], ['store', 'Data store']]);
writeFileSync(new URL('./c4-containers.svg', import.meta.url), d.svg());
