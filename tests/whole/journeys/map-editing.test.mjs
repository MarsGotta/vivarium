// gdd:map-edit-1 map-edit-2 map-edit-3 map-edit-4 map-edit-5 map-edit-6 map-edit-8
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { sizeViewport } from '../support/design-page.mjs';
import { inMaps, nodes, openMap, write } from '../support/maps.mjs';
import { chooseFromNodeMenu } from '../support/root-actions.mjs';
import { editInput } from '../support/roots.mjs';
import { eventually, page } from '../support/ui.mjs';

const TIDEWATER = 'tidewater';
const HOUSE = `${TIDEWATER}/roots/places/house.md`;
const BELL = `${TIDEWATER}/roots/objects/bell.md`;
const PART = `${TIDEWATER}/branches/ep3-harvest-festival/ch-05-iris/part-2.md`;
const DRAFT = 'type: Branch\nx-vivarium-level: part\nx-vivarium-order: 2\nstatus: draft';

const read = (space, file) => readFileSync(path.join(space, file), 'utf8');

/** Presses a node and drags it onto another, the way a pointer does (the first press, a move, the release). */
function drag(browser, from, to) {
  return browser.execute((from, to) => {
    const node = (name) => [...document.querySelectorAll('vv-map .vv-node button')].find((button) => button.textContent.trim() === name);
    const centre = (name) => {
      const box = node(name).getBoundingClientRect();
      return { clientX: box.left + box.width / 2, clientY: box.top + box.height / 2 };
    };
    const init = (name) => ({ bubbles: true, cancelable: true, pointerId: 7, isPrimary: true, button: 0, buttons: 1, pointerType: 'mouse', ...centre(name) });
    node(from).dispatchEvent(new PointerEvent('pointerdown', init(from)));
    document.dispatchEvent(new PointerEvent('pointermove', init(to)));
    document.dispatchEvent(new PointerEvent('pointerup', init(to)));
  }, from, to);
}

/** The lines of the map that join two roots, with the kind and the words each is drawn with. */
function lines(browser, a, b) {
  return browser.execute((a, b) => {
    const wanted = [a, b].sort().join('|');
    return [...document.querySelectorAll('vv-map svg [data-from]')]
      .filter((line) => [line.dataset.from, line.dataset.to].sort().join('|') === wanted)
      .map((line) => {
        const label = document.querySelector(`vv-map .vv-edge-label[data-edge="${line.id}"]`);
        return { id: line.id, kind: line.getAttribute('class').split(' ')[0], label: label?.textContent.trim() ?? null };
      });
  }, a, b);
}

/** Presses a line of the map, as a pointer does on the wide invisible stroke that follows it. */
function pressLine(browser, id) {
  return browser.execute((id) => document.querySelector(`vv-map [data-hit="${id}"]`).dispatchEvent(new MouseEvent('click', { bubbles: true })), id);
}

const panel = (browser) => browser.execute(() => {
  const aside = document.querySelector('vv-map-edge aside');
  return aside && aside.innerText.replace(/\s+/g, ' ').trim();
});

const withMap = (run, extra) => inMaps(async (browser, space) => {
  await sizeViewport(browser, 1440, 900);
  await openMap(browser);
  return run(browser, space);
}, undefined, extra);

/** Draws the map around one root: the view that draws every line of a root, its links to places and secrets included. */
async function around(browser, name) {
  await chooseFromNodeMenu(browser, name, 'only');
  await eventually(() => browser.execute(() => document.querySelector('vv-map .vv-node button.centre')?.textContent.trim()), (centre) => centre === name, { message: `the map around ${name}` });
}

/** Presses «Etiqueta en el mapa» Enter, the way the panel saves the words of a line. */
const confirmLabel = (browser) => browser.execute(() => document.querySelector('vv-map-edge ki-input').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));

/** Two scenes where La campana and Theo coincide, and two where Casa de Nora and Iris do (unpublished, so they can change). */
const SCENES = [
  'La campana sonó. Theo levantó la vista.', '* * *',
  'La campana calló. Theo bajó los escalones.', '* * *',
  'Casa de Nora estaba a oscuras. Iris encendió la lámpara.', '* * *',
  'Casa de Nora olía a humo. Iris abrió la ventana.',
].join('\n\n');
const withScenes = (space) => write(space, PART, DRAFT, SCENES);

test('map-edit-1 · dragging a place onto a character asks for the words and keeps the line in the place', () => withMap(async (browser, space) => {
  const before = read(space, HOUSE);
  await drag(browser, 'Casa de Nora', 'Iris');
  await eventually(() => page(browser, 'find', 'Guardar enlace', 'panel'), (hits) => hits.length > 0, { message: 'the words of the new line' });
  const chips = await browser.execute(() => [...document.querySelectorAll('vv-map-link [role=group] ki-button')].map((chip) => chip.textContent.trim()));
  assert.deepEqual(chips, ['vive aquí', 'la visita', 'trabaja aquí'], 'the words a place usually takes');
  await page(browser, 'click', 'la visita', 'panel');
  await page(browser, 'click', 'Guardar enlace', 'panel');
  const drawn = await eventually(() => lines(browser, 'Casa de Nora', 'Iris'), (found) => found.some((line) => line.label === 'la visita'), { message: 'the labelled line' });
  assert.equal(drawn.find((line) => line.label === 'la visita').kind, 'labelled');
  const after = read(space, HOUSE);
  assert.equal(after, before.replace('x-vivarium-visitors: ../characters/nora.md\n', 'x-vivarium-visitors: ../characters/nora.md\nx-vivarium-links: [{"to": "/roots/characters/iris.md", "label": "la visita"}]\n'));
  assert.ok((await nodes(browser)).includes('Casa de Nora'), 'the author stayed on the map');
}));

test('map-edit-1 · a link can start from the node card with «Vincular con…» and a picker', () => withMap(async (browser, space) => {
  await chooseFromNodeMenu(browser, 'La campana', 'link');
  await eventually(() => page(browser, 'find', 'Guardar enlace', 'panel'), (hits) => hits.length > 0, { message: 'the panel to link' });
  assert.equal(await page(browser, 'isDisabled', 'Guardar enlace', 'panel'), true, 'no one chosen yet');
  await browser.execute(() => {
    const select = document.querySelector('vv-map-link ki-select');
    select.value = 'roots/characters/theo.md';
    select.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await editInput(browser, 'vv-map-link ki-input', 'lo busca');
  await eventually(() => page(browser, 'isDisabled', 'Guardar enlace', 'panel'), (disabled) => disabled === false, { message: 'the character chosen' });
  await page(browser, 'click', 'Guardar enlace', 'panel');
  await eventually(() => lines(browser, 'La campana', 'Theo'), (found) => found.some((line) => line.label === 'lo busca'), { message: 'the new line' });
  assert.match(read(space, BELL), /x-vivarium-links: \[\{"to": "\/roots\/characters\/theo.md", "label": "lo busca"\}\]/);
}));

test('map-edit-2 · the scenes suggest a dashed line with their count, accepting asks for the words and dismissing is remembered', () => withMap(async (browser, space) => {
  const suggested = (a, b) => lines(browser, a, b).then((found) => found.filter((line) => line.kind === 'suggested'));
  // The suggestions stay off until the author asks for them (PropMapa); showing them draws them, hiding them takes them off.
  assert.equal((await suggested('La campana', 'Theo')).length, 0, 'no suggestion is drawn by default');
  await page(browser, 'click', 'Sugerencias de las escenas', 'editor');
  const bell = await eventually(() => suggested('La campana', 'Theo'), (found) => found.length === 1, { message: 'the suggestion for the bell' });
  assert.equal(bell[0].label, '2 escenas');
  assert.equal((await suggested('La campana', 'Iris')).length, 0, 'the bell and Iris are already joined by the bell\'s own field');
  await page(browser, 'click', 'Sugerencias de las escenas', 'editor');
  await eventually(() => suggested('La campana', 'Theo'), (found) => found.length === 0, { message: 'the suggestions hidden' });
  await page(browser, 'click', 'Sugerencias de las escenas', 'editor');
  await eventually(() => suggested('La campana', 'Theo'), (found) => found.length === 1, { message: 'the suggestions back' });
  // Accept: the panel of the line, then the words.
  await pressLine(browser, bell[0].id);
  await eventually(() => panel(browser), (text) => text?.toLowerCase().includes('sugerencia de las escenas') && /Escenas juntas\s*2/.test(text), { message: 'the panel of the suggestion' });
  await page(browser, 'click', 'Aceptar…', 'panel');
  await eventually(() => page(browser, 'find', 'Guardar enlace', 'panel'), (hits) => hits.length > 0, { message: 'the words of the line' });
  await page(browser, 'click', 'lo busca', 'panel');
  await page(browser, 'click', 'Guardar enlace', 'panel');
  await eventually(() => lines(browser, 'La campana', 'Theo'), (found) => found.some((line) => line.label === 'lo busca' && line.kind === 'labelled'), { message: 'the accepted line' });
  assert.equal((await suggested('La campana', 'Theo')).length, 0, 'the suggestion gives way to the line');
  assert.match(read(space, BELL), /x-vivarium-links: \[\{"to": "\/roots\/characters\/theo.md", "label": "lo busca"\}\]/);
  // Dismiss the other one: it is written in the root it starts from and not offered again.
  const house = await suggested('Casa de Nora', 'Iris');
  assert.equal(house.length, 1);
  const before = read(space, HOUSE);
  await pressLine(browser, house[0].id);
  await eventually(() => page(browser, 'find', 'Descartar', 'panel'), (hits) => hits.length > 0, { message: 'the dismissal' });
  await page(browser, 'click', 'Descartar', 'panel');
  await eventually(() => suggested('Casa de Nora', 'Iris'), (found) => found.length === 0, { message: 'the dismissed suggestion to go' });
  assert.equal(read(space, HOUSE), before.replace('x-vivarium-visitors: ../characters/nora.md\n', 'x-vivarium-visitors: ../characters/nora.md\nx-vivarium-dismissed-links: ["/roots/characters/iris.md"]\n'));
}, withScenes));

test('map-edit-3 · a link in the text can be left undrawn and the text is not touched', () => withMap(async (browser, space) => {
  await around(browser, 'Casa de Nora');
  const link = (found) => found.find((line) => line.kind === 'link');
  const found = await eventually(() => lines(browser, 'Casa de Nora', 'Theo'), (items) => Boolean(link(items)), { message: 'the line the text draws' });
  const before = read(space, HOUSE);
  await pressLine(browser, link(found).id);
  await eventually(() => panel(browser), (text) => text?.includes('Enlace escrito en el texto de «Casa de Nora»'), { message: 'where the line comes from' });
  await page(browser, 'click', 'No dibujar', 'panel');
  await eventually(() => lines(browser, 'Casa de Nora', 'Theo'), (items) => !link(items), { message: 'the line to go' });
  const after = read(space, HOUSE);
  assert.equal(after, before.replace('x-vivarium-visitors: ../characters/nora.md\n', 'x-vivarium-visitors: ../characters/nora.md\nx-vivarium-hidden-links: ["/roots/characters/theo.md"]\n'));
  assert.ok(after.includes('[Theo](../characters/theo.md)'), 'the text keeps its link');
}, (space) => write(space, 'tidewater/roots/places/house.md', 'type: Place\ntitle: Casa de Nora\nx-vivarium-visitors: ../characters/nora.md', 'Theo entra por [Theo](../characters/theo.md) la puerta.')));

test('map-edit-4 · two characters get a relationship root with an empty text, or only a labelled line', () => withMap(async (browser, space) => {
  await drag(browser, 'Theo', 'Iris');
  await eventually(() => page(browser, 'find', 'Nueva relación', 'panel'), (hits) => hits.length > 0, { message: 'the choice of a relationship' });
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-map-link [role=group]').length), 0, 'no words are usual between two characters');
  await editInput(browser, 'vv-map-link ki-input', 'primos');
  await page(browser, 'click', 'Nueva relación', 'panel');
  await eventually(() => lines(browser, 'Theo', 'Iris'), (found) => found.some((line) => line.label === 'primos'), { message: 'the relationship on the map' });
  const file = read(space, 'tidewater/roots/relationships/theo-e-iris.md');
  assert.match(file, /x-vivarium-between:\n {2}- \.\.\/characters\/theo\.md\n {2}- \.\.\/characters\/iris\.md\nx-vivarium-label: "primos"/);
  assert.ok(file.endsWith('---\n\n'), 'an empty text, ready to write');
  // The other choice leaves the relationship alone and writes a labelled line.
  await drag(browser, 'Nora Vance', 'Theo');
  await eventually(() => page(browser, 'find', 'Solo un enlace', 'panel'), (hits) => hits.length > 0, { message: 'the choice' });
  await editInput(browser, 'vv-map-link ki-input', 'se ven');
  await page(browser, 'click', 'Solo un enlace', 'panel');
  await eventually(() => lines(browser, 'Nora Vance', 'Theo'), (found) => found.some((line) => line.label === 'se ven' && line.kind === 'labelled'), { message: 'the labelled line' });
  assert.match(read(space, 'tidewater/roots/characters/nora.md'), /x-vivarium-links: \[\{"to": "\/roots\/characters\/theo.md", "label": "se ven"\}\]/);
}));

test('map-edit-5 · the panel of a labelled line edits its words, changes an end and removes it', () => withMap(async (browser, space) => {
  await drag(browser, 'La campana', 'Theo');
  await eventually(() => page(browser, 'find', 'Guardar enlace', 'panel'), (hits) => hits.length > 0, { message: 'the words of the new line' });
  await page(browser, 'click', 'lo busca', 'panel');
  await page(browser, 'click', 'Guardar enlace', 'panel');
  const found = await eventually(() => lines(browser, 'La campana', 'Theo'), (items) => items.some((line) => line.label === 'lo busca'), { message: 'the line' });
  await pressLine(browser, found.find((line) => line.label === 'lo busca').id);
  await eventually(() => panel(browser), (text) => text?.includes('Enlace con etiqueta guardado en «La campana»'), { message: 'the panel' });
  await editInput(browser, 'vv-map-edge ki-input', 'lo esconde');
  await confirmLabel(browser);
  await eventually(() => lines(browser, 'La campana', 'Theo'), (items) => items.some((line) => line.label === 'lo esconde'), { message: 'the new words' });
  assert.match(read(space, BELL), /"label": "lo esconde"/);
  const again = (await lines(browser, 'La campana', 'Theo')).find((line) => line.label === 'lo esconde');
  await pressLine(browser, again.id);
  await eventually(() => page(browser, 'find', 'Quitar enlace', 'panel'), (hits) => hits.length > 0, { message: 'the panel again' });
  await page(browser, 'click', 'Quitar enlace', 'panel');
  await eventually(() => lines(browser, 'La campana', 'Theo'), (items) => items.length === 0, { message: 'the line to go' });
  assert.ok(!read(space, BELL).includes('"label"'), 'no entry is left in the root');
}));

test('map-edit-4 · the map offers «Nueva relación…» with two character pickers and keeps the author on the map', () => withMap(async (browser, space) => {
  // «Nueva relación…» lives in the panel of the root the author points at (PropMapa draws no such button over the drawing).
  await browser.execute(() => [...document.querySelectorAll('vv-map .vv-node button')].find((node) => node.textContent.trim() === 'Theo').dispatchEvent(new PointerEvent('pointerenter')));
  await eventually(() => page(browser, 'find', 'Nueva relación…', 'panel'), (hits) => hits.length > 0, { message: 'the panel of the root' });
  await page(browser, 'click', 'Nueva relación…', 'panel');
  await eventually(() => page(browser, 'find', 'Crear relación', 'dialog'), (hits) => hits.length > 0, { message: 'the dialog with its two pickers' });
  const pickers = await browser.execute(() => [...document.querySelectorAll('dialog ki-select')].map((select) => select.getAttribute('label')));
  assert.deepEqual(pickers, ['Entre', 'Y']);
  const choose = (label, value) => browser.execute((label, value) => {
    const select = document.querySelector(`dialog ki-select[label="${label}"]`);
    select.value = value;
    select.dispatchEvent(new Event('change', { bubbles: true }));
  }, label, value);
  await choose('Entre', 'roots/characters/theo.md');
  await choose('Y', 'roots/characters/iris.md');
  await editInput(browser, 'dialog ki-input[label="Etiqueta"]', 'vecinos');
  await eventually(() => page(browser, 'isDisabled', 'Crear relación', 'dialog'), (disabled) => disabled === false, { message: 'the pair chosen' });
  await page(browser, 'click', 'Crear relación', 'dialog');
  await eventually(() => lines(browser, 'Theo', 'Iris'), (found) => found.some((line) => line.label === 'vecinos'), { message: 'the new line on the map' });
  assert.match(read(space, 'tidewater/roots/relationships/theo-e-iris.md'), /x-vivarium-label: "vecinos"/);
}));

test('map-edit-8 · a relationship is deleted from the panel of its line, with the question of the root menu', () => withMap(async (browser, space) => {
  const relation = 'tidewater/roots/relationships/tide.md';
  const found = await lines(browser, 'Nora Vance', 'Iris');
  await pressLine(browser, found.find((line) => line.kind === 'relationship').id);
  // Archiving and deleting wait in the panel's «⋯» (PropMapa draws neither as a button).
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map-edge #map-edge-more'))), Boolean, { message: 'the panel of the relationship' });
  await browser.execute(() => document.querySelector('vv-map-edge #map-edge-more').click());
  await eventually(() => browser.execute(() => {
    const menu = document.querySelector('vv-map-edge ki-menu');
    const item = menu?.open && [...menu.querySelectorAll('ki-menu-item')].find((row) => row.textContent.trim() === 'Eliminar relación…');
    item?.shadowRoot.querySelector('[part~=item]').click();
    return Boolean(item);
  }), Boolean, { message: 'the delete in «⋯»' });
  const asked = await eventually(() => browser.execute(() => document.querySelector('dialog[open]')?.textContent.replace(/\s+/g, ' ').trim() ?? ''), Boolean, { message: 'the question before deleting' });
  assert.match(asked, /¿Eliminar «La marea»\?/);
  assert.match(asked, /copia en el historial de versiones/);
  assert.ok(existsSync(path.join(space, relation)), 'asking writes nothing');
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, relation)), Boolean, { message: 'the file gone from the disk' });
  await eventually(() => lines(browser, 'Nora Vance', 'Iris'), (items) => !items.some((line) => line.kind === 'relationship'), { message: 'the line to leave the map' });
}));
