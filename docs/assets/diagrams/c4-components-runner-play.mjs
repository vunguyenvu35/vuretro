// Source of c4-components-runner-play.svg. Run: node docs/assets/diagrams/c4-components-runner-play.mjs
// Content mirrors ARCHITECTURE.md section 4.3 (C4 level 3, vuretro-runner and vuretro-play). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, node, arrow, pill, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1400, 0, 'vuretro-runner and vuretro-play components (C4 level 3)',
  'In vuretro-runner, main.rs loads the core and starts the session of vuretro-play. The runner modules for the window, audio, input, files and the core frontend implement the ports of vuretro-play. The session uses the ports and the pure rules (window, rewind, speed and others); vuretro-play has no window, audio, pad or FFI.');
title(d, 'vuretro-runner adapters implement the ports of vuretro-play');
d.group(40, 80, 520, 840, 'Crate vuretro-runner: adapters');
d.group(70, 250, 460, 640, 'implement the play ports');
d.group(760, 80, 560, 570, 'Crate vuretro-play: no window, audio, pad or FFI');
node(d, 'app', 70, 130, 460, 80, 'main.rs', ['args, core load']);
node(d, 'app', 100, 300, 400, 80, 'core.rs, frontend.rs', ['dlopen, C callbacks, global state']);
node(d, 'app', 100, 420, 400, 80, 'gl_screen.rs, hw.rs, screen.rs', ['OpenGL window, hardware render, minifb fallback']);
node(d, 'app', 100, 540, 400, 80, 'audio.rs, resample.rs', ['cpal, rtrb queue']);
node(d, 'app', 100, 660, 400, 80, 'input.rs, padkeys.rs', ['keyboard, gilrs']);
node(d, 'app', 100, 780, 400, 80, 'files.rs, events.rs, headless.rs');
node(d, 'app', 790, 130, 500, 90, 'session.rs', ['game loop']);
node(d, 'app', 790, 300, 500, 110, 'ports', ['Keyboard, Screen, Emulator, Controller,', 'FrameSource, Events, Files']);
node(d, 'app', 790, 510, 500, 110, 'window, rewind, speed, perf, rumble,', ['crt, lcd, scale, scale2x, neogeo,', 'cover, badge, keys']);
arrow(d, [[530, 170], [790, 170]]);
arrow(d, [[300, 210], [300, 300]]);
arrow(d, [[530, 355], [790, 355]], { dashed: true });
pill(d, 660, 355, ['implements']);
arrow(d, [[1040, 220], [1040, 300]]);
arrow(d, [[1290, 175], [1350, 175], [1350, 565], [1290, 565]]);
legend(d, 40, 965, [['app', 'vuretro code'], ['frame', 'crate or module group'], ['line', 'uses'], ['dashed', 'implements']]);
finish(d, 'c4-components-runner-play', 1010);
