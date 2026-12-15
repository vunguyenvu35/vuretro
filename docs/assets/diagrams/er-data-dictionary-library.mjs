// Source of er-data-dictionary-library.svg. Run: node docs/assets/diagrams/er-data-dictionary-library.mjs
// Content mirrors DATA-DICTIONARY.md section 18 (entity relationships, part 1: settings, systems and the library). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, entity, rel, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(1680, 0, 'Data dictionary: settings, systems and the library (entity relationships)',
  'SETTINGS lists native games and refers to systems by id. A SYSTEM, embedded in the binary, has BIOS specs, detects library entries by extension and folder, and can have a system override and system controls. A library entry is remembered by one GAME_META keyed by its path; a native game is remembered by one GAME_META keyed native:id.');
title(d, 'Data dictionary, part 1: settings, systems and the library');
const W = 220;
entity(d, 'store', 40, 210, W, 'SETTINGS', ['bool fetch_art', 'string rom_dir']);
entity(d, 'app', 500, 170, W, 'SYSTEM', ['string id', 'string core', 'string extensions'], 170);
entity(d, 'store', 40, 590, W, 'NATIVE_GAME');
entity(d, 'app', 960, 130, W, 'BIOS_SPEC');
entity(d, 'app', 960, 245, W, 'LIBRARY_ENTRY');
entity(d, 'store', 960, 380, W, 'OVERRIDE_SYSTEM');
entity(d, 'store', 960, 500, W, 'CONTROLS_SYSTEM');
entity(d, 'store', 1420, 215, W, 'GAME_META', ['u64 last_played', 'u64 play_secs', 'bool favorite', 'u64 added_at']);
rel(d, [[260, 255], [500, 255]], { label: ['disabled,', 'hardware_on,', 'cores (by id)'], cardA: '0..*', cardB: '0..*' });
rel(d, [[150, 300], [150, 590]], { label: 'native_games', cardA: '1', cardB: '0..*' });
rel(d, [[720, 195], [760, 195], [760, 165], [960, 165]], { label: 'bios', cardA: '1', cardB: '0..*', seg: 2 });
rel(d, [[720, 280], [960, 280]], { label: ['detected by', 'extension and folder'], cardA: '1', cardB: '0..*' });
rel(d, [[720, 310], [880, 310], [880, 535], [960, 535]], { label: ['controls/', 'system.json'], cardA: '1', cardB: '0..1', seg: 1, labelDy: 58 });
rel(d, [[720, 335], [800, 335], [800, 415], [960, 415]], { label: ['overrides.json', 'systems'], cardA: '1', cardB: '0..1', seg: 1 });
rel(d, [[1180, 280], [1420, 280]], { label: ['library.json', 'key = path'], cardA: '1', cardB: '0..1' });
rel(d, [[260, 625], [1530, 625], [1530, 345]], { label: 'key native:id', cardA: '1', cardB: '0..1', seg: 0 });
legend(d, 40, 710, [['store', 'Stored on disk'], ['app', 'Embedded in the binary or found by scanning'], ['line', 'relation, read from first to second']]);
finish(d, 'er-data-dictionary-library', 755);
