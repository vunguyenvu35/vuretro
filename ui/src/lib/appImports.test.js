// APP-IMPORTS-1: every handler App.svelte passes by name to an `api.on*` listener must be imported or declared in its
// script. A missing one is a ReferenceError inside onMount that stops every listener after it and the gamepad navigation.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const src = (f) => readFileSync(fileURLToPath(new URL(f, import.meta.url)), 'utf8');

/** The instance script of a Svelte component (not `<script module>`). */
function instanceScript(svelte) {
  const m = svelte.match(/<script(?![^>]*\bmodule\b)[^>]*>([\s\S]*?)<\/script>/);
  return m ? m[1] : '';
}

/** The names a script binds at its top: imports (default, named, aliased, namespace), functions, const/let/var. */
function boundNames(script) {
  const names = new Set();
  for (const [, clause] of script.matchAll(/import\s+([\s\S]*?)\s+from\s+['"][^'"]+['"]/g)) {
    const braces = clause.match(/\{([\s\S]*?)\}/);
    if (braces) {
      for (const part of braces[1].split(',')) {
        const p = part.trim();
        if (!p) continue;
        const alias = p.match(/\bas\s+([A-Za-z_$][\w$]*)$/);
        names.add(alias ? alias[1] : p);
      }
    }
    const ns = clause.match(/\*\s+as\s+([A-Za-z_$][\w$]*)/);
    if (ns) names.add(ns[1]);
    const def = clause.replace(/\{[\s\S]*?\}/, '').replace(/\*\s+as\s+[A-Za-z_$][\w$]*/, '').replace(/,/g, ' ').trim();
    if (/^[A-Za-z_$][\w$]*$/.test(def)) names.add(def);
  }
  for (const [, n] of script.matchAll(/\bfunction\s*\*?\s*([A-Za-z_$][\w$]*)\s*\(/g)) names.add(n);
  for (const [, n] of script.matchAll(/\b(?:const|let|var)\s+([A-Za-z_$][\w$]*)\s*=/g)) names.add(n);
  return names;
}

/** The bare names passed as the handler of an `api.on*(...)` call (inline arrow functions are skipped). */
function listenerHandlers(script) {
  return [...script.matchAll(/\bapi\s*\.\s*(on[A-Z]\w*)\s*\(\s*([A-Za-z_$][\w$]*)\s*\)/g)].map(([, event, name]) => ({ event, name }));
}

/** The handlers that are neither imported nor declared. */
function unboundHandlers(svelte) {
  const script = instanceScript(svelte);
  const bound = boundNames(script);
  return listenerHandlers(script).filter((h) => !bound.has(h.name));
}

test('the check sees a handler that is used but not imported, and accepts it once imported (aliased too)', () => {
  const broken = `<script>\n  import { a } from './x.js';\n  import { api } from './api.js';\n  api.onThing(handler).then(() => {});\n</script>`;
  assert.deepEqual(unboundHandlers(broken), [{ event: 'onThing', name: 'handler' }]);
  const fixed = broken.replace("import { a }", 'import { a, handler }');
  assert.deepEqual(unboundHandlers(fixed), []);
  const aliased = broken.replace("import { a }", 'import { a, h as handler }');
  assert.deepEqual(unboundHandlers(aliased), []);
  const declared = broken.replace('</script>', 'function handler() {}\n</script>');
  assert.deepEqual(unboundHandlers(declared), []);
  // an inline arrow function is not a name to look up
  assert.deepEqual(unboundHandlers(`<script>\n  api.onThing((x) => x);\n</script>`), []);
});

test('App.svelte: every handler passed by name to an api.on* listener is imported or declared (APP-IMPORTS-1)', () => {
  const app = src('../App.svelte');
  const handlers = listenerHandlers(instanceScript(app));
  // the check has something to look at: the named handlers of the shell are there
  assert.ok(handlers.some((h) => h.name === 'handleMenu'), 'api.onMenu(handleMenu) not found: the pattern no longer matches App.svelte');
  assert.deepEqual(unboundHandlers(app), [], 'handlers used in App.svelte but never imported or declared');
});

test('App.svelte imports onPreparing and onPrepared from the store that exports them', () => {
  const app = instanceScript(src('../App.svelte'));
  const store = src('./store.svelte.js');
  for (const name of ['onPreparing', 'onPrepared']) {
    assert.match(store, new RegExp(`export (async )?function ${name}\\(`), `store.svelte.js no longer exports ${name}`);
    const line = app.match(/import\s*\{([^}]*)\}\s*from\s*'\.\/lib\/store\.svelte\.js'/);
    assert.ok(line, 'App.svelte has no named import from ./lib/store.svelte.js');
    assert.ok(line[1].split(',').map((s) => s.trim()).includes(name), `${name} is not imported from ./lib/store.svelte.js`);
  }
});
