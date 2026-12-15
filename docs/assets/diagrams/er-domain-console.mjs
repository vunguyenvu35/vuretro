// Source of er-domain-console.svg. Run: node docs/assets/diagrams/er-domain-console.mjs
// Content mirrors GLOSSARY.md section 5.1 (domain model, console side). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, node, rel, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1620, 0, 'Domain model: console games (entity relationships)',
  'A System groups library entries, runs on an optional Core and may need BIOS files. A library entry is remembered by one GameMeta, shows one Cover, has save slots and can belong to collections. A native game also shows a cover. A settings scope (all games, one system or one game) applies to library entries.');
title(d, 'Domain model, console side: a system groups the games you own');
const W = 250, H = 70;
node(d, 'down', 40, 130, W, H, 'CORE');
node(d, 'app', 40, 310, W, H, 'SYSTEM');
node(d, 'store', 40, 490, W, H, 'BIOS_FILE');
node(d, 'app', 470, 130, W, H, 'SETTINGS_SCOPE');
node(d, 'app', 470, 295, W, 100, 'LIBRARY_ENTRY');
node(d, 'store', 470, 490, W, H, 'SAVE_SLOT');
node(d, 'store', 900, 130, W, H, 'GAME_META');
node(d, 'store', 900, 310, W, H, 'COVER');
node(d, 'store', 900, 490, W, H, 'COLLECTION');
node(d, 'store', 1330, 310, W, H, 'NATIVE_GAME');
rel(d, [[165, 310], [165, 200]], { label: 'runs on', cardA: '0..*', cardB: '0..1' });
rel(d, [[165, 380], [165, 490]], { label: 'may need', cardA: '1', cardB: '0..*' });
rel(d, [[290, 345], [470, 345]], { label: 'groups', cardA: '1', cardB: '0..*' });
rel(d, [[595, 200], [595, 295]], { label: 'applies to', cardA: '1', cardB: '0..*' });
rel(d, [[595, 395], [595, 490]], { label: 'has', cardA: '1', cardB: '0..*' });
rel(d, [[720, 315], [810, 315], [810, 165], [900, 165]], { label: ['remembered', 'by'], cardA: '1', cardB: '0..1', seg: 1 });
rel(d, [[720, 345], [900, 345]], { label: 'shows', cardA: '1', cardB: '0..1' });
rel(d, [[720, 375], [810, 375], [810, 525], [900, 525]], { label: ['belongs', 'to'], cardA: '0..*', cardB: '0..*', seg: 1 });
rel(d, [[1330, 345], [1150, 345]], { label: 'shows', cardA: '1', cardB: '0..1' });
legend(d, 40, 640, [['app', 'vuretro concept'], ['store', 'Stored data'], ['down', 'Third-party or downloaded'], ['line', 'relation, read from first to second']]);
finish(d, 'er-domain-console', 685);
