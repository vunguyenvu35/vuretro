// DEF-019, DEF-021: wiring of Controls and Macros that a server render cannot show (both wait for their data), read from the
// parsed components. What it does on the real page is checked by scripts/ui-shots.mjs library:windows-macros and library:gone-*.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { parse } from 'svelte/compiler';

const read = (name) => readFileSync(new URL(`./${name}.svelte`, import.meta.url), 'utf8');

/** Every node of the markup with the tests of the {#if} blocks around it. */
function markup(source) {
  const out = [];
  const walk = (node, ifs) => {
    if (Array.isArray(node)) return node.forEach((n) => walk(n, ifs));
    if (!node || typeof node !== 'object') return;
    if (node.type) out.push({ node, ifs });
    const inner = node.type === 'IfBlock' ? [...ifs, source.slice(node.test.start, node.test.end)] : ifs;
    for (const [k, v] of Object.entries(node)) if (k !== 'metadata' && k !== 'parent') walk(v, inner);
  };
  walk(parse(source, { modern: true }).fragment, []);
  return out;
}
const text = (source, n) => source.slice(n.start, n.end);
const attribute = (source, node, name) => text(source, node.attributes.find((a) => a.name === name || a.expression?.name === name) ?? { start: 0, end: 0 });

test('T-CWN-7: the Windows gamepad checkbox is on Controls once, whatever is chosen and connected', () => {
  const source = read('Controls');
  const boxes = markup(source).filter(({ node }) => node.type === 'RegularElement' && text(source, node).startsWith('<label class="pcpads"'));
  assert.equal(boxes.length, 1);
  assert.deepEqual(boxes[0].ifs, ['cfg'], 'only the loading of the page hides it');
  assert.match(text(source, boxes[0].node), /onchange=\{togglePcPads\}/);
});

test('T-CWN-14 to 17 / T-GONE-12: Macros takes its list, its opening choice and what it edits from macros.js', () => {
  const source = read('Macros');
  assert.match(source, /const scopes = \$derived\(macroScopes\(app\.overview\)\);/);
  assert.match(source, /const scope = \$derived\(editedMacroScope\(scopes, choice\)\);/);
  assert.match(source, /choice = openingScope\(app\.overview, app\.selected\);/);
  const [select, ...more] = markup(source).filter(({ node }) => node.type === 'Component' && node.name === 'Select' && attribute(source, node, 'ariaLabel') === 'ariaLabel="Macros for"');
  assert.equal(more.length, 0);
  assert.equal(attribute(source, select.node, 'options'), 'options={scopes}');
  assert.match(text(source, select.node), /bind:value=\{\(\) => scope, \(v\) => \(choice = v\)\}/);
});

test('T-CWN-25: the text beside the Macros list is the hint of macros.js', () => {
  const source = read('Macros');
  const hints = markup(source).filter(({ node }) => node.type === 'ExpressionTag' && text(source, node) === '{macroHint(scope, systemName(sysScope))}');
  assert.equal(hints.length, 1);
  assert.deepEqual(hints[0].ifs, ['cfg']);
});
