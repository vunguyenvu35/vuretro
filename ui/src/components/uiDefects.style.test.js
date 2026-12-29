// DEF-DSPEC-01, 02, 04 and DEF-RESHOOT-03, 04: the style rules behind the targets of docs/03-design/SET-13/screen-spec.md 7c and
// docs/03-design/STO-18/screen-spec.md 7c. Read from the parsed <style> of each component (no DOM here);
// the pixels, the scrolling and the ellipsis itself are measured on a render.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { parse } from 'svelte/compiler';

const read = (name) => readFileSync(new URL(`./${name}.svelte`, import.meta.url), 'utf8');

/** Every rule of a component's <style>, in source order: { selector, media, decl }. */
function rules(source) {
  const list = [];
  const walk = (nodes, media) => {
    for (const n of nodes) {
      if (n.type === 'Atrule' && n.name === 'media') walk(n.block.children, n.prelude.replace(/\s+/g, ''));
      if (n.type !== 'Rule') continue;
      const decl = Object.fromEntries(n.block.children.filter((d) => d.type === 'Declaration').map((d) => [d.property, d.value.trim()]));
      for (const s of n.prelude.children) list.push({ selector: source.slice(s.start, s.end).trim(), media, decl });
    }
  };
  walk(parse(source, { modern: true }).css.children, null);
  return list;
}

/** What the rules of exactly this selector give; the later one wins. `reduce`: with prefers-reduced-motion on. */
function style(component, selector, { reduce = false } = {}) {
  const hit = rules(read(component)).filter((r) => r.selector === selector && (r.media === null || (reduce && r.media === '(prefers-reduced-motion:reduce)')));
  assert.ok(hit.length, `${component}: no rule for ${selector}`);
  return Object.assign({}, ...hit.map((r) => r.decl));
}

test('DEF-DSPEC-01: the strip line is inside the box that scrolls, so the 2 px bar over it is not clipped (T-SET-1..5)', () => {
  const strip = style('Settings', '.tabs');
  assert.equal(strip['border-bottom'], undefined, 'a border is outside the area overflow-x: auto shows');
  assert.equal(strip['padding-bottom'], '1px');
  assert.equal(strip['box-shadow'], 'inset 0 -1px var(--border)');
  assert.equal(strip['overflow-x'], 'auto');
  assert.equal(strip['scrollbar-width'], 'none');
  const bar = style('Settings', ".tabs button[aria-selected='true']::after");
  assert.equal(bar.height, '2px');
  assert.equal(bar.bottom, '-1px');
  assert.deepEqual([bar.left, bar.right, bar.background], ['10px', '10px', 'var(--accent)']);
});

test('DEF-DSPEC-02: with normal motion only the preview changes, to 250 ms (T-SET-8..11, T-STO-1, T-STO-2)', () => {
  assert.equal(style('Settings', '.monitor').transition, 'width .25s cubic-bezier(.3,.8,.2,1)');
  assert.equal(style('Settings', '.thumb').transition, 'transform .25s cubic-bezier(.3,.8,.2,1)');
  assert.equal(style('Settings', '.seg button').transition, 'color .2s');
  assert.equal(style('Settings', '.switch').transition, 'background .2s, border-color .2s');
  assert.equal(style('Settings', '.switch span').transition, 'transform .22s cubic-bezier(.3,.8,.2,1), background .2s');
  assert.equal(style('ScopedSettingsEditor', '.switch span').transition, 'transform .15s, background .15s');
  assert.equal(style('ConfirmDialog', '.scrim').animation, 'fade .15s ease-out');
  assert.equal(style('ConfirmDialog', '.dialog').animation, 'rise .2s cubic-bezier(.3, .8, .2, 1)');
});

test('DEF-DSPEC-02: with reduced motion none of the listed parts moves (T-SET-8..11, T-STO-1, T-STO-2)', () => {
  const reduce = true;
  for (const s of ['.monitor', '.thumb', '.seg button', '.switch', '.switch span']) assert.equal(style('Settings', s, { reduce }).transition, 'none', s);
  assert.equal(style('ScopedSettingsEditor', '.switch span', { reduce }).transition, 'none');
  for (const s of ['.scrim', '.dialog']) assert.equal(style('ConfirmDialog', s, { reduce }).animation, 'none', s);
});

test('DEF-DSPEC-04: a long name in Disk space is one line cut with an ellipsis, and its title has all of it (T-STO-9, T-STO-13)', () => {
  const name = style('Storage', '.t.small.cut');
  assert.deepEqual([name['white-space'], name.overflow, name['text-overflow']], ['nowrap', 'hidden', 'ellipsis']);
  const [, title, text] = /<div class="t small"[^>]* title=\{([^}]+)\}>\{([^}]+)\}<\/div>/.exec(read('Storage')) ?? [];
  assert.ok(title, 'the name has a title');
  assert.equal(title, text, 'the title is the shown label, uncut');
});

test('DEF-DSPEC-04: the fixed labels of "Can be cleaned" wrap and are never cut; every other group is cut (T-STO-15)', () => {
  assert.match(read('Storage'), /<div class="t small" class:cut=\{g\.key !== 'cleanable'\}/);
  const base = style('Storage', '.t.small');
  assert.deepEqual([base['white-space'], base.overflow, base['text-overflow']], [undefined, undefined, undefined]);
});

test('DEF-DSPEC-04: the confirmation box wraps a name without spaces (T-STO-14)', () => {
  assert.equal(style('ConfirmDialog', 'h2')['overflow-wrap'], 'anywhere');
});

// docs/03-design/BACKUP-SYSTEM-1/screen-spec.md 3c "Fit"; the places are measured by ui-shots settings:data:backup-question, -long and -fits
test('VBK-21: only the message of a question gives way in a low window, and it fades while there is more', () => {
  const dialog = style('ConfirmDialog', '.dialog');
  assert.deepEqual([dialog.display, dialog['flex-direction'], dialog['max-height']], ['flex', 'column', 'calc(100vh - 48px)']);
  assert.equal(style('ConfirmDialog', '.dialog > *').flex, 'none');
  const msg = style('ConfirmDialog', '.dialog > .msg');
  assert.deepEqual([msg.flex, msg['min-height'], msg['overflow-y']], ['0 1 auto', '0', 'auto']);
  assert.equal(msg.width, '100%', 'as wide as before, also when it is short');
  assert.match(style('ConfirmDialog', '.msg.more')['mask-image'], /#000 calc\(100% - 24px\), transparent/);
});

// Targets: docs/03-design/SET-13/screen-spec.md 7d
test('DEF-RESHOOT-03: the preview glow fades on every side; its box and colour stay (T-SET-13..17)', () => {
  const glow = style('Settings', '.glow');
  assert.equal(glow.background, 'radial-gradient(50% 30% at 50% 21%, color-mix(in srgb, var(--brand-magenta) 28%, transparent), transparent 70%)');
  assert.deepEqual([glow.position, glow.inset, glow.height], ['absolute', 'auto 0 -40% 0', '70%']);
});

test('DEF-RESHOOT-04: "Applies to" starts 26 px under the Controls intro; the card Settings shares is unchanged (T-CTL-1..3)', () => {
  assert.equal(style('Controls', '.head')['margin-bottom'], '26px');
  assert.equal(style('ScopeBar', '.scope').margin, '4px 0 20px');
});
