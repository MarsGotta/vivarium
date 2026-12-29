// gdd:roots-1 roots-2 roots-3 roots-4 roots-5 roots-6 roots-7
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { choosePlace, editInput, inRoots, MALFORMED, NORA, openProperty, openRoot, openRootView, ROOTS } from '../support/roots.mjs';
import { bytes, frontMatterFields, makeSpace, removeSpace, splitBranch, text } from '../support/space.mjs';
import { closeWork, eventually, openView, openWork, page, type } from '../support/ui.mjs';

const rows = (browser) => browser.execute(() => [...document.querySelectorAll('.root-row')].map((row) => row.textContent.trim()));
// A property is written in its detail (P6, E134).
const role = 'vv-property-panel ki-textarea';
const roleText = (browser) => browser.execute((selector) => document.querySelector(selector)?.value ?? null, role);
const openRole = async (browser) => {
  await openRoot(browser, 'Nora Vance');
  await openProperty(browser, 'Papel');
};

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
  // The properties are read beside the text: the card is there once the last of them is.
  const card = await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('Miró el agua.') && value.includes('Vigila el puerto'), {
    message: 'the root prose below its card',
  });
  for (const value of ['Personaje', 'Nora Vance', 'Nora', 'Firme', 'Papel', 'Miró el agua.']) assert.ok(card.includes(value), value);
  assert.ok(card.indexOf('Papel') < card.indexOf('Miró el agua.'));
  // The page shows the properties that say something (E134).
  assert.ok(card.includes('Vigila el puerto'));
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

// Saving a root turns its old fields into properties (brief of P6, «Raíces en OKF»; E134 saves by itself): the comment of a turned
// line is kept on its own line at the end of the header.
const turnedNora = (before, value) => before
  .replace(/x-vivarium-role: .*\n/, '')
  .replace('x-other-tool: "kept exactly"\n', `x-other-tool: "kept exactly"\nx-vivarium-properties:\n  - name: Papel\n    holds: text\n    values:\n      - value: ${value}\n# keep this comment\n`);
test('roots-3 · the two-second store save preserves every byte outside the edit', () => inRoots(async (browser, space) => {
  await openRole(browser);
  const before = text(space, NORA);
  await editInput(browser, role, 'Custodia el puerto');
  assert.equal(text(space, NORA), before);
  const expected = turnedNora(before, 'Custodia el puerto');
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
  await openRole(browser);
  const original = await eventually(() => roleText(browser), Boolean, { message: 'what the file says' });
  assert.equal(original, 'Primera línea\nSegunda línea');
  await editInput(browser, role, `${original}.`);
  const expected = turnedNora(before, '|-\n          Primera línea\n          Segunda línea.');
  await eventually(() => text(space, NORA), (source) => source === expected, { message: 'the edited scalar still has its newline' });
}));

test('roots-3 · an outside edit can be reloaded and leaves the workspace usable', () => inRoots(async (browser, space) => {
  await openRole(browser);
  const outside = text(space, NORA).replace('Vigila el puerto', 'Organiza la guardia');
  writeFileSync(path.join(space, NORA), outside);
  await editInput(browser, role, 'Cuida el puerto');
  const action = 'Descartar mis cambios y recargar';
  await eventually(() => page(browser, 'find', action, 'editor'), (hits) => hits.length > 0, { message: 'conflict offers to reload' });
  await page(browser, 'click', action, 'editor');
  await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('Organiza la guardia'), { message: 'the page reloaded the outside value' });
  await openRoot(browser, 'Iris Calloway');
  assert.equal(text(space, NORA), outside);
}));

const SECRET = `${ROOTS}/secrets/letters.md`;
const LATER = 'branches/ep3-harvest-festival/ch-05-iris/part-2.md';

async function openSecret(browser) {
  await editInput(browser, 'ki-input[label="Buscar raíces"]', 'cartas');
  await openRoot(browser, 'Las cartas');
  await openProperty(browser, 'Quién lo sabe');
}

/** Picks since when, in the card of one person of «Quién lo sabe». */
const sinceFor = (browser, person, part) => eventually(() => browser.execute((person, part) => {
  const card = [...document.querySelectorAll('vv-knows-editor .person')].find((one) => one.querySelector('.name')?.textContent.trim() === person);
  const menu = card?.querySelector('vv-since-menu ki-menu');
  if (!menu?.open) {
    card?.querySelector('vv-since-menu ki-button')?.click();
    return false;
  }
  const item = [...menu.querySelectorAll('ki-menu-item')].find((one) => one.textContent.trim() === part);
  item?.shadowRoot?.querySelector('[part~=item]')?.click();
  return Boolean(item);
}, person, part), Boolean, { message: `since ${part} for ${person}` });

test('roots-3 · changing since when one person knows, and adding another, writes only that (E28, E138)', () => inRoots(async (browser, space) => {
  await openSecret(browser);
  await sinceFor(browser, 'Nora Vance', '5 (II)');
  const changed = await eventually(() => text(space, SECRET), (source) => source.includes(`since: ../../${LATER}`), { message: 'the chosen since' });
  assert.match(changed, /who: \.\.\/characters\/nora-vance\.md\n +value: knows\n +since: \.\.\/\.\.\/branches\/ep3-harvest-festival\/ch-05-iris\/part-2\.md/);
  assert.match(changed, /who: \.\.\/characters\/iris-calloway\.md\n +value: not-yet\n(?! +since)/, 'the other one is as it was');
  await eventually(() => browser.execute(() => {
    const editor = document.querySelector('vv-knows-editor');
    const menu = editor?.querySelector(':scope > ki-menu');
    if (!menu?.open) {
      [...editor?.querySelectorAll('ki-button') ?? []].find((one) => one.textContent.trim() === 'Alguien más')?.click();
      return false;
    }
    const item = [...menu.querySelectorAll('ki-menu-item')].find((one) => one.textContent.trim() === 'Quien lee');
    item?.shadowRoot?.querySelector('[part~=item]')?.click();
    return Boolean(item);
  }), Boolean, { message: '«Alguien más»' });
  await eventually(() => text(space, SECRET), (source) => /who: reader\n +value: not-yet/.test(source), { message: 'the added person' });
}));

test('roots-3 · typed edits save after a pause and flush on navigation and close', () => inRoots(async (browser, space) => {
  await openRole(browser);
  const before = text(space, NORA);
  const started = Date.now();
  await editInput(browser, role, 'Cuida el faro');
  assert.equal(text(space, NORA), before, 'typing does not write immediately');
  await eventually(() => text(space, NORA), (source) => source === turnedNora(before, 'Cuida el faro'), { message: 'saved while the detail is open' });
  assert.ok(Date.now() - started >= 1700);
  await editInput(browser, role, 'Cuida el muelle');
  await openRoot(browser, 'Iris Calloway');
  assert.equal(text(space, NORA), turnedNora(before, 'Cuida el muelle'), 'opening another root flushes the change');
  await openRole(browser);
  await editInput(browser, role, 'Cuida la lonja');
  await closeWork(browser);
  assert.equal(text(space, NORA), turnedNora(before, 'Cuida la lonja'));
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
  }, { location: undefined, atmosphere: undefined, visitors: undefined, events: undefined, sources: '[]' }); // E134: born in the new format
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
  await eventually(() => text(space, NORA), (source) => source === turnedNora(before.replace('[Nora]', '[Nora, "La guardiana"]'), 'Vigila el puerto'), { message: 'only the alias entry appended' });
}));

// The author, 29 December 2026: «I can add an alias but I cannot delete it».
test('roots-5b · an alias is taken off with its own button, and only its name leaves the file', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  const before = text(space, NORA);
  const chips = () => browser.execute(() => [...document.querySelectorAll('.alias-chip')].map((chip) => chip.textContent.trim()));
  const add = async (name) => {
    await page(browser, 'click', 'Añadir alias', 'editor');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('input[aria-label="Alias"]'))), Boolean, { message: 'the alias input to appear' });
    await editInput(browser, 'input[aria-label="Alias"]', name, true);
  };
  await add('La guardiana');
  await eventually(() => text(space, NORA), (source) => source.includes('[Nora, "La guardiana"]'), { message: 'the alias is in the file' });
  await page(browser, 'click', 'Quitar La guardiana', 'editor');
  await eventually(() => text(space, NORA), (source) => source === turnedNora(before, 'Vigila el puerto'), { message: 'the file as it was, without the alias' });
  assert.deepEqual(await chips(), ['Nora']);
  assert.equal(await browser.execute(() => document.activeElement?.getAttribute('aria-label')), 'Añadir alias', 'the keyboard goes on from the next button');
  // Added and taken off before it is saved, and put back after taking it off.
  await add('Vance');
  await page(browser, 'click', 'Quitar Vance', 'editor');
  await page(browser, 'click', 'Quitar Nora', 'editor');
  await eventually(() => text(space, NORA), (source) => /^x-vivarium-alias: \[\]/m.test(source), { message: 'no other name left' });
  assert.deepEqual(await chips(), []);
  await add('Nora');
  await eventually(() => text(space, NORA), (source) => /^x-vivarium-alias: \[("?)Nora\1\]/m.test(source), { message: 'the name is back' });
  assert.deepEqual(await chips(), ['Nora']);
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
  // Decided on 24 December 2026: «Mapa» is in the bar of every place, and opens on the root that is open.
  assert.doesNotMatch(card, /Abrir en el mapa|Preguntar a la IA/);
  const bar = await page(browser, 'shownText', 'titleBar');
  assert.match(bar, /Mapa/);
  assert.match(bar, /Preguntar a la IA/);
  await choosePlace(browser);
  const step = await page(browser, 'shownText', 'editor');
  // RaizNueva heads a new root with its template and its state (P6, E134).
  assert.match(step, /Lugar/);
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
    await openView(browser, 'Mapa');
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
    (text) => /Conexiones/i.test(text), { message: 'the connections of the root' });
  assert.match(aside, /Nora e Iris|Las cartas|Iris/);
  await browser.execute(() => [...document.querySelectorAll('.root-row')].find((item) => item.textContent.trim() === 'Nora Vance')
    .dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true })));
  const menu = await eventually(() => browser.execute(() => document.querySelector('.root-context')?.innerText ?? ''),
    (text) => text.includes('Ver en el Mapa'), { message: 'the root context menu' });
  assert.match(menu, /Preguntar a la IA sobre Nora Vance/);
  // Owner decision of 2026-12-11 (R1, R2): the menu offers the new relation and marking the root obsolete, as MenusRaices draws.
  assert.match(menu, /Nueva relación desde Nora Vance…/);
  assert.match(menu, /Marcar como obsoleta…/);
}));
