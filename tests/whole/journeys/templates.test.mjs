// The templates of a work (P26): changing a root's template, editing one, changing what a property holds, making,
// duplicating and removing templates, and a root whose template the work does not know.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { NORA, ROOTS, inRoots, openRoot, unfoldRootTypes } from '../support/roots.mjs';
import { text } from '../support/space.mjs';
import { eventually, expandAll, openBranch, page } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const WORK = 'tidewater';
const template = (name) => `${WORK}/templates/${name}.md`;

const shown = (browser, selector) => browser.execute((selector) => document.querySelector(selector)?.innerText.replace(/\s+/g, ' ').trim() ?? null, selector);
/** Presses the first element at `selector` that says `words`. */
const click = (browser, selector, words = '') => eventually(() => browser.execute((selector, words) => {
  const found = [...document.querySelectorAll(selector)].find((one) => !words || one.textContent.replace(/\s+/g, ' ').trim().includes(words));
  found?.click();
  return Boolean(found);
}, selector, words), Boolean, { message: `${selector} ${words}` });
/** Writes in a field and leaves it, as the author does. */
const write = (browser, host, words) => eventually(() => browser.execute((host, words) => {
  const found = document.querySelector(host);
  const input = found?.shadowRoot?.querySelector('input, textarea');
  if (!input) return false;
  input.focus();
  input.value = words;
  input.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, data: words }));
  input.blur();
  found.dispatchEvent(new FocusEvent('focusout', { bubbles: true }));
  return true;
}, host, words), Boolean, { message: `a field at ${host}` });
const press = (browser, key, options = {}) => browser.execute((key, options) => {
  let at = document.activeElement;
  while (at?.shadowRoot?.activeElement) at = at.shadowRoot.activeElement;
  (at ?? document.body).dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, composed: true, cancelable: true, ...options }));
}, key, options);
const side = 'nav[aria-label="Navegador del árbol"]';
const file = (space, name, ok, message) => eventually(() => (existsSync(path.join(space, name)) ? text(space, name) : null), ok, { message });
/** The window's title, which its component draws, and then its words. */
const dialog = (browser) => browser.execute(() => {
  const open = document.querySelector('vv-template-dialogs ki-dialog');
  return open ? `${open.getAttribute('heading') ?? open.heading} ${open.innerText}`.replace(/\s+/g, ' ').trim() : null;
});
const inDialog = async (browser, words) => click(browser, 'vv-template-dialogs ki-dialog ki-button', words);
const toast = (browser) => shown(browser, 'vv-notices ki-toast');
const takeBack = (browser) => click(browser, 'vv-notices ki-toast ki-button', 'Deshacer');

const rowNames = (browser) => browser.execute(() => [...document.querySelectorAll('vv-property-list .row button.name')].map((one) => one.textContent.trim()));

async function openTemplates(browser) {
  await page(browser, 'click', 'Añadir raíz o grupo', 'navigator');
  await click(browser, '.root-menu button', 'Editar las plantillas…');
  await eventually(() => shown(browser, 'vv-template-list h1'), Boolean, { message: 'the list of templates' });
}

async function openEditor(browser, title) {
  await openTemplates(browser);
  await click(browser, 'vv-template-list button.pt-r b', title);
  await click(browser, 'vv-template-list aside ki-button', 'Abrir');
  await eventually(() => shown(browser, 'vv-template-editor h1'), (value) => value === title, { message: `the editor of ${title}` });
}

const names = (browser, group) => browser.execute((group) => [...document.querySelectorAll(`vv-property-rows [data-group="${group}"] [data-name]`)].map((one) => one.dataset.name), group);
/** Opens a property's detail, and waits for it to be that one: the one that was open stays until then. */
async function openProperty(browser, name) {
  await click(browser, 'vv-property-rows button.name', name);
  await eventually(() => shown(browser, 'vv-property-detail h2'), (value) => value === name, { message: `the detail of ${name}` });
}

/** Gives a root's file the properties named, as text, before the app reads it. */
function withProperties(space, name, values, type = null) {
  const at = path.join(space, name);
  const lines = Object.entries(values).map(([key, value]) => `  - name: ${key}\n    holds: text\n    values:\n      - value: '${value}'\n`).join('');
  let source = readFileSync(at, 'utf8').replace('---\n', `---\nx-vivarium-properties:\n${lines}`);
  if (type) source = source.replace(/^type: .*$/m, `type: ${type}`);
  writeFileSync(at, source);
}

const person = (name, extra = '') => `---\ntype: Character\ntitle: ${name}\n${extra}---\n`;

test('E143 · another template says first what the root gains and keeps, keeps what is written and can be taken back', () => inRoots(async (browser, space) => {
  withProperties(space, NORA, { Edad: '31', 'Cómo habla': 'corto y seco' });
  await openRoot(browser, 'Iris Calloway');
  await openRoot(browser, 'Nora Vance');
  const before = text(space, NORA);
  await click(browser, 'vv-template-name button.name');
  await click(browser, 'vv-template-name ki-menu-item', 'Cambiar de plantilla…');
  await click(browser, 'vv-template-switch button.vv-chip', 'Colectivo');
  const told = await eventually(() => dialog(browser), (value) => /Conserva/.test(value ?? ''), { message: 'what it gains and keeps' });
  assert.match(told, /Gana .*Quién está/);
  assert.match(told, /Conserva .*Edad/);
  assert.match(told, /Cómo habla/);
  assert.equal(text(space, NORA), before, 'nothing changes before she accepts');
  await inDialog(browser, 'Cambiar');
  const after = await file(space, NORA, (source) => /^type: Group$/m.test(source), 'the other template');
  assert.ok(after.includes("'31'") && after.includes('corto y seco'), after);
  await eventually(() => rowNames(browser), (rows) => rows.includes('Edad') && rows.includes('Cómo habla'), { message: 'both on the page' });
  await takeBack(browser);
  await file(space, NORA, (source) => source === before, 'as it was');
}));

/** Goes to a part while `slow` holds back the answer to a change, and sees that the part is still there once it has come. */
async function goesToAPartMeanwhile(browser) {
  await eventually(() => answersHeld(browser), (held) => held > 0, { message: 'the change on its way' });
  await page(browser, 'click', 'Ramas', 'navigator');
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await eventually(() => answersHeld(browser), (held) => held === 0, { message: 'the change made' });
  await sleep(1000);
  assert.equal((await page(browser, 'editor')).title, 'Parte (II)', 'the part stays in the centre');
}

test('E143 · «Deshacer» does not bring the root back over the part she has gone to while it is taken back', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  const before = text(space, NORA);
  await click(browser, 'vv-template-name button.name');
  await click(browser, 'vv-template-name ki-menu-item', 'Cambiar de plantilla…');
  await click(browser, 'vv-template-switch button.vv-chip', 'Colectivo');
  await eventually(() => dialog(browser), (value) => /Conserva/.test(value ?? ''), { message: 'what it gains and keeps' });
  await inDialog(browser, 'Cambiar');
  await file(space, NORA, (source) => /^type: Group$/m.test(source), 'the other template');
  await slow(browser, 'undo_template_change', 4000);
  await takeBack(browser);
  await goesToAPartMeanwhile(browser);
  assert.equal(text(space, NORA), before, 'and the root is as it was');
}));

test('E144 · a property taken out of a template stays where it was written, and the order is that of every root', () => inRoots(async (browser, space) => {
  const iris = `${ROOTS}/characters/iris-calloway.md`;
  withProperties(space, NORA, { Edad: '31', 'Cómo es': 'alta' });
  withProperties(space, iris, { Edad: '19' });
  await openEditor(browser, 'Personaje');
  const shownBefore = await names(browser, 'shown');
  assert.ok(shownBefore.indexOf('Edad') < shownBefore.indexOf('Cómo es'), shownBefore.join());
  // With the keyboard: ↵ lifts it by its grip, an arrow moves it and ↵ leaves it there.
  await browser.execute(() => document.querySelector('vv-property-rows [data-name="Cómo es"] .grip').focus());
  await press(browser, 'Enter');
  await press(browser, 'ArrowUp');
  await press(browser, 'Enter');
  await eventually(() => names(browser, 'shown'), (order) => order.indexOf('Cómo es') === order.indexOf('Edad') - 1, { message: 'moved with the keyboard' });
  await file(space, template('character'), (source) => source.indexOf('name: Cómo es') < source.indexOf('name: Edad'), 'kept in the template');
  // By dragging it into the group below, it no longer shows when a root is made.
  await browser.execute(() => {
    const row = document.querySelector('vv-property-rows [data-name="Qué esconde"]');
    const offered = document.querySelector('vv-property-rows [data-group="offered"]');
    offered.scrollIntoView({ block: 'center' });
    const under = offered.getBoundingClientRect();
    const from = row.getBoundingClientRect();
    const send = (target, type, x, y) => target.dispatchEvent(new PointerEvent(type, { bubbles: true, composed: true, button: 0, clientX: x, clientY: y }));
    send(row, 'pointerdown', from.left + 60, from.top + 5);
    send(document, 'pointermove', from.left + 60, under.bottom - 3);
    send(document, 'pointerup', from.left + 60, under.bottom - 3);
  });
  await eventually(() => names(browser, 'offered'), (order) => order.includes('Qué esconde'), { message: 'dragged to the other group' });
  await openRoot(browser, 'Nora Vance');
  await eventually(() => rowNames(browser), (rows) => rows.indexOf('Cómo es') === rows.indexOf('Edad') - 1, { message: 'the same order on the root' });
  await openEditor(browser, 'Personaje');
  await openProperty(browser, 'Edad');
  await click(browser, 'vv-property-detail ki-button', 'Quitar de la plantilla');
  const said = await eventually(() => toast(browser), Boolean, { message: 'what it says' });
  assert.match(said, /«Edad» ya no está en la plantilla\. Se queda en las 2 raíces que la tienen/);
  assert.ok(!(await names(browser, 'shown')).includes('Edad'));
  assert.ok(text(space, NORA).includes("'31'") && text(space, iris).includes("'19'"), 'what was written stays');
  await openRoot(browser, 'Nora Vance');
  await eventually(() => rowNames(browser), (rows) => rows.includes('Edad'), { message: 'a property of this root alone' });
}));

test('E145 · changing what a property holds says how many link by themselves and changes nothing until she accepts', () => inRoots(async (browser, space) => {
  const homes = { 'nora-vance': 'Casa del faro', 'iris-calloway': 'la lonja', theo: 'La posada', lena: 'en un barco', maren: 'con su tía' };
  for (const [slug, name] of [['casa-del-faro', 'Casa del faro'], ['la-lonja', 'La lonja'], ['la-posada', 'La posada']]) {
    writeFileSync(path.join(space, `${ROOTS}/places/${slug}.md`), `---\ntype: Place\ntitle: ${name}\n---\n`);
  }
  for (const name of ['theo', 'lena', 'maren']) {
    writeFileSync(path.join(space, `${ROOTS}/characters/${name}.md`), person(name));
  }
  for (const [slug, home] of Object.entries(homes)) withProperties(space, `${ROOTS}/characters/${slug}.md`, { 'Dónde vive': home });
  await openEditor(browser, 'Personaje');
  // The template says text here, as a work whose property was made as text does.
  await openProperty(browser, 'Dónde vive');
  await click(browser, 'vv-property-detail vv-holds-chips button', 'Texto');
  await click(browser, 'vv-template-confirm ki-button', 'Cambiar');
  await file(space, template('character'), (source) => /name: Dónde vive\n\s+holds: text\n/.test(source), 'held as text');
  await eventually(() => dialog(browser), (value) => value === null, { message: 'the window closes' });
  await eventually(() => shown(browser, 'vv-property-detail button.vv-chip[aria-pressed="true"]'), (value) => value === 'Texto', { message: 'the detail shows it' });
  const before = Object.keys(homes).map((slug) => text(space, `${ROOTS}/characters/${slug}.md`));
  await click(browser, 'vv-property-detail vv-holds-chips button', 'Otra raíz');
  const asked = await eventually(() => dialog(browser), Boolean, { message: 'the question' });
  assert.match(asked, /«Dónde vive» pasa a guardar otra raíz/);
  assert.match(asked, /5 personajes ya la tienen escrita\./);
  assert.match(asked, /3 se enlazan solas/);
  assert.match(asked, /2 se quedan como texto hasta que las enlaces\./);
  assert.deepEqual(Object.keys(homes).map((slug) => text(space, `${ROOTS}/characters/${slug}.md`)), before, 'nothing changes yet');
  await inDialog(browser, 'Cambiar');
  await file(space, NORA, (source) => source.includes('../places/casa-del-faro.md'), 'linked');
  assert.ok(text(space, `${ROOTS}/characters/lena.md`).includes('en un barco'), 'what names no place stays as written');
  // With nobody having it written, she is not asked.
  await openProperty(browser, 'Qué se juega');
  await click(browser, 'vv-property-detail vv-holds-chips button', 'Lista');
  await file(space, template('character'), (source) => /name: Qué se juega\n\s+holds: list\n/.test(source), 'changed at once');
  assert.equal(await dialog(browser), null);
}));

test('E146 · a template is made as a copy, keeps its own course, and removing one leaves its roots blank with everything', () => inRoots(async (browser, space) => {
  await openTemplates(browser);
  await click(browser, 'vv-template-list header ki-button', 'Nueva plantilla');
  await write(browser, 'vv-template-name-dialog ki-input.name', 'Lugar');
  await eventually(() => dialog(browser), (value) => /Ya hay una plantilla «Lugar»\./.test(value) && /Abrir «Lugar»/.test(value) && !/Crear/.test(value), { message: 'a repeated name' });
  await write(browser, 'vv-template-name-dialog ki-input.name', 'Sospechoso');
  await write(browser, 'vv-template-name-dialog ki-input.group', 'Sospechosos');
  await eventually(() => browser.execute(() => {
    const select = document.querySelector('vv-template-name-dialog ki-select');
    select.value = 'Character';
    select.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  }), Boolean);
  await inDialog(browser, 'Crear');
  const made = await file(space, template('sospechoso'), (source) => source.includes('Cómo habla'), 'the copy');
  assert.match(made, /x-vivarium-group: Sospechosos/);
  await eventually(() => shown(browser, 'vv-template-list'), (value) => /Tuyas .*Sospechoso/.test(value), { message: 'under «Tuyas»' });
  assert.match(await eventually(() => toast(browser), Boolean), /Plantilla creada/);
  // Changing the first one afterwards leaves the copy as it was.
  await openEditor(browser, 'Personaje');
  await openProperty(browser, 'Edad');
  await click(browser, 'vv-property-detail ki-button', 'Quitar de la plantilla');
  await file(space, template('character'), (source) => !source.includes('name: Edad'), 'taken out of the first');
  assert.equal(text(space, template('sospechoso')), made);

  // One no root uses goes without a question, and comes back.
  await openEditor(browser, 'Sospechoso');
  await click(browser, '#vv-template-more');
  await click(browser, 'vv-template-editor ki-menu-item', 'Eliminar la plantilla…');
  await eventually(() => Promise.resolve(existsSync(path.join(space, template('sospechoso')))), (there) => !there, { message: 'removed' });
  assert.equal(await dialog(browser), null, 'no question');
  await takeBack(browser);
  await file(space, template('sospechoso'), (source) => source === made, 'back');

  // One in use asks, and its roots become blank with everything.
  const iris = `${ROOTS}/characters/iris-calloway.md`;
  const body = text(space, iris).split('---\n')[2];
  await openEditor(browser, 'Personaje');
  await click(browser, '#vv-template-more');
  await click(browser, 'vv-template-editor ki-menu-item', 'Eliminar la plantilla…');
  const asked = await eventually(() => dialog(browser), Boolean, { message: 'the question' });
  assert.match(asked, /¿Eliminar la plantilla Personaje\?/);
  assert.match(asked, /Las 2 raíces que la usan pasan a En blanco y conservan todo lo escrito\./);
  await inDialog(browser, 'Eliminar');
  const blanked = await file(space, iris, (source) => /^type: Root$/m.test(source), 'blank');
  assert.ok(blanked.endsWith(body) && blanked.includes('La vigía'), blanked);
  assert.match(text(space, NORA), /Vigila el puerto/);
  await eventually(() => shown(browser, side), (value) => /Sin plantilla/i.test(value), { message: 'grouped without a template' });
  await unfoldRootTypes(browser);
  await eventually(() => shown(browser, side), (value) => /Sin plantilla/i.test(value) && !/Personajes/i.test(value), { message: 'grouped without a template' });
  await openRoot(browser, 'Nora Vance');
}));

test('navigation-3 · «Atrás» passes over a template deleted since', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await openEditor(browser, 'Colectivo');
  await click(browser, '#vv-template-more');
  await click(browser, 'vv-template-editor ki-menu-item', 'Eliminar la plantilla…');
  await eventually(() => Promise.resolve(existsSync(path.join(space, template('group')))), (there) => !there, { message: 'removed' });
  await eventually(() => shown(browser, 'vv-template-list h1'), Boolean, { message: 'back on the list' });
  await page(browser, 'click', 'Atrás', 'titleBar');
  await eventually(() => shown(browser, 'vv-root-head'), (value) => /Nora Vance/.test(value ?? ''), { message: 'one «Atrás» to the root she came from' });
}));

test('E147 · a root of a template the work does not know opens as blank, offers one and keeps what it does not understand', () => inRoots(async (browser, space) => {
  const harbour = `${ROOTS}/places/harbour.md`;
  writeFileSync(path.join(space, harbour), text(space, harbour).replace('type: Place', 'type: Song\nx-other: kept'));
  await openRoot(browser, 'El puerto');
  await eventually(() => shown(browser, 'main'), (value) => /Elegir plantilla/.test(value) && /En blanco/.test(value), { message: 'the unknown template' });
  const said = await browser.execute(() => document.querySelector('vv-unknown-template ki-alert')?.getAttribute('heading') ?? document.querySelector('vv-unknown-template ki-alert')?.heading);
  assert.equal(said, 'No sabemos qué plantilla usa');
  const health = await shown(browser, 'footer');
  assert.ok(!/error/i.test(health), health);
  await click(browser, '#vv-choose-template');
  await click(browser, 'vv-unknown-template ki-menu-item', 'Lugar');
  const source = await file(space, harbour, (value) => /^type: Place$/m.test(value), 'a template chosen');
  assert.match(source, /x-other: kept/);
}));

test('E147 · the template chosen for such a root does not bring it back over the part she has gone to meanwhile', () => inRoots(async (browser, space) => {
  const harbour = `${ROOTS}/places/harbour.md`;
  writeFileSync(path.join(space, harbour), text(space, harbour).replace('type: Place', 'type: Song'));
  await openRoot(browser, 'El puerto');
  await click(browser, '#vv-choose-template');
  await slow(browser, 'change_root_template', 4000);
  await click(browser, 'vv-unknown-template ki-menu-item', 'Lugar');
  await goesToAPartMeanwhile(browser);
  assert.match(text(space, harbour), /^type: Place$/m);
}));

test('P26 · the «+» offers the four most used, the rest under «Más plantillas», and only the groups with a root show', () => inRoots(async (browser) => {
  await page(browser, 'click', 'Añadir raíz o grupo', 'navigator');
  const menu = await eventually(() => shown(browser, '.root-menu'), (value) => /Más plantillas/.test(value ?? ''), { message: 'the menu' });
  assert.match(menu, /^Nueva raíz (\S+ ){4}Más plantillas › En blanco Nuevo grupo Editar las plantillas…$/i);
  await click(browser, '.root-menu button', 'Más plantillas');
  await eventually(() => shown(browser, '.root-menu'), (value) => /^Más plantillas · /i.test(value) && /Colectivo/.test(value), { message: 'the rest' });
  const groups = await shown(browser, side);
  assert.ok(/Personajes/i.test(groups) && !/Colectivos|Referencias/i.test(groups), groups);
}));

test('P26 · in the templates the keyboard walks the rows, opens a detail, closes it and takes back with ⌘Z', () => inRoots(async (browser, space) => {
  await openTemplates(browser);
  await browser.execute(() => document.querySelector('vv-template-list button.pt-r').focus());
  await press(browser, 'ArrowDown');
  await press(browser, 'ArrowUp');
  await press(browser, 'Enter', { metaKey: true });
  await eventually(() => shown(browser, 'vv-template-editor h1'), (value) => value === 'Personaje', { message: '⌘↵ opens it' });
  await openProperty(browser, 'Edad');
  await eventually(() => shown(browser, 'vv-property-detail h2'), (value) => value === 'Edad');
  await press(browser, 'Escape');
  await eventually(() => shown(browser, 'vv-property-detail h2'), (value) => value === null, { message: 'esc closes' });
  await openProperty(browser, 'Edad');
  await click(browser, 'vv-property-detail ki-button', 'Quitar de la plantilla');
  await file(space, template('character'), (source) => !source.includes('name: Edad'), 'taken out');
  await press(browser, 'z', { metaKey: true });
  await file(space, template('character'), (source) => source.includes('name: Edad'), 'taken back');
}));
