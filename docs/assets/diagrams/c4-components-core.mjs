// Source of c4-components-core.svg. Run: node docs/assets/diagrams/c4-components-core.mjs
// Content mirrors ARCHITECTURE.md section 4.1 (C4 level 3, vuretro-core). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, node, arrow, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1480, 0, 'vuretro-core components (C4 level 3)',
  'Inside the crate vuretro-core, service::App (every use case) depends on ports.rs, on model, registry and detect, on pcprofile, and on paths, storage, backup, patch, mamecfg and links. ports.rs depends on protocol and on model.');
title(d, 'vuretro-core: use cases depend on ports and the model, nothing does I/O');
d.group(40, 80, 1400, 560, 'Crate vuretro-core (no I/O)');
node(d, 'app', 70, 230, 250, 240, 'service::App', ['every use case']);
node(d, 'app', 490, 130, 500, 90, 'ports.rs', ['Store, Catalog, Locator, Launcher, GameProcess,', 'NativeInstaller, Machine, ArtSource, CoreInstaller, Archive']);
node(d, 'app', 490, 260, 500, 90, 'model, registry, detect', ['Settings, GameMeta, systems.json, ROM detection']);
node(d, 'app', 490, 390, 500, 90, 'pcprofile', ['PC recipe, archive plan and outcome types']);
node(d, 'app', 490, 520, 500, 90, 'paths, storage, backup, patch, mamecfg, links');
node(d, 'app', 1090, 130, 300, 90, 'protocol', ['runner events, versioned']);
arrow(d, [[320, 250], [370, 250], [370, 175], [490, 175]]);
arrow(d, [[320, 305], [490, 305]]);
arrow(d, [[320, 435], [490, 435]]);
arrow(d, [[320, 455], [410, 455], [410, 565], [490, 565]]);
arrow(d, [[740, 220], [740, 260]]);
arrow(d, [[990, 175], [1090, 175]]);
legend(d, 40, 685, [['app', 'vuretro code'], ['frame', 'crate boundary'], ['line', 'depends on']]);
finish(d, 'c4-components-core', 730);
