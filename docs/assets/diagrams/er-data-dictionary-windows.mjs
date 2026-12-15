// Source of er-data-dictionary-windows.svg. Run: node docs/assets/diagrams/er-data-dictionary-windows.mjs
// Content mirrors DATA-DICTIONARY.md section 18 (entity relationships, part 3: Windows games and archive staging). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, entity, rel, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1670, 0, 'Data dictionary: Windows games and archive staging (entity relationships)',
  'A PCGAME_ENTRY is a library entry and has one game folder named by its id. The game folder has an optional profile.json, a ready file and a Wine prefix. The ready file names a recipe; the profile names an engine; a recipe is marked by fixes by program. An archive staging folder has one marker.json and is moved by rename into a game folder on success.');
title(d, 'Data dictionary, part 3: Windows games and archive staging');
const W = 240;
entity(d, 'app', 40, 155, W, 'LIBRARY_ENTRY');
entity(d, 'store', 40, 315, W, 'PCGAME_ENTRY', ['string id', 'u64 size']);
entity(d, 'store', 490, 310, W, 'GAME_FOLDER', [], 100);
entity(d, 'store', 940, 125, W, 'PROFILE', ['string renderer', 'string window', 'string windows', 'string engine']);
entity(d, 'store', 940, 325, W, 'READY');
entity(d, 'store', 940, 525, W, 'WINE_PREFIX');
entity(d, 'down', 1390, 155, W, 'ENGINE');
entity(d, 'app', 1390, 305, W, 'RECIPE', ['string id', 'u32 revision', 'string renderer']);
entity(d, 'app', 1390, 525, W, 'FIX');
entity(d, 'store', 490, 705, W, 'ARCHIVE_STAGING');
entity(d, 'store', 940, 665, W, 'STAGING_MARKER', ['u32 v', 'string job', 'u64 started', 'string archive', 'string app'], 150);
rel(d, [[160, 315], [160, 225]], { label: 'is a', cardA: '1', cardB: '1' });
rel(d, [[280, 360], [490, 360]], { label: 'id = folder name', cardA: '1', cardB: '1' });
rel(d, [[730, 335], [830, 335], [830, 190], [940, 190]], { label: 'profile.json', cardA: '1', cardB: '0..1', seg: 1 });
rel(d, [[730, 360], [940, 360]], { label: 'ready', cardA: '1', cardB: '1' });
rel(d, [[730, 385], [830, 385], [830, 560], [940, 560]], { label: 'prefix/', cardA: '1', cardB: '1', seg: 1 });
rel(d, [[1180, 360], [1390, 360]], { label: ['recipe:id,', 'rev-n'], cardA: '0..*', cardB: '0..1' });
rel(d, [[1180, 190], [1390, 190]], { label: 'engine id', cardA: '0..*', cardB: '0..1' });
rel(d, [[1510, 415], [1510, 525]], { label: ['fix id marks', '(by program)'], cardA: '0..*', cardB: '0..*' });
rel(d, [[730, 740], [940, 740]], { label: 'marker.json', cardA: '1', cardB: '1' });
rel(d, [[610, 705], [610, 410]], { label: ['moved by rename', 'on success'], cardA: '0..*', cardB: '0..1' });
legend(d, 40, 870, [['store', 'Stored on disk'], ['app', 'Embedded in the binary or found by scanning'], ['down', 'Downloaded'], ['line', 'relation, read from first to second']]);
finish(d, 'er-data-dictionary-windows', 915);
