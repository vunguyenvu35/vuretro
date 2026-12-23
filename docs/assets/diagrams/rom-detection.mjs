// Source of rom-detection.svg. Run: node docs/assets/diagrams/rom-detection.mjs
// Content mirrors ARCHITECTURE.md section 12 "System detection during ROM scan". Style: docs/03-design/DIAGRAM-STYLE.md
// Added 2026-12-23 (DOCREF-IMAGES-1) to replace docs/assets/images/rom-detection.svg (hand-made, dark
// theme, not house style; its content was right, SAD section 11). Order checked against main at
// ac225cf: crates/library/src/scan.rs (BIOS files skipped first), crates/core/src/detect.rs
// (detect_system: system folder, then archives refused, then a one-system extension).
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'System detection during the ROM scan',
  'For each file the scan asks, in order: is it a BIOS file (neogeo.zip, scph*.bin), then it is kept out of the game list; is it in a system-named folder (roms/neogeo/, roms/psx/), then it is that system if the extension fits; is it an archive (.zip, .7z), then it is skipped, since an archive can hold any system; does its extension belong to one system only (.chd to PlayStation), then it is that system; otherwise it is skipped. Example: neogeo/neogeo.zip is a BIOS, neogeo/mslug.zip is Neo Geo, psx/crash.chd and misc/crash2.chd are PlayStation, misc/unknown.zip is skipped.');
d.heading('System detection during the ROM scan: folder first, then extension');
const Y = 80, H = 110, R2 = 260, R3 = 440, W = 260;
const F = d.node('step', 40, Y, 240, H, ['A file in the', 'ROM folder']);
const B = d.node('dec', 340, Y, W, H, ['BIOS file?'], ['neogeo.zip, scph*.bin']);
const G = d.node('dec', 660, Y, W, H, ['System folder?'], ['roms/neogeo/, psx/']);
const A = d.node('dec', 980, Y, W, H, ['Archive?'], ['.zip, .7z']);
const X = d.node('dec', 1300, Y, W, H, ['One-system', 'extension?'], ['.chd: PlayStation']);
const BH = d.node('step', 340, R2, W, H, ['Not a game'], ['hidden from the list:', 'neogeo/neogeo.zip']);
const GS = d.node('step', 660, R2, W, H, ['That system'], ['if the extension fits:', 'neogeo/mslug.zip']);
const AS = d.node('step', 980, R2, W, H, ['Skipped'], ['it can hold any system:', 'misc/unknown.zip']);
const XS = d.node('step', 1300, R2, W, H, ['That system'], ['misc/crash2.chd:', 'PlayStation']);
const XN = d.node('step', 1300, R3, W, H, ['Skipped'], ['unknown, or shared by', 'several systems']);
d.connect(F, B);
d.connect(B, G, { label: ['no'] });
d.connect(G, A, { label: ['no'] });
d.connect(A, X, { label: ['no'] });
d.connect(B, BH, { from: 'b', to: 't', label: ['yes'], beside: true });
d.connect(G, GS, { from: 'b', to: 't', label: ['yes'], beside: true });
d.connect(A, AS, { from: 'b', to: 't', label: ['yes'], beside: true });
d.connect(X, XS, { from: 'b', to: 't', label: ['yes'], beside: true });
d.connect(X, XN, { from: 'r', to: 'r', via: [[1610, 135], [1610, 495]], label: ['no'], beside: true });
d.bound(1560, 80, 130, 10); // room for the route and the 'no' pill on the right
d.finish([['step', 'Step or result'], ['dec', 'Decision'], ['solid', 'Then']]);
writeFileSync(new URL('./rom-detection.svg', import.meta.url), d.svg());
