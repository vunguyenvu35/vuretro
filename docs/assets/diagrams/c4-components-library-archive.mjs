// Source of c4-components-library-archive.svg. Run: node docs/assets/diagrams/c4-components-library-archive.mjs
// Content mirrors ARCHITECTURE.md section 4.2 (archive module of vuretro-library, ADR-004). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, node, arrow, pill, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1360, 0, 'vuretro-library archive module (C4 level 3)',
  'The Wine and PC adapters use the archive module. Inside it, plan, decide and rank hold the pure rules; staging, job and extract stage and cancel an unpack and call unpack.rs (extract_with with a Control). A start-up sweep under a lock file is designed and in test, not merged to main.');
title(d, 'vuretro-library archive/: pure rules, staging, and the unpacker');
d.group(360, 80, 420, 430, 'archive/');
node(d, 'app', 40, 250, 240, 90, 'Wine and PC', ['adapters (previous picture)']);
node(d, 'app', 390, 130, 360, 90, 'plan, decide, rank', ['pure rules']);
node(d, 'app', 390, 260, 360, 90, 'staging, job, extract', ['stage, cancel']);
node(d, 'plan', 390, 390, 360, 90, 'start-up sweep, lock file', ['designed, in test, not merged']);
node(d, 'app', 1000, 250, 320, 90, 'unpack.rs', ['extract_with Control']);
arrow(d, [[280, 295], [360, 295]]);
arrow(d, [[780, 295], [1000, 295]]);
arrow(d, [[570, 350], [570, 390]], { dashed: true });
legend(d, 40, 555, [['app', 'vuretro code'], ['plan', 'designed, not merged'], ['frame', 'module group'], ['line', 'uses'], ['dashed', 'planned use']]);
finish(d, 'c4-components-library-archive', 600);
