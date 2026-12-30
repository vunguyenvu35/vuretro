// Source of interface-command-event-map.svg. Run: node docs/assets/diagrams/interface-command-event-map.mjs
// Row 1 boxes are 120 px high so the four lines of the commands box fit with margin (DOCREF-IFDD-2).
// Content mirrors INTERFACE-SPEC.md sections 2 to 5 (commands, events, runner protocol, ports). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'Interfaces between the UI, the core and the runner',
  'The Svelte UI invokes 118 Tauri commands and listens to 21 of the 22 events. The command layer calls core::App, which uses 12 ports implemented by the vuretro-library adapters. The adapters read and write local files, call external servers over HTTPS and spawn vuretro-runner with the events flag. The runner answers with JSON lines on its standard output, takes one close line on its standard input, and calls the libretro core. A gamepad thread and the menu send events to the UI directly.');
d.heading('Interfaces: commands and events, ports, runner protocol');
const UI = d.node('app', 40, 110, 210, 120, 'Svelte UI', ['ui/src/lib/api.js:', 'call() and on()']);
const CM = d.node('app', 330, 110, 290, 120, 'Tauri commands (118)', ['library 23, pc 23, config 20,', 'launch 19, covers 10, cores 7,', 'Steam 9, backup 4, update 2, data 1']);
const AP = d.node('app', 700, 110, 240, 120, 'vuretro-core: App', ['use cases, 12 ports']);
const AD = d.node('app', 1020, 110, 280, 120, 'vuretro-library', ['adapters: JsonStore,', 'ProcessLauncher, ...']);
const RU = d.node('app', 1410, 110, 240, 120, 'vuretro-runner', ['one process per game,', '--events, stdin: close']);
const GP = d.node('app', 330, 310, 290, 100, 'Gamepad thread, menu', ['pads-changed, pad-button,', 'dongle-waiting, menu']);
const ST = d.node('store', 700, 310, 240, 100, 'Local files', ['data dir, see', 'DATA-DICTIONARY']);
const EX = d.node('ext', 1020, 310, 280, 100, 'External servers (HTTPS)', ['buildbot, thumbnails, ScreenScraper,', 'GitHub (see SECURITY-PRIVACY)']);
const CO = d.node('down', 1410, 310, 240, 100, 'libretro core', ['dlopen, environment', 'and video callbacks']);
d.connect(UI, CM, { from: 'r@40', to: 'l@40', label: ['invoke'] });
d.connect(CM, UI, { from: 'l@80', to: 'r@80', dashed: true, label: ['events'] });
d.connect(CM, AP, { label: ['calls'] });
d.connect(AP, AD, { label: ['ports'] });
d.connect(AD, RU, { from: 'r@40', to: 'l@40', label: ['spawn'] });
d.connect(RU, AD, { from: 'l@80', to: 'r@80', dashed: true, label: ['JSON lines'] });
d.connect(GP, UI, { from: 'l', to: 'b', dashed: true, label: ['events'] });
d.connect(AD, ST, { from: 'b@40', to: 't' });
d.connect(AD, EX, { from: 'b@220', to: 't@220' });
d.connect(RU, CO, { from: 'b', to: 't', label: ['C API'], beside: true });
d.finish([['app', 'vuretro code'], ['down', 'Third-party or downloaded'], ['ext', 'External system'], ['store', 'Data store'], ['solid', 'call'], ['dashed', 'event or reply']]);
writeFileSync(new URL('./interface-command-event-map.svg', import.meta.url), d.svg());
