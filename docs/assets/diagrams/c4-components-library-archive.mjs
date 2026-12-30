// Source of c4-components-library-archive.svg. Run: node docs/assets/diagrams/c4-components-library-archive.mjs
// Content mirrors ARCHITECTURE.md section 4.2 (archive module of vuretro-library, ADR-004). Style: docs/03-design/DIAGRAM-STYLE.md
// Re-checked 2026-12-23 (DOCREF-IMAGES-1) against main at ac225cf: crates/library/src/archive/mod.rs
// (decide, emit, extract, job, plan, rank, staging), crates/library/src/unpack.rs.
// 2026-12-30: sweep.rs is on main (3c44373c); it reads the marker of staging.
// Fixed: emit.rs (the progress emitter, at most four reports a second) was missing; extract.rs is
// the format-independent copy loop that unpack.rs drives (staging calls unpack::extract_with).
import { Diagram, node, arrow, pill, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1360, 0, 'vuretro-library archive module (C4 level 3)',
  'The Wine and PC adapters use the archive module. Inside it, plan, decide and rank hold the pure rules; staging, job and emit stage an unpack, stop it and report its progress at most four times a second. Staging calls unpack.rs (extract_with with a Control), which reads the formats and uses extract, the copy loop with the limits and the write guard. At the start, sweep removes what a dead app left, under a lock file that is held while the app lives.');
title(d, 'vuretro-library archive/: pure rules, staging, and the unpacker');
d.group(340, 80, 620, 430, 'archive/');
node(d, 'app', 40, 260, 240, 90, 'Wine and PC', ['adapters (previous picture)']);
node(d, 'app', 370, 130, 260, 90, 'plan, decide, rank', ['pure rules']);
node(d, 'app', 370, 260, 260, 90, 'staging, job, emit', ['stage, cancel, progress']);
node(d, 'app', 370, 390, 260, 90, 'extract', ['copy loop, limits, write guard']);
node(d, 'app', 690, 130, 240, 90, 'sweep', ['at the start, under a lock']);
node(d, 'app', 1060, 390, 260, 90, 'unpack.rs', ['formats: zip, 7z; rar if built in']);
arrow(d, [[280, 305], [370, 305]]);
arrow(d, [[500, 260], [500, 220]]);
arrow(d, [[810, 220], [810, 280], [630, 280]]);
arrow(d, [[630, 325], [1190, 325], [1190, 390]]);
pill(d, 1010, 325, ['extract_with, Control']);
arrow(d, [[1060, 435], [630, 435]]);
pill(d, 1000, 435, ['uses']);
legend(d, 40, 555, [['app', 'vuretro code'], ['frame', 'module group'], ['line', 'uses']]);
finish(d, 'c4-components-library-archive', 600);
