// gdd:roots-1 roots-2 roots-3 roots-4 roots-5 roots-6 roots-7
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { choosePlace, editInput, inRoots, MALFORMED, NORA, openRoot, openRootView, ROOTS } from '../support/roots.mjs';
import { bytes, frontMatterFields, makeSpace, removeSpace, splitBranch, text } from '../support/space.mjs';
import { closeWork, eventually, openWork, page, type } from '../support/ui.mjs';

const rows = (browser) => browser.execute(() => [...document.querySelectorAll('.root-row')].map((row) => row.textContent.trim()));
const role = 'textarea[aria-label="Papel"]';

test('roots-1 · roots are grouped in kit order and search matches names and aliases', () => inRoots(async (browser) => {
  const groups = await browser.execute(() => [...document.querySelectorAll('.root-group .group-name')].map((group) => group.textContent.trim()));
  // Corrected for R58 of the design review: the kit lists its root types in the order PropLateral draws them.
  assert.deepEqual(groups, ['Personajes', 'Relaciones', 'Lugares', 'Objetos', 'Secretos']);
  assert.deepEqual(await rows(browser), ['Iris Calloway', 'Nora Vance', 'Nora e Iris', 'El puerto', 'La nota', 'unreadable', 'Las cartas']);
  const search = 'ki-input[label="Buscar raíces"]';
  await editInput(browser, search, 'pap');
  await eventually(() => rows(browser), (names) => names.join() === 'La nota', { message: 'a match by alias' });
  await editInput(browser, search, 'callo');
  await eventually(() => rows(browser), (names) => names.join() === 'Iris Calloway', { message: 'a match by name' });
}));

test('roots-2 · a root opens with its kit fields above its free text', () => inRoots(async (browser) => {
  await openRoot(browser, 'Nora Vance');
  const card = await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('Miró el agua.'), {
    message: 'the root prose below its card',
  });
  for (const value of ['Personaje', 'Nora Vance', 'Nora', 'Firme', 'Papel', 'Miró el agua.']) assert.ok(card.includes(value), value);
  assert.ok(card.indexOf('Papel') < card.indexOf('Miró el agua.'));
  assert.equal(await browser.execute(() => document.querySelector('textarea[aria-label="Papel"]').value), 'Vigila el puerto');
  // A relationship (PropRelacion, fix pass R24 and R70) draws its fields as the page itself: its two people joined by a line with
  // its label, its other names under them and its text below, with no card.
  await openRoot(browser, 'Nora e Iris');
  // The two people are drawn once the engine has read who the relationship joins.
  const relation = await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('Guardan el mismo recuerdo.') && value.includes('La marea entre ellas'), {
    message: 'the relation prose below its people',
  });
  for (const value of ['Relación', 'Firme', 'Nora', 'Iris', 'La marea entre ellas', 'Ellas dos', 'Guardan el mismo recuerdo.']) assert.ok(relation.includes(value), value);
  assert.ok(relation.indexOf('La marea entre ellas') < relation.indexOf('Guardan el mismo recuerdo.'));
  assert.equal(await browser.execute(() => document.querySelector('vv-root-pane dl.vv-fields')), null, 'no card on a relationship');
}));

test('roots-3 · the two-second store save preserves every byte outside the edit', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  const before = text(space, NORA);
  await editInput(browser, role, 'Custodia el puerto');
  assert.equal(text(space, NORA), before);
  const expected = before.replace("'Vigila el puerto'", "'Custodia el puerto'");
  const started = Date.now();
  await eventually(() => text(space, NORA), (source) => source === expected, { message: 'only the role value changed' });
  assert.ok(Date.now() - started >= 1700);
  await eventually(() => page(browser, 'editor'), (value) => value.blocks.some((block) => block.text === 'Miró el agua.'), {
    message: 'the root prose editor to be ready',
  });
  await page(browser, 'caret', -1, 'end');
  await type(browser, ' Volvió.');
  await eventually(() => text(space, NORA), (source) => source === expected.replace('Miró el agua.', 'Miró el agua. Volvió.'), { message: 'only the final paragraph changed' });
}));

test('roots-3 · editing a decoded multiline scalar keeps its line break', () => inRoots(async (browser, space) => {
  const before = text(space, NORA).replace("'Vigila el puerto'", '"Primera línea\\nSegunda línea"');
  writeFileSync(path.join(space, NORA), before);
  await openRoot(browser, 'Nora Vance');
  const original = await browser.execute((selector) => document.querySelector(selector).value, role);
  assert.equal(original, 'Primera línea\nSegunda línea');
  await editInput(browser, role, `${original}.`);
  const expected = before.replace('"Primera línea\\nSegunda línea"', '"Primera línea\\u000ASegunda línea."');
  await eventually(() => text(space, NORA), (source) => source === expected, { message: 'the edited scalar still has its newline' });
}));

test('roots-3 · an outside edit can be reloaded and leaves the workspace usable', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  const outside = text(space, NORA).replace('Vigila el puerto', 'Organiza la guardia');
  writeFileSync(path.join(space, NORA), outside);
  await editInput(browser, role, 'Cuida el puerto');
  const action = 'Descartar mis cambios y recargar';
  await eventually(() => page(browser, 'find', action, 'editor'), (hits) => hits.length > 0, { message: 'conflict offers to reload' });
  await page(browser, 'click', action, 'editor');
  await eventually(() => browser.execute((selector) => document.querySelector(selector)?.value, role), (value) => value === 'Organiza la guardia', { message: 'the editor reloaded the outside value' });
  await openRoot(browser, 'Iris Calloway');
  assert.equal(text(space, NORA), outside);
}));

test('roots-3 · the author can edit a structured cell and add a row', () => inRoots(async (browser, space) => {
  const file = `${ROOTS}/secrets/letters.md`;
  const before = text(space, file);
  await editInput(browser, 'ki-input[label="Buscar raíces"]', 'cartas');
  await openRoot(browser, 'Las cartas');
  await page(browser, 'click', 'Editar Nora Vance', 'editor');
  const since = '/branches/ep3-harvest-festival/ch-05-iris/part-2.md';
  await editInput(browser, '.record-form input[name="1"]', since);
  await page(browser, 'click', 'Guardar', 'editor');
  const changed = before.replace('since: ../../branches/ep3-harvest-festival/ch-05-iris/part-1.md', `since: "${since}"`);
  await eventually(() => text(space, file), (source) => source === changed, { message: 'only the chosen cell changed' });
  await page(browser, 'click', 'Añadir a Quién lo sabe', 'editor');
  await editInput(browser, '.record-form input[name="0"]', '/roots/characters/iris-calloway.md');
  await page(browser, 'click', 'Guardar', 'editor');
  const appended = changed.replace('x-vivarium-unknown-by:', '  - {"who": "/roots/characters/iris-calloway.md"}\nx-vivarium-unknown-by:');
  await eventually(() => text(space, file), (source) => source === appended, { message: 'only the new record was appended' });
}));

test('roots-3 · switching between rows with the same value saves only the edited row', () => inRoots(async (browser, space) => {
  const file = `${ROOTS}/secrets/letters.md`;
  const before = text(space, file)
    .replace(/    since: .*\n/, '    since: always # first\n  - who: ../characters/iris-calloway.md\n    since: always # second\n')
    .replace('x-vivarium-unknown-by: [../characters/iris-calloway.md]', 'x-vivarium-unknown-by: []');
  writeFileSync(path.join(space, file), before);
  await editInput(browser, 'ki-input[label="Buscar raíces"]', 'cartas');
  await openRoot(browser, 'Las cartas');
  await page(browser, 'click', 'Editar Nora Vance', 'editor');
  const cell = '.record-form input[name="1"]';
  const since = '/branches/ep3-harvest-festival/ch-05-iris/part-2.md';
  await editInput(browser, cell, since);
  await page(browser, 'click', 'Editar Iris Calloway', 'editor');
  const second = await browser.execute((selector) => document.querySelector(selector).value, cell);
  await page(browser, 'click', 'Guardar', 'editor');
  assert.equal(second, 'always', 'the second row opens with its own value');
  await closeWork(browser);
  assert.equal(text(space, file), before.replace('always # first', `"${since}" # first`));
}));

// A relationship's members are no longer a row of a card (PropRelacion, fix pass R70), so the structured list edited first is the
// secret's «Quién no»; the scenario is the same: a pause saves it, opening another root and closing the work flush it.
test('roots-3 · structured edits save after a pause and flush on navigation and close', () => inRoots(async (browser, space) => {
  const secret = `${ROOTS}/secrets/letters.md`;
  const search = 'ki-input[label="Buscar raíces"]';
  await editInput(browser, search, 'cartas');
  await openRoot(browser, 'Las cartas');
  const before = text(space, secret);
  const place = '/roots/places/harbour.md';
  const member = '.record-form input[name="0"]';
  await page(browser, 'click', 'Editar Iris Calloway', 'editor');
  const started = Date.now();
  await editInput(browser, member, place);
  assert.equal(text(space, secret), before, 'typing does not write immediately');
  const saved = before.replace('[../characters/iris-calloway.md]', `["${place}"]`);
  await eventually(() => text(space, secret), (source) => source === saved, { message: 'the structured cell saves while the editor is open' });
  assert.ok(Date.now() - started >= 1700);

  const back = '../characters/iris-calloway.md';
  await editInput(browser, member, back);
  await editInput(browser, search, 'nora');
  await openRoot(browser, 'Nora Vance');
  const flushed = saved.replace(place, back);
  assert.equal(text(space, secret), flushed, 'opening another root flushes the change');

  await editInput(browser, search, 'cartas');
  await openRoot(browser, 'Las cartas');
  await page(browser, 'click', 'Editar Nora Vance', 'editor');
  await editInput(browser, '.record-form input[name="1"]', 'always');
  await closeWork(browser);
  assert.equal(text(space, secret), flushed.replace(/    since: .*/, '    since: "always"'));
}));

test('roots-4 · a named Place opens as an OKF draft created by the author', () => inRoots(async (browser, space) => {
  await choosePlace(browser);
  await editInput(browser, 'input[aria-label="Nombre de la raíz"]', 'Casa de Iris', true);
  const file = `${ROOTS}/places/casa-de-iris.md`;
  const source = await eventually(() => {
    try { return text(space, file); } catch (error) { if (error.code !== 'ENOENT') throw error; return ''; }
  }, Boolean, { message: 'the new root to be written in the kit folder' });
  const fields = frontMatterFields(splitBranch(Buffer.from(source)).frontMatter);
  assert.equal(fields.type, 'Place');
  assert.equal(fields.title, 'Casa de Iris');
  assert.equal(fields.status, 'draft');
  assert.match(fields.generated, /by: "human:author"/);
  assert.ok(fields.generated.includes('at: "2026-12-10"'), fields.generated);
  assert.deepEqual({
    location: fields['x-vivarium-location'],
    atmosphere: fields['x-vivarium-atmosphere'],
    visitors: fields['x-vivarium-visitors'],
    events: fields['x-vivarium-events-here'],
    sources: fields.sources,
  }, { location: '', atmosphere: '', visitors: '', events: '', sources: '[]' });
  await openRootView(browser, 'Casa de Iris');
  assert.ok((await page(browser, 'shownText', 'editor')).includes('Cómo se siente estar ahí'));
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists, { message: 'the new root editor is ready' });
  await page(browser, 'caret', -1, 'end');
  await type(browser, 'X', { gap: 0 });
  await page(browser, 'shortcut', 'z');
  await openRoot(browser, 'Nora Vance');
  assert.equal(text(space, file), source, 'undoing the first edit before saving leaves the template byte-identical');
}, { env: { VIVARIUM_DEBUG_NOW: '2026-12-10T12:30:00+01:00' } }));

test('roots-5 · adding an alias only changes the alias value', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  const before = text(space, NORA);
  await page(browser, 'click', 'Añadir alias', 'editor');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('input[aria-label="Alias"]'))), Boolean, {
    message: 'the alias input to appear',
  });
  await editInput(browser, 'input[aria-label="Alias"]', 'La guardiana', true);
  await eventually(() => text(space, NORA), (source) => source === before.replace('[Nora]', '[Nora, "La guardiana"]'), { message: 'only the alias entry appended' });
}));

test('roots-6 · a marked malformed root opens read-only without any write', () => inRoots(async (browser, space) => {
  const before = bytes(space, MALFORMED);
  assert.equal(await browser.execute(() => document.querySelector('.root-row[title="No se puede leer la cabecera"]').textContent.trim()), 'unreadable');
  await openRoot(browser, 'unreadable');
  assert.match(await page(browser, 'shownText', 'editor'), /No sabemos qué tipo de raíz es/);
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-root-pane [contenteditable="true"], vv-root-pane input').length), 0);
  await openRoot(browser, 'Nora Vance');
  assert.deepEqual(bytes(space, MALFORMED), before);
}));

test('roots-7 · the navigator, card and new-root step show the available actions', () => inRoots(async (browser) => {
  await openRoot(browser, 'Nora Vance');
  const card = await page(browser, 'shownText', 'editor');
  // Fix pass R69: the head offers «+ Alias» once; its accessible name still says what it does.
  assert.match(card, /\bAlias\b/);
  assert.ok((await page(browser, 'find', 'Añadir alias', 'editor')).length > 0);
  // mentions-5 now provides the Mentions section. roots-7 still hides the pending root features.
  // Owner decision of 2026-12-11: a drawn part is shown whenever the app already has what it needs. The map and the chat exist,
  // so the root card offers both; Enlaces and Historial appear when the map draws a line or the file has versions.
  // Shell round: the bar of a root carries both actions, and the card no longer repeats them.
  assert.doesNotMatch(card, /Abrir en el mapa|Preguntar a la IA/);
  const bar = await page(browser, 'shownText', 'titleBar');
  assert.match(bar, /Ver en el mapa/);
  assert.match(bar, /Preguntar a la IA/);
  await choosePlace(browser);
  const step = await page(browser, 'shownText', 'editor');
  assert.match(step, /plantilla de Narrativa larga/);
  assert.match(step, /Cómo se siente estar ahí/);
  // Owner decision of 2026-12-11 (R3): the button the canvas draws is there, disabled until an AI is connected.
  assert.match(step, /Pedir a la IA que la rellene/);
}));

test('roots-7 · the root card opens its place on the map and asks the AI with the root named, sending nothing (owner decision of 2026-12-11)', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  const fake = fakeClaude({ review: 'ok' });
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    const { browser } = app;
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await openRoot(browser, 'Nora Vance');
    await page(browser, 'click', 'Preguntar a la IA', 'titleBar');
    const composer = await eventually(() => browser.execute(() => document.querySelector('vv-chat-composer ki-prompt-input')?.value ?? null),
      (value) => value?.startsWith('Sobre «Nora Vance»'), { message: 'the composer to name the root' });
    assert.equal(composer, 'Sobre «Nora Vance»: ');
    await page(browser, 'click', 'Ver en el mapa', 'titleBar');
    await eventually(() => browser.execute(() => document.querySelector('vv-map .vv-node button.selected')?.textContent.trim() ?? null),
      (name) => name === 'Nora Vance', { message: 'the map to open with Nora Vance selected' });
  } finally {
    try {
      await app?.close();
    } finally {
      fake.close();
      removeSpace(space);
    }
  }
});

test('roots-7 · the root card lists the lines the map draws to it and its context menu offers the map and the AI', () => inRoots(async (browser) => {
  await openRoot(browser, 'Nora Vance');
  const aside = await eventually(() => browser.execute(() => document.querySelector('vv-root-connections')?.innerText ?? ''),
    (text) => /Enlaces|Relaciones/i.test(text), { message: 'the connections of the root' });
  assert.match(aside, /Nora e Iris|Las cartas|Iris/);
  await browser.execute(() => [...document.querySelectorAll('.root-row')].find((item) => item.textContent.trim() === 'Nora Vance')
    .dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true })));
  const menu = await eventually(() => browser.execute(() => document.querySelector('.root-context')?.innerText ?? ''),
    (text) => text.includes('Ver en el mapa'), { message: 'the root context menu' });
  assert.match(menu, /Preguntar a la IA sobre Nora Vance/);
  // Owner decision of 2026-12-11 (R1, R2): the menu offers the new relation and marking the root obsolete, as MenusRaices draws.
  assert.match(menu, /Nueva relación desde Nora Vance…/);
  assert.match(menu, /Marcar como obsoleta…/);
}));
