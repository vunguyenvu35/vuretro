// Source of test-levels.svg. Run: node docs/assets/diagrams/test-levels.mjs
// Content: docs/05-quality/TEST-PLAN.md section 4 (test levels). Style: docs/03-design/DIAGRAM-STYLE.md
import { Diagram } from './diagram-kit.mjs';
import { writeFileSync } from 'node:fs';
const d = new Diagram(0, 0, 'vuretro test levels and where each runs',
  'Six test levels run from left to right. Four are automated and run on the macOS machine: unit tests with cargo, integration tests and the smoke test with the fake core, UI component tests with node, and headless screenshots of the real built UI. Two are manual and run on one machine: a real window check and a real game check. GitHub CI, which would repeat the Rust and UI checks on macOS, Ubuntu and Windows, is switched off.');
d.heading('Test levels: four automated, two manual, CI off');
d.group(40, 80, 1060, 200, 'Automated, run on the macOS machine (scoped by the decision table)');
d.group(1120, 80, 540, 200, 'Manual, one machine, by the Tester');
const l1 = d.node('step', 70, 130, 230, 120, 'L1 Unit', ['cargo test -p crate', '888 Rust tests']);
const l2 = d.node('step', 330, 130, 230, 120, 'L2 Integration', ['core tests/, smoke.sh', 'with the fake core']);
const l3 = d.node('step', 590, 130, 230, 120, 'L3 UI component', ['node --test', '574 UI and script tests']);
const l4 = d.node('step', 850, 130, 230, 120, 'L4 Headless shots', ['scripts/ui-shots.mjs', 'real UI, mock backend']);
const l5 = d.node('plan', 1150, 130, 230, 120, 'L5 Real window', ['--window-selftest', '--hw-selftest']);
const l6 = d.node('plan', 1410, 130, 230, 120, 'L6 Real game', ['Wine or console game', 'one machine only']);
const ci = d.node('ext', 340, 350, 500, 90, 'GitHub CI on 3 OS: OFF', ['off since 2026-12-07; R-01; Ubuntu, Windows unverified']);
d.connect(l1, l2); d.connect(l2, l3); d.connect(l3, l4); d.connect(l4, l5); d.connect(l5, l6);
d.connect(ci, l2, { dashed: true, from: 't', to: 'b', label: ['would repeat L1 to L3'] });
d.finish([['step', 'Automated level'], ['plan', 'Manual level'], ['ext', 'Switched off'], ['solid', 'Order of work'], ['dashed', 'Not running']]);
writeFileSync(new URL('./test-levels.svg', import.meta.url), d.svg());
