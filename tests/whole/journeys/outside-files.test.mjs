// E16: what other programs change in the open work is already here, a version keeps what there was, and a notice tells it without
// stopping the writing (CambiosFuera, CambiosFueraEstados). The question about two versions of a part is in outside-edits.
import assert from 'node:assert/strict';
import { chmodSync, existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { CHAPTER_6, OUTLINE, PART_2, PART_3, card, line, outside, passages, press, root, waitForCard, withOpenPart } from '../support/outside-files.mjs';
import { words } from '../support/cloud.mjs';
import { git, text } from '../support/space.mjs';
import { openHealth } from '../support/metrics.mjs';
import { openRoot } from '../support/roots.mjs';
import { chooseFromSpaceMenu, eventually, page, typeAtEnd } from '../support/ui.mjs';
import { late, stayed, tellNow, untold, watch } from '../support/waits.mjs';

const gone = (browser, message = 'no notice and no line') => eventually(async () => [await card(browser), await line(browser)], ([seen, left]) => seen === null && left === null, { timeout: 5000, message });

test('outside-files-1 · three files changed outside come out in one notice, with what changed in each; closed after looking, it leaves nothing', () => withOpenPart(async ({ browser, space }) => {
  outside.write(space, CHAPTER_6, `${text(space, CHAPTER_6).trimEnd()}\n\nLa propia Nora.\n`);
  outside.replace(space, root('iris'), 'Iris enciende el faro.', 'Iris apaga el faro.');
  outside.write(space, 'tidewater/branches/ep3-harvest-festival/ch-06-nora/part-2.md', '---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: 2\n---\n\nEscrita fuera.\n');
  const seen = await waitForCard(browser);
  assert.equal(seen.title, '3 archivos han cambiado fuera de Vivarium');
  assert.match(seen.body, /^Hoy a las? \d{1,2}:\d{2}\. Aquí ya están al día, y hay una versión de antes\.$/);
  assert.deepEqual(seen.rows, [['6 (I) cambiada', 'Ver qué cambió'], ['6 (II) nueva', 'Abrir'], ['Iris cambiada', 'Ver qué cambió']]);
  await press(browser, 'Ver qué cambió: Iris');
  assert.deepEqual(await eventually(() => passages(browser), (found) => found.length > 0, { message: 'what changed' }), [{ text: 'Iris enciendeapaga el faro.', removed: ['enciende'], added: ['apaga'] }]);
  await press(browser, 'Ver qué cambió: 6 (I)');
  await eventually(() => passages(browser), (found) => found.some(({ added }) => added.join('').includes('propia')), { message: 'one line open at a time' });
  assert.deepEqual((await card(browser)).rows.map(([, button]) => button), ['Ocultar', 'Abrir', 'Ver qué cambió']);
  await press(browser, 'Abrir: 6 (II)');
  await eventually(() => page(browser, 'editor'), (editor) => editor.text.includes('Escrita fuera.'), { message: 'the new part open' });
  await press(browser, 'Cerrar el aviso');
  await gone(browser);
}));

test('outside-files-2 · closed without looking it leaves a line until she looks, and never opens again for the same', () => withOpenPart(async ({ browser, space }) => {
  outside.write(space, CHAPTER_6, `${text(space, CHAPTER_6).trimEnd()}\n\nLa propia Nora.\n`);
  outside.replace(space, root('iris'), 'Iris enciende el faro.', 'Iris apaga el faro.');
  await waitForCard(browser);
  await press(browser, 'Cerrar el aviso');
  await eventually(() => line(browser), (words) => words === '2 cambios de fuera', { message: 'the line it leaves' });
  await sleep(3500);
  assert.equal(await card(browser), null, 'it does not open again for the same');
  assert.match(text(space, root('iris')), /Iris apaga el faro\./, 'closing undoes nothing');
  await press(browser, '2 cambios de fuera');
  assert.equal((await waitForCard(browser)).title, '2 archivos han cambiado fuera de Vivarium');
  await press(browser, 'Cerrar el aviso');
  await gone(browser);
  outside.replace(space, root('iris'), 'Iris apaga el faro.', 'Iris cuida el faro.');
  assert.equal((await waitForCard(browser)).title, 'Iris ha cambiado fuera de Vivarium', 'a new change is told');
}));

test('outside-files-3 · of many files it shows two, and «Ver los N» opens the list in the panel', () => withOpenPart(async ({ browser, space }) => {
  for (const name of ['iris', 'marta', 'nora', 'tomas']) outside.write(space, root(name), `${text(space, root(name)).trimEnd()} Eso dicen.\n`);
  outside.write(space, CHAPTER_6, `${text(space, CHAPTER_6).trimEnd()}\n\nLa propia Nora.\n`);
  const seen = await waitForCard(browser);
  assert.equal(seen.title, '5 archivos han cambiado fuera de Vivarium');
  assert.match(seen.body, /Aquí ya están al día\.$/);
  assert.deepEqual(seen.rows, [['6 (I) cambiada', 'Ver'], ['Iris cambiada', 'Ver']]);
  assert.deepEqual(seen.actions, ['Ver los 5']);
  await press(browser, 'Ver los 5');
  const list = () => browser.execute(() => [...document.querySelectorAll('vv-panel vv-outside-list .vv-cf-r .name')].map((row) => row.textContent.replace(/\s+/g, ' ').trim()));
  assert.deepEqual(await eventually(list, (rows) => rows.length === 5, { message: 'the list in the panel' }), ['6 (I) cambiada', 'Iris cambiada', 'Marta cambiada', 'Nora cambiada', 'Tomás cambiada']);
  assert.equal(await card(browser), null, 'the notice leaves the text free');
  await press(browser, 'Ver: Marta', 'vv-outside-list');
  await eventually(() => passages(browser, 'vv-outside-list'), (found) => found.some(({ added }) => added.join('').includes('Eso dicen.')), { message: 'what changed, in the list' });
  await press(browser, 'Cerrar la lista', 'vv-outside-list');
  await eventually(list, (rows) => rows.length === 0, { message: 'the panel as it was' });
  await gone(browser);
}));

test('outside-files-4 · the open part takes in what changed with the caret in its place, and marks what is new', () => withOpenPart(async ({ browser, space }) => {
  await page(browser, 'caret', 0, 'end');
  await sleep(200);
  const at = () => browser.execute(() => { const range = getSelection().getRangeAt(0); return [range.startContainer.textContent.slice(-20), range.startOffset]; });
  const before = await at();
  const newWords = () => [...document.querySelectorAll('main .vv-prose .vv-outside-new')].map((node) => node.textContent).join('');
  const marked = () => browser.execute(newWords);
  await watch(browser, newWords);
  outside.replace(space, PART_2, 'que no era suya.', 'que no era suya, la que nadie había elegido.');
  assert.equal(await eventually(marked, Boolean, { message: 'the new words marked' }), ', la que nadie había elegido');
  const seen = await waitForCard(browser);
  assert.deepEqual([seen.title, seen.body, seen.actions], ['Esta parte ha cambiado fuera', 'Lo nuevo está marcado. Se apaga solo.', []]);
  assert.deepEqual(await at(), before, 'the caret has not moved');
  const lit = await stayed(browser);
  assert.ok(lit <= 20_000, `the mark goes out by itself: it stayed ${lit} ms`);
  assert.doesNotMatch(text(space, PART_2), /vv-outside/, 'the mark is no part of the text');
}));

test('outside-files-5 · a part that is missing asks what to do: it comes back from its last version, or leaves the tree', () => withOpenPart(async ({ browser, space }) => {
  const whole = text(space, PART_3);
  const inTree = async () => (await page(browser, 'rows')).filter(({ label }) => label.includes('Parte (III)')).length;
  assert.equal(await inTree(), 1);
  outside.remove(space, PART_3);
  const seen = await waitForCard(browser);
  assert.deepEqual([seen.title, seen.body, seen.actions], ['5 (III) ya no está en su carpeta', 'La borraron o la movieron fuera de Vivarium.', ['Recuperarla', 'Quitarla del árbol']]);
  assert.equal(await inTree(), 1, 'it stays in the tree until she says');
  await press(browser, 'Recuperarla');
  await gone(browser);
  assert.equal(text(space, PART_3), whole, 'it is back as it was');
  await sleep(3000);
  assert.equal(await card(browser), null, 'bringing it back is no outside change');
  outside.remove(space, PART_3);
  await waitForCard(browser);
  await press(browser, 'Quitarla del árbol');
  await gone(browser);
  await eventually(inTree, (count) => count === 0, { message: 'the tree without it' });
  assert.ok(!existsSync(path.join(space, PART_3)));
}));

test('outside-files-6 · a root with another file name is still the same root', () => withOpenPart(async ({ browser, space }) => {
  outside.move(space, root('marta'), root('marta-la-del-muelle'));
  const seen = await waitForCard(browser);
  assert.deepEqual([seen.title, seen.body, seen.actions], ['Marta tiene otro nombre de archivo', 'Sigue siendo la misma raíz. Nada se ha roto.', []]);
  await press(browser, 'Cerrar el aviso');
}));

test('outside-files-7 · an outline left half written shows the last good text, and Salud says so too', () => withOpenPart(async ({ browser, space }) => {
  const good = text(space, OUTLINE);
  outside.write(space, OUTLINE, '---\ntype: Outline\ntitle: "a medias\n');
  const seen = await waitForCard(browser);
  assert.deepEqual([seen.title, seen.body, seen.actions], ['La Escaleta no se puede leer', 'Algo se quedó a medias al cambiarla fuera. Mientras, ves la última versión buena.', ['Mostrar en el Finder', 'Usar la última buena']]);
  await press(browser, 'Usar la última buena');
  await gone(browser);
  assert.equal(text(space, OUTLINE), good);
}));

test('outside-files-8 · while she writes nothing is said; once she stops, everything that changed comes out in one notice', () => withOpenPart(async ({ browser, space }) => {
  outside.replace(space, root('iris'), 'Iris enciende el faro.', 'Iris apaga el faro.');
  for (const word of [' Uno', ' dos', ' tres', ' cuatro', ' cinco', ' seis', ' siete', ' ocho', ' nueve', ' diez', ' once', ' doce']) {
    await typeAtEnd(browser, -1, word, { gap: 60 });
    assert.equal(await card(browser), null, 'nothing is said while she writes');
    if (word === ' tres') outside.write(space, CHAPTER_6, `${text(space, CHAPTER_6).trimEnd()}\n\nLa propia Nora.\n`);
    await sleep(600);
  }
  assert.equal((await waitForCard(browser)).title, '2 archivos han cambiado fuera de Vivarium');
  await eventually(() => text(space, PART_2), (saved) => saved.includes('Uno dos tres cuatro cinco seis siete ocho nueve diez once doce'), { timeout: 5000, message: 'her words saved' });
}));

test('outside-files-9 · one file alone goes back to what it said before, and what came from outside stays in a version', () => withOpenPart(async ({ browser, space }) => {
  const before = text(space, root('iris'));
  outside.replace(space, root('iris'), 'Iris enciende el faro.', 'Iris apaga el faro.');
  assert.deepEqual((await waitForCard(browser)).actions, ['Ver qué cambió', 'Volver a la de antes']);
  await press(browser, 'Volver a la de antes');
  await gone(browser);
  assert.equal(readFileSync(path.join(space, root('iris')), 'utf8'), before);
  const kept = git(space, 'log', '--format=%H', '--grep', 'Cambio hecho fuera de Vivarium').trim().split('\n')[0];
  assert.match(git(space, 'show', `${kept}:${root('iris')}`), /Iris apaga el faro\./);
}));

test('outside-files-10 · what changed while Vivarium was closed is told when the work opens, once', () => withOpenPart(async ({ browser, space }) => {
  outside.replace(space, root('iris'), 'Iris enciende el faro.', 'Iris apaga el faro.');
  await waitForCard(browser);
  await press(browser, 'Ver qué cambió');
  await press(browser, 'Cerrar el aviso');
  await gone(browser);
}, { after: async (app, space) => {
  outside.write(space, root('nora'), `${text(space, root('nora')).trimEnd()} Eso dicen.\n`);
  const again = await app();
  const seen = await waitForCard(again);
  assert.equal(seen.title, 'Nora ha cambiado fuera de Vivarium', 'only what is new since she last had the work open');
} }));

test('outside-files-11 · a file that cannot be read is in Salud too, with the same two ways out', () => withOpenPart(async ({ browser, space }) => {
  const good = text(space, root('iris'));
  outside.write(space, root('iris'), '---\ntype: Character\ntitle: "a medias\n');
  await waitForCard(browser);
  await openHealth(browser);
  const row = () => browser.execute(() => [...document.querySelectorAll('footer .check')].map((one) => one.textContent.replace(/\s+/g, ' ').trim()).find((words) => words.includes('No se puede leer')) ?? null);
  assert.match(await eventually(row, Boolean, { message: 'the file in Salud' }), /No se puede leer «Iris»/);
  await browser.execute(() => [...document.querySelectorAll('footer .check')].find((one) => one.textContent.includes('No se puede leer')).querySelector(':scope > ki-button').click());
  const choices = () => browser.execute(() => [...document.querySelectorAll('footer .choices ki-button')].map((one) => one.textContent.trim()));
  assert.deepEqual(await eventually(choices, (labels) => labels.length > 0, { message: 'what she can do' }), ['Mostrar en el Finder', 'Usar la última buena']);
  await press(browser, 'Usar la última buena', 'footer .choices');
  await eventually(() => text(space, root('iris')), (now) => now === good, { message: 'the last good text back' });
  await eventually(row, (words) => words === null, { message: 'Salud without it' });
  await gone(browser, 'the notice has nothing left to say');
}));

test('outside-files-12 · the notice waits for her to stop writing and not for the clock of the Mac, which may be set back', () => withOpenPart(async ({ browser, space }) => {
  await typeAtEnd(browser, -1, ' Uno.', { gap: 60 });
  outside.replace(space, root('iris'), 'Iris enciende el faro.', 'Iris apaga el faro.');
  assert.equal((await waitForCard(browser)).title, 'Iris ha cambiado fuera de Vivarium');
}, { env: { VIVARIUM_DEBUG_NOW: '2026-12-12T10:00:00+01:00' } }));

/** «Salud» of Ajustes, in its own window. */
async function healthOfSettings(browser) {
  await chooseFromSpaceMenu(browser, 'Ajustes');
  await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'));
  await browser.switchToWindow('settings');
  await eventually(() => page(browser, 'find', 'Modelos y salud'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Modelos y salud');
}

const settingsHealth = (browser) => browser.execute(() => document.querySelector('vv-health-settings')?.textContent.replace(/\s+/g, ' ').trim() ?? '');

/** Presses a button of Salud in Ajustes: it may be far down the page, and the list may still be moving. */
const pressInSettings = (browser, label) => eventually(() => browser.execute((words) => {
  const found = [...document.querySelectorAll('vv-health-settings ki-button')].find((button) => button.textContent.trim() === words);
  found?.click();
  return Boolean(found);
}, label), Boolean, { message: `«${label}» in Salud of Ajustes` });

test('outside-files-13 · «Usar la última buena» in Salud of Ajustes does it too', () => withOpenPart(async ({ browser, space }) => {
  const good = text(space, root('iris'));
  outside.write(space, root('iris'), '---\ntype: Character\ntitle: "a medias\n');
  await waitForCard(browser);
  await healthOfSettings(browser);
  await pressInSettings(browser, 'Elegir');
  await pressInSettings(browser, 'Usar la última buena');
  await eventually(() => text(space, root('iris')), (now) => now === good, { message: 'the last good text back' });
  await eventually(() => settingsHealth(browser), (words) => !words.includes('No se puede leer'), { message: 'Salud without it' });
}));

test('outside-files-14 · a fix of the bar that cannot be done is said, and the row stays', () => withOpenPart(async ({ browser, space }) => {
  outside.write(space, root('iris'), '---\ntype: Character\ntitle: "a medias\n');
  await waitForCard(browser);
  await openHealth(browser);
  await eventually(() => browser.execute(() => [...document.querySelectorAll('footer .check')].some((one) => one.textContent.includes('No se puede leer'))), Boolean, { message: 'the file in Salud' });
  await browser.execute(() => [...document.querySelectorAll('footer .check')].find((one) => one.textContent.includes('No se puede leer')).querySelector(':scope > ki-button').click());
  const folder = path.dirname(path.join(space, root('iris')));
  chmodSync(folder, 0o555);
  try {
    await press(browser, 'Usar la última buena', 'footer .choices');
    await eventually(() => browser.execute(() => document.querySelector('footer')?.textContent ?? ''), (words) => words.includes('No se ha podido arreglar. Nada ha cambiado.'), { message: 'she is told' });
    assert.match(text(space, root('iris')), /a medias/);
  } finally {
    chmodSync(folder, 0o755);
  }
}));

test('outside-files-15 · a text taken back in Ajustes leaves the notice of the main window too', () => withOpenPart(async ({ browser, space }) => {
  const good = text(space, root('iris'));
  outside.write(space, root('iris'), '---\ntype: Character\ntitle: "a medias\n');
  await waitForCard(browser);
  await healthOfSettings(browser);
  await pressInSettings(browser, 'Elegir');
  await pressInSettings(browser, 'Usar la última buena');
  await eventually(() => text(space, root('iris')), (now) => now === good, { message: 'the last good text back' });
  await browser.switchToWindow('main');
  await gone(browser, 'the notice has nothing left to say');
}));

test('outside-files-16 · the open part is deleted before an earlier change is heard of: its row waits for her, and the part beside it takes its place', () => withOpenPart(async ({ browser, space }) => {
  // Parts are numbered by where they stand: the whole list tells which one left.
  const tree = async () => (await page(browser, 'rows')).map(({ label }) => label);
  const before = await tree();
  await late(browser, 'outside-files', 60_000);
  outside.replace(space, root('iris'), 'Iris enciende el faro.', 'Iris apaga el faro.');
  const first = await eventually(() => untold(browser), Boolean, { timeout: 15_000, message: 'the first notice, on its way' });
  outside.remove(space, PART_2);
  await eventually(() => untold(browser), (count) => count > first, { timeout: 15_000, message: 'the second, on its way too' });
  await tellNow(browser);
  await waitForCard(browser, ({ rows }) => rows.length === 2);
  assert.deepEqual(await tree(), before, 'it stays in the tree until she says');
  await press(browser, 'Ver: 5 (II)');
  await press(browser, 'Quitarla del árbol');
  await eventually(tree, (rows) => rows.length === before.length - 1, { message: 'the tree without it' });
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (I)' && editor.text.includes('Iris dejó el farol'), { message: 'the part beside it in front' });
}));

test('outside-files-17 · the part behind a root is deleted: going back to the text leads to the one beside it, and its row waits with the notice', () => withOpenPart(async ({ browser, space }) => {
  const whole = text(space, PART_2);
  // Parts are numbered by where they stand: a third one says that the second still has its row.
  const fifth = async () => {
    const rows = (await page(browser, 'rows')).map(({ label }) => label);
    return rows.slice(rows.indexOf('Capítulo 5')).slice(0, 4);
  };
  await page(browser, 'click', 'Raíces', 'navigator');
  await eventually(() => page(browser, 'find', 'Iris', 'navigator'), (hits) => hits.length > 0, { message: 'the roots' });
  await openRoot(browser, 'Nora');
  outside.remove(space, PART_2);
  const missing = '5 (II) ya no está en su carpeta';
  assert.equal((await waitForCard(browser)).title, missing);
  // The work's name in the bar goes back to the text; «Atrás» would walk on to the part she was in before.
  await browser.execute(() => document.querySelector('header .level.work').click());
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (I)' && editor.text?.includes('Iris dejó el farol'), { message: 'the part beside it in front' });
  assert.doesNotMatch(await words(browser), /No se ha podido abrir/);
  assert.equal((await card(browser)).title, missing, 'the notice names it as before');
  await page(browser, 'click', 'Ramas', 'navigator');
  assert.deepEqual(await eventually(fifth, (rows) => rows.length === 4, { message: 'the tree' }), ['Capítulo 5', 'Parte (I)', 'Parte (II)', 'Parte (III)'], 'its row waits for her');
  await press(browser, 'Recuperarla');
  await gone(browser);
  assert.equal(text(space, PART_2), whole, 'it is back as it was');
}));
