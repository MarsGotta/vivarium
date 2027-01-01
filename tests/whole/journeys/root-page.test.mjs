// The page of a root (P6): its properties with their detail beside them, what is empty out of sight, values that change from
// a part on, connections with no root of their own, and a root with no template the work knows.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { NORA, ROOTS, choosePlace, editInput, inRoots, openProperty, openRoot } from '../support/roots.mjs';
import { text } from '../support/space.mjs';
import { eventually, expandAll, openBranch, page, pressBarView, type, typeAtEnd } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const DRAFT = 'branches/ep3-harvest-festival/ch-05-iris/part-2.md';
const HOUSE = `${ROOTS}/places/casa-de-iris.md`;

/** What the page says in one place; null while it is not drawn. */
const shown = (browser, selector) => browser.execute((selector) => document.querySelector(selector)?.innerText.replace(/\s+/g, ' ').trim() ?? null, selector);
const rows = (browser) => browser.execute(() => [...document.querySelectorAll('vv-property-list .row button.name, vv-draft-rows button.name')].map((one) => one.textContent.trim()));
/** Presses it once it can be pressed: a Kimen button draws itself off for a moment after it is turned on, and a click then is lost. */
const click = (browser, selector, words = '') => eventually(() => browser.execute((selector, words) => {
  const found = [...document.querySelectorAll(selector)].find((one) => !words || one.textContent.trim().includes(words));
  if (found?.hasAttribute('disabled') || found?.shadowRoot?.querySelector('button')?.disabled) return false;
  found?.click();
  return Boolean(found);
}, selector, words), Boolean, { message: `${selector} ${words}` });
/** Writes in a text of the page, as the author types it. */
const write = (browser, host, words) => eventually(() => browser.execute((host, words) => {
  const found = document.querySelector(host);
  const area = found?.shadowRoot?.querySelector('textarea, input') ?? (found?.matches('textarea, input') ? found : null);
  if (!area) return false;
  area.focus();
  area.value = words;
  area.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, data: words }));
  return true;
}, host, words), Boolean, { message: `a field at ${host}` });
const file = (space, name, holds, message) => eventually(() => text(space, name), (source) => source.includes(holds), { message });
const change = (space, name, from, to) => writeFileSync(path.join(space, name), readFileSync(path.join(space, name), 'utf8').replace(from, to));

async function addProperty(browser, name) {
  await click(browser, 'vv-property-list button.vv-chip', 'Añadir una propiedad');
  await click(browser, 'vv-add-property button', name);
}

const focused = (browser) => browser.execute(() => {
  let at = document.activeElement;
  while (at?.shadowRoot?.activeElement) at = at.shadowRoot.activeElement;
  return at?.tagName ?? null;
});

test('E133 · a root of any template, one of a kind the work does not know and a new one carry the same base', () => inRoots(async (browser, space) => {
  change(space, `${ROOTS}/places/harbour.md`, 'type: Place', 'type: Song');
  for (const name of ['Nora Vance', 'El puerto']) {
    await openRoot(browser, name);
    await eventually(() => shown(browser, 'main'), (value) => /Alias/.test(value) && /Conectar/.test(value), { message: `the base of ${name}` });
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-root-line ki-textarea') && document.querySelector('vv-template-name') && document.querySelector('.root-prose .ProseMirror'))), Boolean, { message: `the line, the template and the text of ${name}` });
  }
}));

test('E134 · a new root shows empty what its template marks, saves what is written, and later hides what stayed empty', () => inRoots(async (browser, space) => {
  await choosePlace(browser);
  const marked = await eventually(() => rows(browser), (names) => names.length > 0, { message: 'the marked properties' });
  assert.ok((await browser.execute(() => [...document.querySelectorAll('vv-draft-rows .help')].some((one) => one.textContent.trim()))), 'with their help');
  await editInput(browser, 'input[aria-label="Nombre de la raíz"]', 'Casa de Iris', true);
  await file(space, HOUSE, 'Casa de Iris', 'the new root');
  await click(browser, 'vv-property-list button.name', marked[0]);
  await write(browser, 'vv-property-panel ki-textarea', 'Al final de la calle del faro');
  await file(space, HOUSE, 'Al final de la calle del faro', 'saved by itself');
  const foot = await shown(browser, 'vv-root-fill');
  assert.ok(foot?.includes('Se guarda sola.') && foot.includes('Pedir a la IA que la rellene'), 'the foot of a new root stays once it has a file');
  assert.equal(await shown(browser, 'vv-root-mentions'), null, 'no empty «Menciones»');
  await openRoot(browser, 'Nora Vance');
  await openRoot(browser, 'Casa de Iris');
  await eventually(() => rows(browser), (names) => names.length === 1 && names[0] === marked[0], { message: 'only what is filled' });
  assert.ok(!(await shown(browser, 'vv-root-fill')), 'left and opened again, it is a root like the others');
  await click(browser, 'vv-property-list button.vv-chip', 'Añadir una propiedad');
  const waiting = await eventually(() => shown(browser, 'vv-add-property'), Boolean, { message: 'the list of missing ones' });
  for (const name of marked.slice(1)) assert.ok(waiting.includes(name), name);
}));

test('E135 · a property of the template is added with the cursor in it and leaves the missing ones', () => inRoots(async (browser) => {
  await openRoot(browser, 'Nora Vance');
  await addProperty(browser, 'Qué se juega');
  await eventually(() => rows(browser), (names) => names.includes('Qué se juega'), { message: 'on the card' });
  await eventually(() => focused(browser), (tag) => tag === 'TEXTAREA', { message: 'the cursor inside' });
  await click(browser, 'vv-property-list button.vv-chip', 'Añadir una propiedad');
  const missing = await eventually(() => shown(browser, 'vv-add-property'), Boolean, { message: 'the list' });
  assert.ok(!missing.includes('Qué se juega'), missing);
}));

test('E136 · a property of her own is made only for this root, and a name already used is not made twice', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-property-list button.vv-chip', 'Añadir una propiedad');
  await write(browser, 'vv-add-property ki-input', 'Bici');
  await click(browser, 'vv-add-property button', 'Bici');
  await click(browser, 'vv-add-property ki-button', 'Añadir');
  await eventually(() => rows(browser), (names) => names.includes('Bici'), { message: 'on the card' });
  await write(browser, 'vv-property-panel ki-textarea', 'Una verde');
  await file(space, NORA, 'Una verde', 'saved');
  await openRoot(browser, 'Iris Calloway');
  assert.ok(!(await rows(browser)).includes('Bici'), 'nobody else sees it');
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-property-list button.vv-chip', 'Añadir una propiedad');
  await write(browser, 'vv-add-property ki-input', 'bici');
  const offered = await eventually(() => shown(browser, 'vv-add-property'), (value) => value?.includes('Ir a'), { message: 'the one it has' });
  assert.ok(!offered.includes('Crear una propiedad nueva'), offered);
}));

test('E138 · a value changes from a part on, says what was before and marks the draft', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-property-list button.name', 'Papel');
  await click(browser, 'vv-property-panel ki-button', 'Cambia en otro momento');
  await write(browser, 'vv-property-panel vv-value-card:first-of-type ki-textarea', 'Cierra el puerto');
  await file(space, NORA, 'Cierra el puerto', 'the new value');
  await eventually(() => shown(browser, 'vv-property-list'), (value) => /Cierra el puerto Desde .+ · antes, vigila el puerto/.test(value), { message: 'since and before' });
  assert.equal(await browser.execute(() => Boolean(document.querySelector('vv-property-list .since .vv-st[data-st="bor"]'))), true, 'the half circle of a draft');
  await click(browser, 'vv-property-panel ki-icon-button');
  await eventually(() => shown(browser, 'vv-root-connections'), (value) => /Cómo cambia.*Papel/i.test(value), { message: '«Cómo cambia»' });
  assert.match(text(space, NORA), /value: Vigila el puerto/);
}));

test('E140 · a value from a part that is gone stays, says so and waits for her to choose', () => inRoots(async (browser, space) => {
  change(space, NORA, "x-vivarium-role: 'Vigila el puerto' # keep this comment\n",
    'x-vivarium-properties:\n  - name: Papel\n    holds: text\n    values:\n      - value: Vigila el puerto\n        since: ../../branches/gone.md\n');
  await openRoot(browser, 'Nora Vance');
  await eventually(() => shown(browser, 'vv-property-list'), (value) => /Vigila el puerto Desde una? .+ que ya no está/.test(value), { message: 'the gone part' });
  await click(browser, 'vv-property-list button.name', 'Papel');
  await eventually(() => shown(browser, 'vv-property-panel'), (value) => /Elegir/.test(value) && /Desde siempre/.test(value), { message: 'both ways out' });
  assert.match(text(space, NORA), /since: \.\.\/\.\.\/branches\/gone\.md/);
  await click(browser, 'vv-property-panel ki-button', 'Desde siempre');
  await eventually(() => text(space, NORA), (source) => !source.includes('gone.md') && source.includes('Vigila el puerto'), { message: 'as she chose' });
}));

/** Opens «Conectar dos raíces» on Nora, chooses the port and writes the label. */
async function fillConnection(browser, label) {
  await click(browser, 'vv-rail-relations button', 'Conectar');
  await eventually(() => browser.execute(() => {
    // «Entre» is this root already; «Y» is the second list.
    const select = document.querySelectorAll('vv-connect-dialog ki-select')[1];
    const option = [...select?.querySelectorAll('ki-option') ?? []].find((one) => one.textContent.trim() === 'El puerto');
    if (!option) return false;
    select.value = option.value;
    select.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  }), Boolean, { message: 'the other root' });
  await editInput(browser, 'vv-connect-dialog ki-input', label);
}

test('E141 · two roots are connected with a label and no other root is made', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await fillConnection(browser, 'la evita');
  await click(browser, 'vv-connect-dialog ki-button', 'Conectar');
  await file(space, NORA, 'la evita', 'on the first');
  // One file writes the connection; the other page reads it from there.
  assert.ok(!text(space, `${ROOTS}/places/harbour.md`).includes('la evita'));
  await eventually(() => shown(browser, 'vv-rail-relations'), (value) => value.includes('El puerto la evita'), { message: 'in the column' });
  await openRoot(browser, 'El puerto');
  await eventually(() => shown(browser, 'vv-rail-relations'), (value) => value?.includes('Nora Vance la evita'), { message: 'on the other page' });
}));

test('E141 · a connection made while the text waits to be saved writes both', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('Miró el agua.'), { message: 'the text to stand' });
  // Typed and not saved yet (the pause is two seconds) when the connection is asked for.
  await typeAtEnd(browser, 0, ' Nadie miraba.', { gap: 0 });
  await fillConnection(browser, 'la evita');
  await click(browser, 'vv-connect-dialog ki-button', 'Conectar');
  await file(space, NORA, 'la evita', 'the connection');
  await file(space, NORA, 'Nadie miraba.', 'the text');
}));

test('E141 · a change over a file that moved on is made again over what it says now', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await fillConnection(browser, 'la evita');
  // Another program writes the file just before: the page still has the revision it opened.
  change(space, NORA, 'Miró el agua.', 'Miró el agua y esperó.');
  await click(browser, 'vv-connect-dialog ki-button', 'Conectar');
  await file(space, NORA, 'la evita', 'the connection over the new file');
  await file(space, NORA, 'Miró el agua y esperó.', 'what the other program wrote');
  await openProperty(browser, 'Papel');
  change(space, NORA, 'y esperó.', 'y esperó más.');
  await click(browser, 'vv-property-panel ki-button', 'Quitar de Nora');
  await eventually(() => text(space, NORA), (source) => !source.includes('Vigila el puerto'), { message: 'the property removed over the new file' });
  assert.ok(text(space, NORA).includes('y esperó más.') && text(space, NORA).includes('la evita'));
}));

// Two properties of her own, in the format of roots: a value of «Quién lo sabe» is taken out by its place.
const TOLD = `x-vivarium-properties:
  - name: Papel
    holds: text
    values:
      - value: Vigila el puerto
  - name: Quién lo sabe
    holds: who-knows
    values:
      - who: ../characters/iris-calloway.md
        value: knows
`;
const told = (space) => change(space, NORA, "x-vivarium-role: 'Vigila el puerto' # keep this comment\n", TOLD);
const unlinkIris = (browser) => eventually(() => browser.execute(() => {
  const found = document.querySelector('vv-knows-editor button[aria-label*="Iris"]');
  found?.click();
  return Boolean(found);
}), Boolean, { message: 'the button that takes Iris out' });
const question = (browser) => eventually(() => shown(browser, 'vv-root-pane ki-alert'), (value) => value !== null, { message: 'the question of an outside change' });

test('E141 · a value put before the one being taken out, by another program: she is asked and no value goes', () => inRoots(async (browser, space) => {
  told(space);
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-property-list button.name', 'Quién lo sabe');
  await eventually(() => shown(browser, 'vv-knows-editor'), (value) => value?.includes('Iris'), { message: 'who knows' });
  change(space, NORA, '      - who: ../characters/iris-calloway.md\n', '      - who: reader\n        value: suspects\n      - who: ../characters/iris-calloway.md\n');
  const outside = text(space, NORA);
  await unlinkIris(browser);
  await question(browser);
  await eventually(() => browser.execute(() => document.querySelector('vv-held-writes')?.innerText ?? ''), (value) => value.includes('Quién lo sabe'), { message: 'what she asked for, in sight' });
  assert.equal(text(space, NORA), outside, 'neither the reader nor Iris was taken out');
  await click(browser, 'vv-root-pane ki-alert ki-button', 'Descartar');
  await eventually(() => shown(browser, 'main'), (value) => !value.includes('ha cambiado fuera'), { message: 'the file as it is' });
  assert.equal(text(space, NORA), outside);
}));

test('E141 · another property changed by another program: the value she takes out goes, and both stand', () => inRoots(async (browser, space) => {
  told(space);
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-property-list button.name', 'Quién lo sabe');
  await eventually(() => shown(browser, 'vv-knows-editor'), (value) => value?.includes('Iris'), { message: 'who knows' });
  change(space, NORA, 'value: Vigila el puerto', 'value: Vigila el faro');
  await unlinkIris(browser);
  await eventually(() => text(space, NORA), (source) => !source.includes('iris-calloway.md\n        value: knows'), { message: 'Iris taken out over the new file' });
  assert.ok(text(space, NORA).includes('Vigila el faro'));
  await eventually(() => shown(browser, 'main'), (value) => value.includes('Vigila el faro'), { message: 'the page takes the file as it is' });
}));

test('E141 · the same property changed by another program: she is asked, and both texts are kept', () => inRoots(async (browser, space) => {
  told(space);
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-property-list button.name', 'Papel');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-property-panel ki-textarea'))), Boolean, { message: 'the field' });
  change(space, NORA, 'value: Vigila el puerto', 'value: Vigila el astillero');
  await write(browser, 'vv-property-panel ki-textarea', 'Vigila el faro');
  await question(browser);
  await eventually(() => browser.execute(() => document.querySelector('vv-held-writes')?.innerText ?? ''), (value) => value.includes('Vigila el faro'), { message: 'her words, in sight' });
  assert.ok(text(space, NORA).includes('Vigila el astillero') && !text(space, NORA).includes('Vigila el faro'), 'the file keeps the other words');
  assert.equal(await browser.execute(() => getComputedStyle(document.querySelector('vv-held-writes .held')).userSelect || getComputedStyle(document.querySelector('vv-held-writes .held')).webkitUserSelect), 'text', 'she can select her words and copy them');
}));

test('E141 · a connection written in another root’s file leaves this text saving, and nothing says it was not', () => inRoots(async (browser, space) => {
  const harbour = `${ROOTS}/places/harbour.md`;
  change(space, harbour, 'type: Place', 'type: Place\nx-vivarium-connections:\n  - with: ../characters/nora-vance.md\n    labels: [{ value: amarra allí }]');
  await openRoot(browser, 'Nora Vance');
  await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('Miró el agua.'), { message: 'the text to stand' });
  await click(browser, 'vv-rail-relations a', 'El puerto');
  await click(browser, 'vv-rail-relations ki-dialog ki-button', 'Desconectar');
  await eventually(() => text(space, harbour), (source) => !source.includes('amarra allí'), { message: 'disconnected in the other file' });
  await typeAtEnd(browser, 0, ' Nadie miraba.');
  await file(space, NORA, 'Nadie miraba.', 'the text saved');
  assert.equal(await shown(browser, 'vv-root-pane ki-alert'), null);
}));

// One author and no outside change: everything asked at once is written, and nothing is refused.
test('E141 · a text, a property and a connection asked at once are all written, with no alert', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('Miró el agua.'), { message: 'the text to stand' });
  await typeAtEnd(browser, 0, ' Nadie miraba.', { gap: 0 });
  await addProperty(browser, 'Qué se juega');
  await write(browser, 'vv-property-panel ki-textarea', 'El faro');
  // The connections come back where the detail stood.
  await click(browser, 'vv-property-panel ki-icon-button');
  await fillConnection(browser, 'la evita');
  await click(browser, 'vv-connect-dialog ki-button', 'Conectar');
  for (const words of ['Nadie miraba.', 'El faro', 'la evita']) await file(space, NORA, words, words);
  assert.equal(await shown(browser, 'vv-root-pane ki-alert'), null);
}));

const ROLE = "x-vivarium-role: 'Vigila el puerto' # keep this comment\n";
const connection = (other, label) => `x-vivarium-connections:\n  - with: ${other}\n    labels: [{ value: ${label} }]\n`;

/** Nora's page with a paragraph of hers, saved: from here on the page and a new reading of the file name what is under it apart. */
async function herParagraph(browser, space) {
  await openRoot(browser, 'Nora Vance');
  await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('Miró el agua.'), { message: 'the text to stand' });
  await page(browser, 'caret', 0, 'end');
  await browser.keys('Enter');
  await type(browser, 'Nadie miraba.');
  await file(space, NORA, 'Nadie miraba.', 'her paragraph');
}

/** She goes on writing in it: what she types is saved, and nothing says it was not. */
async function goesOn(browser, space, words) {
  await typeAtEnd(browser, 1, ` ${words}`);
  await file(space, NORA, words, `«${words}» saved`);
  assert.equal(await shown(browser, 'vv-root-pane ki-alert'), null, `no alert after «${words}»`);
}

/** Says from the lateral how a root goes to the team. */
const goesToTheTeam = (browser, name, how) => eventually(() => browser.execute((name, how) => {
  const entry = document.querySelector(`.root-context [data-context="${how}"]`);
  entry?.click();
  const row = [...document.querySelectorAll('.root-row')].find((one) => one.textContent.trim() === name);
  if (!entry) row?.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
  return Boolean(entry);
}, name, how), Boolean, { message: `${name} to go to the team: ${how}` });

test('E16 · a change in another root, or a root made from this page, leaves its text saving', () => inRoots(async (browser, space) => {
  const harbour = `${ROOTS}/places/harbour.md`;
  const iris = `${ROOTS}/characters/iris-calloway.md`;
  change(space, harbour, 'type: Place\n', `type: Place\n${connection('../characters/nora-vance.md', 'amarra allí')}`);
  change(space, NORA, ROLE, 'x-vivarium-properties:\n  - name: Casa\n    holds: root\n    values:\n      - value: ../places/harbour.md\n');
  await herParagraph(browser, space);
  await goesToTheTeam(browser, 'Iris Calloway', 'never');
  await file(space, iris, 'x-vivarium-context: "never"', 'Iris kept from the team');
  await goesOn(browser, space, 'Esperó.');
  await click(browser, 'vv-rail-relations a', 'El puerto');
  await click(browser, 'vv-rail-relations ki-dialog ki-button', 'Desconectar');
  await eventually(() => text(space, harbour), (source) => !source.includes('amarra allí'), { message: 'disconnected in the other file' });
  await goesOn(browser, space, 'Volvió la luz.');
  await openProperty(browser, 'Casa');
  await click(browser, 'vv-value-root button.add');
  await write(browser, 'vv-root-pick ki-input', 'Faro viejo');
  await click(browser, 'vv-root-pick .options button', 'Faro viejo');
  await file(space, NORA, 'faro-viejo.md', 'the root made from here');
  await goesOn(browser, space, 'Cerró la puerta.');
}));

/** Writes other words on a line of the map, from its panel. */
async function relabel(browser, from, to) {
  await eventually(() => browser.execute((words) => {
    const label = [...document.querySelectorAll('vv-map .vv-edge-label')].find((one) => one.textContent.trim() === words);
    document.querySelector(`vv-map [data-hit="${label?.dataset.edge}"]`)?.dispatchEvent(new MouseEvent('click', { bubbles: true }));
    return Boolean(document.querySelector('vv-map-edge ki-input'));
  }, from), Boolean, { message: `the panel of «${from}»` });
  await editInput(browser, 'vv-map-edge ki-input', to);
  await browser.execute(() => document.querySelector('vv-map-edge ki-input').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
}

/** Presses a button of one of the problems the status bar tells, by the words of the problem. */
const inHealth = (browser, problem, button) => eventually(() => browser.execute((problem, button) => {
  const row = [...document.querySelectorAll('footer .check')].find((one) => one.textContent.includes(problem));
  const found = [...(row?.querySelectorAll('ki-button') ?? [])].find((one) => one.textContent.trim() === button);
  found?.click();
  return Boolean(found);
}, problem, button), Boolean, { message: `«${button}» of ${problem}`, timeout: 20_000 });

test('E16 · what the map and Salud write in the open root is on its page, which goes on being saved', () => inRoots(async (browser, space) => {
  change(space, NORA, ROLE, connection('../places/harbour.md', 'vive allí'));
  writeFileSync(path.join(space, ROOTS, 'characters/nora-mayor.md'), '---\ntype: Character\ntitle: Nora Mayor\nx-vivarium-alias: [Nora]\n---\n');
  await herParagraph(browser, space);
  await pressBarView(browser, 'Mapa');
  await relabel(browser, 'vive allí', 'amarra allí');
  await file(space, NORA, 'amarra allí', 'the words of the line');
  await click(browser, 'vv-title-views [data-view]', 'Mapa');
  await eventually(() => shown(browser, 'vv-rail-relations'), (value) => value?.includes('amarra allí'), { message: 'the words of the line on the page' });
  await goesOn(browser, space, 'Esperó.');
  await click(browser, 'footer button.health');
  await inHealth(browser, '«Nora» es alias de', 'Elegir');
  await inHealth(browser, '«Nora» es alias de', 'Dejarlo en Nora Mayor');
  await eventually(() => text(space, NORA), (source) => !source.includes('alias: [Nora]'), { message: 'the name out of the file' });
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-root-aliases .alias-chip')].map((one) => one.textContent.trim())), (names) => !names.includes('Nora'), { message: 'the name out of the page' });
  await goesOn(browser, space, 'Volvió la luz.');
}));

// The pause that saves is two seconds: what she asks for right after the last key finds her words only in the window.
const typesAndPresses = async (browser, words, selector, label) => {
  await page(browser, 'caret', 1, 'end');
  assert.ok(await browser.execute((words, selector, label) => {
    const button = [...document.querySelectorAll(selector)].find((one) => one.textContent.trim().includes(label));
    document.execCommand('insertText', false, ` ${words}`);
    button?.click();
    return Boolean(button);
  }, words, selector, label), label);
};

test('E16 · words typed just before the root goes otherwise to the team, or a property comes back, stay', () => inRoots(async (browser, space) => {
  await herParagraph(browser, space);
  await typeAtEnd(browser, 1, ' Esperó.', { gap: 0 });
  await goesToTheTeam(browser, 'Nora Vance', 'never');
  await eventually(() => text(space, NORA), (source) => /x-vivarium-context: "?never/.test(source), { message: 'Nora kept from the team' });
  await file(space, NORA, 'Esperó.', 'the words typed before');
  await openProperty(browser, 'Papel');
  await click(browser, 'vv-property-panel ki-button', 'Quitar de Nora');
  await eventually(() => shown(browser, 'vv-notices ki-toast'), (value) => value?.includes('Deshacer'), { message: 'the property taken out' });
  await typesAndPresses(browser, 'Volvió la luz.', 'vv-notices ki-button', 'Deshacer');
  await file(space, NORA, 'Vigila el puerto', 'the property back');
  await file(space, NORA, 'Volvió la luz.', 'the words typed before');
  await goesOn(browser, space, 'Cerró la puerta.');
}));

test('E16 · the question about what another program wrote stays while «Deshacer» is refused, and answered she goes on', () => inRoots(async (browser, space) => {
  const discard = 'Descartar mis cambios y recargar';
  const offers = async (words) => (await page(browser, 'find', words, 'editor')).length > 0;
  await herParagraph(browser, space);
  await openProperty(browser, 'Papel');
  await click(browser, 'vv-property-panel ki-button', 'Quitar de Nora');
  await eventually(() => shown(browser, 'vv-notices ki-toast'), (value) => value?.includes('Deshacer'), { message: 'the property taken out' });
  change(space, NORA, 'Miró el agua.', 'Miró el agua gris.');
  await typeAtEnd(browser, 1, ' Esperó.', { gap: 0 });
  await eventually(() => offers(discard), Boolean, { message: 'the question' });
  await click(browser, 'vv-notices ki-button', 'Deshacer');
  // Refused, as the file is another: long enough for the answer to be there.
  await new Promise((resolve) => setTimeout(resolve, 1000));
  assert.ok(await offers(discard), 'she is still asked');
  assert.equal(await offers('Volver a intentar'), false, 'and not told to try again what cannot be');
  await page(browser, 'click', discard, 'editor');
  await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('Miró el agua gris.'), { message: 'what the other program wrote' });
  await goesOn(browser, space, 'Volvió la luz.');
}));

test('E147 · a root with a type the work does not know opens as blank, says so and keeps what it has', () => inRoots(async (browser, space) => {
  change(space, `${ROOTS}/places/harbour.md`, 'type: Place', 'type: Song\nx-vivarium-tempo: [lento, triste]');
  const before = text(space, `${ROOTS}/places/harbour.md`);
  await openRoot(browser, 'El puerto');
  await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('En blanco') && value.includes('No sabemos qué plantilla usa') && value.includes('Elegir plantilla'), { message: 'the blank page' });
  assert.equal(text(space, `${ROOTS}/places/harbour.md`), before, 'opening writes nothing');
}));

const key = (browser, name, more = {}) => browser.execute((name, more) => {
  let at = document.activeElement;
  while (at?.shadowRoot?.activeElement) at = at.shadowRoot.activeElement;
  at?.dispatchEvent(new KeyboardEvent('keydown', { key: name, bubbles: true, composed: true, cancelable: true, ...more }));
}, name, more);
const named = (browser) => browser.execute(() => document.activeElement?.textContent.trim() ?? '');

test('P6 · a property is removed from a root and «Deshacer» puts it back as it was', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-property-list button.name', 'Papel');
  await click(browser, 'vv-property-panel ki-button', 'Quitar de Nora');
  await eventually(() => text(space, NORA), (source) => !source.includes('Vigila el puerto'), { message: 'gone from the file' });
  await eventually(() => rows(browser), (names) => !names.includes('Papel'), { message: 'gone from the page' });
  await click(browser, 'vv-notices ki-button', 'Deshacer');
  await file(space, NORA, 'Vigila el puerto', 'back in the file');
  await eventually(() => rows(browser), (names) => names.includes('Papel'), { message: 'back on the page' });
}));

test('P6 · the rows of a root are walked with the arrows, ⌘↵ opens what one links and Esc closes its detail', () => inRoots(async (browser, space) => {
  change(space, NORA, "x-vivarium-role: 'Vigila el puerto' # keep this comment\n",
    'x-vivarium-properties:\n  - name: Papel\n    holds: text\n    values:\n      - value: Vigila el puerto\n  - name: Amarra en\n    holds: root\n    values:\n      - value: ../places/harbour.md\n');
  await openRoot(browser, 'Nora Vance');
  await eventually(() => rows(browser), (names) => names.join() === 'Papel,Amarra en', { message: 'both rows' });
  await browser.execute(() => document.querySelector('vv-property-list button.name').focus());
  await key(browser, 'ArrowDown');
  assert.equal(await named(browser), 'Amarra en');
  await key(browser, 'ArrowUp');
  assert.equal(await named(browser), 'Papel');
  await browser.execute(() => document.activeElement.click());
  await eventually(() => shown(browser, 'vv-property-panel'), (value) => value?.includes('Papel'), { message: 'the detail' });
  // The detail takes the cursor a moment after it opens: only then does going back to the row hold.
  await eventually(() => browser.execute(() => Boolean(document.activeElement?.closest('vv-property-panel'))), Boolean, { message: 'the cursor in the detail' });
  await browser.execute(() => [...document.querySelectorAll('vv-property-list button.name')][0].focus());
  await key(browser, 'Escape');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-property-panel'))), (open) => !open, { message: 'the detail closed' });
  await browser.execute(() => [...document.querySelectorAll('vv-property-list button.name')][1].focus());
  await key(browser, 'Enter', { metaKey: true });
  await eventually(() => shown(browser, 'main'), (value) => value.includes('Las barcas regresan'), { message: 'the linked root' });
}));

test('P6 · a relationship shows what each of the two lives side by side, «Cómo la vive cada una»', () => inRoots(async (browser, space) => {
  change(space, `${ROOTS}/relationships/nora-iris.md`, 'x-vivarium-alias: [Ellas dos]',
    'x-vivarium-alias: [Ellas dos]\nx-vivarium-properties:\n  - name: Lo que siente\n    holds: text-per-root\n    values:\n      - of: ../characters/nora-vance.md\n        value: Cuidado\n      - of: ../characters/iris-calloway.md\n        value: Prisa');
  await openRoot(browser, 'Nora e Iris');
  const table = () => browser.execute(() => [...document.querySelectorAll('vv-relation-grid .grid > *')].map((cell) => cell.textContent.trim()));
  await eventually(table, (cells) => cells.join('|') === '|Nora Vance|Iris Calloway|Lo que siente|Cuidado|Prisa', { message: 'the table' });
  assert.equal(await browser.execute(() => document.querySelector('vv-relation-grid h2').textContent), 'Cómo la vive cada una');
}));

test('E141 · a connection with a relationship too opens its own detail, goes to the relationship and can be removed', () => inRoots(async (browser, space) => {
  change(space, NORA, 'type: Character', 'type: Character\nx-vivarium-connections:\n  - with: iris-calloway.md\n    labels: [{ value: comparten llave }]');
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-rail-relations a', 'Iris');
  const detail = await eventually(() => shown(browser, 'vv-connection-detail'), (value) => value?.includes('comparten llave'), { message: 'the detail of the connection' });
  for (const words of ['Nora Vance y Iris Calloway', 'Desde siempre', 'Abrir raíz', 'Desconectar']) assert.ok(detail.includes(words), words);
  assert.ok(!detail.includes('Crear su raíz'), 'it has one already');
  assert.ok(!(await shown(browser, 'main')).includes('{template}'));
  await click(browser, 'vv-connection-detail ki-button', 'Desconectar');
  await eventually(() => text(space, NORA), (source) => !source.includes('comparten llave'), { message: 'removed from the file' });
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-connection-detail'))), (open) => !open, { message: 'the detail closed' });
}));

test('E141 · the relationship made of a connection does not take the centre from the part she has gone to while it is made', () => inRoots(async (browser, space) => {
  rmSync(path.join(space, `${ROOTS}/relationships/nora-iris.md`));
  change(space, NORA, 'type: Character', 'type: Character\nx-vivarium-connections:\n  - with: iris-calloway.md\n    labels: [{ value: comparten llave }]');
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-rail-relations a', 'Iris');
  await slow(browser, 'create_connection_root', 4000);
  await click(browser, 'vv-connection-detail ki-button', 'Crear su raíz');
  await eventually(() => answersHeld(browser), (held) => held > 0, { message: 'the relationship being made' });
  await page(browser, 'click', 'Ramas', 'navigator');
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await eventually(() => answersHeld(browser), (held) => held === 0, { message: 'the relationship made' });
  assert.equal(readdirSync(path.join(space, `${ROOTS}/relationships`)).length, 1, 'its file is there');
  await sleep(1000);
  assert.equal((await page(browser, 'editor')).title, 'Parte (II)', 'the part stays in the centre');
}));

test('P6 · entries of the header that are not properties are counted, shown as text and left as they were', () => inRoots(async (browser, space) => {
  const odd = '  - nombre: Muelle\n    values: [norte]\n  - solo unas palabras';
  change(space, NORA, 'type: Character', `type: Character\nx-vivarium-properties:\n${odd}`);
  await openRoot(browser, 'Nora Vance');
  await eventually(() => browser.execute(() => document.querySelector('vv-unread-properties ki-alert')?.getAttribute('heading') ?? document.querySelector('vv-unread-properties ki-alert')?.heading), (value) => value === 'Dos propiedades no se entienden', { message: 'the count' });
  await click(browser, 'vv-unread-properties ki-button', 'Verlas como texto');
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-unread-properties pre')].map((one) => one.textContent)), (found) => found.join('|') === '- nombre: Muelle\n  values: [norte]|- solo unas palabras', { message: 'as they stand' });
  await addProperty(browser, 'Qué se juega');
  await write(browser, 'vv-property-panel ki-textarea', 'El faro');
  await file(space, NORA, 'El faro', 'the new property');
  assert.ok(text(space, NORA).includes(odd), 'the other entries, byte for byte');
}));

test('P6 · «Quién lo sabe» says in its detail where each one is to find it out, or that it is not decided, and in its row that they suspect it', () => inRoots(async (browser, space) => {
  change(space, NORA, "x-vivarium-role: 'Vigila el puerto' # keep this comment\n", TOLD.replace('value: knows\n', 'value: not-yet\n        planned: { value: knows }\n'));
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-property-list button.name', 'Quién lo sabe');
  await eventually(() => shown(browser, 'vv-knows-editor'), (value) => value?.includes('sin decidir dónde'), { message: 'not decided yet' });
  change(space, NORA, 'planned: { value: knows }', 'planned: { value: knows, in: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md }');
  await eventually(() => shown(browser, 'vv-knows-editor'), (value) => value?.includes('se entera en '), { message: 'in its part' });
  change(space, NORA, 'value: not-yet\n        planned: { value: knows, in: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md }\n', 'value: suspects\n');
  await eventually(() => shown(browser, 'vv-value-people'), (value) => value?.includes('lo sospecha'), { message: 'a suspicion, in words' });
}));

test('P6 · «Deshacer» of a property that is refused, as the root was changed since, says so with nothing left to press in vain', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await click(browser, 'vv-property-list button.name', 'Papel');
  await click(browser, 'vv-property-panel ki-button', 'Quitar de Nora');
  await eventually(() => text(space, NORA), (source) => !source.includes('Vigila el puerto'), { message: 'gone from the file' });
  // The notice says the removal is over; something else writes the header while it still offers the way back.
  await eventually(() => browser.execute(() => document.querySelector('vv-notices')?.textContent ?? ''), (said) => said.includes('Deshacer'), { message: 'the way back offered' });
  writeFileSync(path.join(space, NORA), readFileSync(path.join(space, NORA), 'utf8').replace('status: stable', 'status: deprecated'));
  await click(browser, 'vv-notices ki-button', 'Deshacer');
  await eventually(() => browser.execute(() => document.querySelector('vv-notices')?.textContent ?? ''), (said) => said.includes('Ese archivo ha cambiado desde entonces: no se ha deshecho.'), { message: 'why it was not taken back' });
  assert.equal(await browser.execute(() => document.querySelector('vv-root-pane ki-alert')?.heading ?? null), null);
}));
