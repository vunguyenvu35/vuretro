// Source of er-domain-windows.svg. Run: node docs/assets/diagrams/er-domain-windows.mjs
// Content mirrors GLOSSARY.md section 5.1 (domain model, Windows games side). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, node, rel, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1620, 0, 'Domain model: Windows games (entity relationships)',
  'A library entry of a Windows game has one PC game folder. The folder holds a Wine prefix, has an optional PC profile of chosen settings, may match a known recipe, and gets fixes by program name. The profile uses an optional engine and renderer and needs dependencies. The folder may be made from an installer, which may come in an archive.');
title(d, 'Domain model, Windows side: a game folder, its profile and what it needs');
const W = 250, H = 70;
node(d, 'app', 40, 310, W, H, 'LIBRARY_ENTRY');
node(d, 'store', 470, 130, W, H, 'PREFIX');
node(d, 'store', 470, 295, W, 100, 'PC_GAME_FOLDER');
node(d, 'store', 470, 490, W, H, 'INSTALLER');
node(d, 'store', 470, 670, W, H, 'ARCHIVE');
node(d, 'app', 900, 130, W, H, 'RECIPE');
node(d, 'store', 900, 295, W, 100, 'PC_PROFILE');
node(d, 'app', 900, 490, W, H, 'FIX');
node(d, 'down', 1330, 130, W, H, 'ENGINE');
node(d, 'down', 1330, 310, W, H, 'RENDERER');
node(d, 'down', 1330, 490, W, H, 'DEPENDENCY');
rel(d, [[290, 345], [470, 345]], { label: ['Windows', 'games only'], cardA: '1', cardB: '0..1' });
rel(d, [[595, 295], [595, 200]], { label: 'holds', cardA: '1', cardB: '1' });
rel(d, [[595, 395], [595, 490]], { label: 'made from', cardA: '0..*', cardB: '0..1' });
rel(d, [[595, 560], [595, 670]], { label: ['may come', 'in'], cardA: '0..*', cardB: '0..1' });
rel(d, [[720, 315], [810, 315], [810, 165], [900, 165]], { label: ['known', 'game'], cardA: '0..*', cardB: '0..1', seg: 1 });
rel(d, [[720, 345], [900, 345]], { label: ['chosen', 'settings'], cardA: '1', cardB: '0..1' });
rel(d, [[720, 375], [810, 375], [810, 525], [900, 525]], { label: ['by program', 'name'], cardA: '0..*', cardB: '0..*', seg: 1 });
rel(d, [[1150, 315], [1240, 315], [1240, 165], [1330, 165]], { label: 'uses', cardA: '0..*', cardB: '0..1', seg: 1 });
rel(d, [[1150, 345], [1330, 345]], { label: ['draws', 'with'], cardA: '0..*', cardB: '0..1' });
rel(d, [[1150, 375], [1240, 375], [1240, 525], [1330, 525]], { label: 'needs', cardA: '0..*', cardB: '0..*', seg: 1 });
legend(d, 40, 800, [['app', 'vuretro concept'], ['store', 'Stored data'], ['down', 'Third-party or downloaded'], ['line', 'relation, read from first to second']]);
finish(d, 'er-domain-windows', 845);
