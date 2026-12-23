// Source of c4-components-runner-play.svg. Run: node docs/assets/diagrams/c4-components-runner-play.mjs
// Content mirrors ARCHITECTURE.md section 4.3 (C4 level 3, vuretro-runner and vuretro-play). Style: docs/03-design/DIAGRAM-STYLE.md
// Re-checked 2026-12-23 (DOCREF-IMAGES-1) against main at ac225cf: crates/runner/src/*.rs (the impl
// blocks of the play ports are in real.rs, screen.rs, gl_screen.rs, events.rs, files.rs) and
// crates/play/src/ports.rs. Fixed: real.rs (Emulator, Controller, FrameSource) was missing; each
// adapter names the port it implements; the other runner modules are shown; the title of the pure
// rules node no longer ends with a comma.
import { Diagram, node, arrow, pill, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1400, 0, 'vuretro-runner and vuretro-play components (C4 level 3)',
  'In vuretro-runner, main.rs loads the core and starts the session of vuretro-play. The runner modules implement the ports of vuretro-play: core.rs, frontend.rs and real.rs the Emulator, Controller and FrameSource (dlopen and the C callbacks); gl_screen.rs and screen.rs the Screen and Keyboard (an OpenGL window, minifb as the fallback); audio.rs and resample.rs the sound through cpal; input.rs and padkeys.rs the keyboard and gilrs pads; files.rs and events.rs the Files and Events. Other runner modules handle core options, discs, the display rate, the menus, MAME BIOS, auto coin and the Dock icon. The session uses the ports and the pure rules (window, rewind, speed and others); vuretro-play has no window, audio, pad or FFI.');
title(d, 'vuretro-runner adapters implement the ports of vuretro-play');
d.group(40, 80, 520, 1050, 'Crate vuretro-runner: adapters');
d.group(70, 260, 460, 690, 'implement the play ports');
d.group(760, 80, 560, 470, 'Crate vuretro-play: no window, audio, pad or FFI');
node(d, 'app', 70, 130, 460, 90, 'main.rs', ['args, core load, starts the session']);
node(d, 'app', 100, 310, 400, 90, 'core.rs, frontend.rs, real.rs', ['Emulator, Controller, FrameSource;', 'dlopen, C callbacks, global state']);
node(d, 'app', 100, 440, 400, 90, 'gl_screen.rs, hw.rs, screen.rs', ['Screen, Keyboard; OpenGL window,', 'hardware render, minifb fallback']);
node(d, 'app', 100, 570, 400, 90, 'audio.rs, resample.rs', ['cpal, rtrb queue, sinc resampler']);
node(d, 'app', 100, 700, 400, 90, 'input.rs, padkeys.rs', ['keyboard, gilrs pads']);
node(d, 'app', 100, 830, 400, 90, 'files.rs, events.rs, headless.rs', ['Files, Events (JSON lines),', 'run without a window for tests']);
node(d, 'app', 70, 990, 460, 110, 'other runner modules', ['options, disc, display, fit, gl_keys, gl_menu,', 'mamebios, autocoin, appicon; used by', 'main.rs and the adapters']);
node(d, 'app', 790, 130, 500, 90, 'session.rs', ['game loop']);
node(d, 'app', 790, 260, 500, 110, 'ports.rs', ['Keyboard, Screen, Emulator, Controller,', 'FrameSource, Events, Files']);
node(d, 'app', 790, 410, 500, 110, 'pure rules', ['window, rewind, speed, perf, rumble, crt, lcd,', 'scale, scale2x, neogeo, cover, badge, keys']);
arrow(d, [[530, 175], [790, 175]]);
arrow(d, [[300, 220], [300, 310]]);
arrow(d, [[530, 315], [790, 315]], { dashed: true });
pill(d, 660, 315, ['implements']);
arrow(d, [[1040, 220], [1040, 260]]);
arrow(d, [[1290, 175], [1350, 175], [1350, 465], [1290, 465]]);
legend(d, 40, 1175, [['app', 'vuretro code'], ['frame', 'crate or module group'], ['line', 'uses'], ['dashed', 'implements']]);
finish(d, 'c4-components-runner-play', 1220);
