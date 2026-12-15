// Source of er-data-dictionary-game-files.svg. Run: node docs/assets/diagrams/er-data-dictionary-game-files.mjs
// Content mirrors DATA-DICTIONARY.md section 18 (entity relationships, part 2: files kept per game). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram, entity, rel, title, legend, finish } from './diagram-kit-seq.mjs';
const d = new Diagram(880, 0, 'Data dictionary: files kept per game (entity relationships)',
  'One library entry can have a game override (overrides.json, key is the file stem), game controls (controls/games/stem.json), a macro set (macros.json, key is the lower-case stem), save files (saves/stem.srm, .stateN, .stateauto), cover files (covers/name.png, .art, .icon) and a core cheats file (cheats/stem.cht).');
title(d, 'Data dictionary, part 2: the files kept for one game');
const W = 220;
entity(d, 'app', 40, 130, W, 'LIBRARY_ENTRY', [], 620);
const T = [
  ['OVERRIDE_GAME', ['overrides.json games,', 'key = stem'], '0..1'],
  ['CONTROLS_GAME', ['controls/games/', 'stem.json'], '0..1'],
  ['MACRO_SET', ['macros.json,', 'key = lower stem'], '0..1'],
  ['SAVE_FILE', ['saves/stem.srm', '.stateN .stateauto'], '0..*'],
  ['COVER_FILE', ['covers/name.png', '.art .icon'], '0..*'],
  ['CORE_CHEATS', ['cheats/stem.cht'], '0..1'],
];
T.forEach(([name, label, card], i) => {
  const y = 130 + i * 110;
  entity(d, 'store', 560, y, W, name);
  rel(d, [[260, y + 35], [560, y + 35]], { label, cardA: '1', cardB: card });
});
legend(d, 40, 810, [['store', 'Stored on disk'], ['app', 'Found by scanning'], ['line', 'relation, read from first to second']]);
finish(d, 'er-data-dictionary-game-files', 855);
