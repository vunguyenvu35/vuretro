// Source of c4-components-core.svg. Run: node docs/assets/diagrams/c4-components-core.mjs
// Content mirrors ARCHITECTURE.md section 4.1 (C4 level 3, vuretro-core). Style: docs/03-design/DIAGRAM-STYLE.md
// Redrawn 2026-12-23 (DOCREF-SAD-2): service/ (Steam use cases), the steam modules (STEAM-1, merged 8ceb5d5, 5e3f3fc,
// 35150c3), quickexit (PC-QUICKEXIT-1, merged 8cb013c), PcArt and SteamHost in ports.rs; checked against crates/core/src on f115e30.
import { Diagram, node, arrow, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1480, 0, 'vuretro-core components (C4 level 3)',
  'Inside the crate vuretro-core, service::App (every use case; the Steam use cases in the child modules of service/) depends on ports.rs, on model, registry and detect, on pcprofile, on paths, storage, backup, patch, mamecfg and links, on the pure Steam modules steam, steam_library and steam_play, and on quickexit. ports.rs depends on protocol, on model and on the Steam types. The crate has no I/O crate: the disk, processes and network are reached through ports.rs, except a few direct file reads in service.rs and quickexit.rs.');
title(d, 'vuretro-core: use cases depend on ports and pure rules, no I/O crate');
d.group(40, 80, 1400, 840, 'Crate vuretro-core (no I/O crate; I/O through ports.rs)');
node(d, 'app', 70, 130, 250, 760, 'service::App', ['every use case;', 'Steam use cases in', 'service/steam.rs,', 'steam_library.rs,', 'steam_play.rs']);
node(d, 'app', 490, 130, 500, 110, 'ports.rs', ['Store, Catalog, Locator, Launcher, GameProcess, PcArt,', 'NativeInstaller, Machine, ArtSource, CoreInstaller,', 'Archive, SteamHost']);
node(d, 'app', 490, 280, 500, 90, 'model, registry, detect', ['Settings, GameMeta, systems.json, ROM detection']);
node(d, 'app', 490, 410, 500, 90, 'pcprofile', ['PC recipe, archive plan and outcome types']);
node(d, 'app', 490, 540, 500, 90, 'paths, storage, backup, patch, mamecfg, links');
node(d, 'app', 490, 670, 500, 90, 'steam, steam_library, steam_play', ['Steam state, setup plan, limits; steam:<appid> key;', 'wait, hand-off and follow rules (pure)']);
node(d, 'app', 490, 800, 500, 90, 'quickexit', ['15 s rule, likely cause, the [vuretro] log line']);
node(d, 'app', 1090, 130, 300, 90, 'protocol', ['runner events, versioned']);
for (const cy of [185, 325, 455, 585, 715, 845]) arrow(d, [[320, cy], [490, cy]]);
arrow(d, [[740, 240], [740, 280]]);
arrow(d, [[990, 175], [1090, 175]]);
arrow(d, [[990, 215], [1040, 215], [1040, 715], [990, 715]]);
legend(d, 40, 965, [['app', 'vuretro code'], ['frame', 'crate boundary'], ['line', 'depends on']]);
finish(d, 'c4-components-core', 1010);
