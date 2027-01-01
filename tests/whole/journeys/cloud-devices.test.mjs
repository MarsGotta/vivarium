// «Copia en la nube» (P25) between two devices: what arrives, what is merged alone, what is asked and what comes back.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { PART, askFor, bareCopy, bring, catchUp, connect, device, openPage, says, send, twoDevices, words } from '../support/cloud.mjs';
import { holdSaveOf } from '../support/hold-rename.mjs';
import { click } from '../support/new-tree.mjs';
import { openNotes, seen } from '../support/notes.mjs';
import { NORA, ROOTS, openRoot, unfoldRootTypes } from '../support/roots.mjs';
import { makeSpace, text } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, openWork, page, type, typeAtEnd } from '../support/ui.mjs';
import { late, untold } from '../support/waits.mjs';

const FIRST = 'El muelle olía a sal y a gasóleo frío de la noche.';
const LAST = 'Durante un rato solo se oyó el agua contra los pilotes.';

const change = (space, from, to) => writeFileSync(path.join(space, PART), readFileSync(path.join(space, PART), 'utf8').replace(from, to));

/** The other device sends what it has and this one asks for it. */
async function exchange(copy, from, to, then) {
  await send(from, copy);
  await catchUp(to, then);
}

test('E128 · E121 · E123 · E126 · a second device brings the space, and changes in different places join by themselves', async (t) => {
  const { copy, mac, phone } = await twoDevices(t);
  assert.equal(text(phone.space, 'tidewater/index.md'), text(mac.space, 'tidewater/index.md'));
  assert.equal(text(phone.space, PART), text(mac.space, PART));

  mkdirSync(path.join(phone.space, 'tidewater', 'notebook', 'notes'), { recursive: true });
  writeFileSync(path.join(phone.space, 'tidewater', 'notebook', 'notes', 'lamp.md'), '---\ntype: Note\ntitle: La lámpara\n---\n\nNora deja la lámpara encendida.\n');
  change(phone.space, LAST, 'Durante mucho rato solo se oyó el agua contra los pilotes.');
  change(mac.space, FIRST, 'El muelle olía a sal.');
  await send(phone, copy);
  await click(mac.browser, 'Poner al día');
  await eventually(() => text(mac.space, PART), (now) => now.includes('mucho rato') && now.includes('El muelle olía a sal.'), { message: 'both changes' });
  // The join writes its files one by one.
  await eventually(() => existsSync(path.join(mac.space, 'tidewater', 'notebook', 'notes', 'lamp.md')), Boolean, { message: 'the note' });
  assert.doesNotMatch(await words(mac.browser), /¿Con cuál|Seguir con la/);

  await says(mac.browser, 'Tus dispositivos');
  await says(mac.browser, 'Junta 1 párrafo de tu iPhone y 1 de este Mac');
  assert.deepEqual(await mac.browser.execute(() => {
    const icon = [...document.querySelectorAll('vv-cloud-changes .row')].find((row) => row.textContent.includes('Junta')).querySelector('ki-icon');
    return [icon.name, icon.shadowRoot.querySelector('svg') !== null];
  }), ['git-merge', true], 'the row of what joined by itself says so with its icon');
  await mac.browser.execute(() => [...document.querySelectorAll('vv-cloud-changes .row')].find((row) => row.textContent.includes('Junta')).click());
  await says(mac.browser, 'De tu iPhone');
  await says(mac.browser, 'De este Mac');
  await says(mac.browser, 'La lámpara');
  await says(mac.browser, 'iPhone');
  await click(mac.browser, 'La lámpara').catch(() => mac.browser.execute(() => [...document.querySelectorAll('vv-cloud-changes .row')].find((row) => row.textContent.includes('La lámpara')).click()));
  await says(mac.browser, 'Nora deja la lámpara encendida.');
  await click(mac.browser, 'Abrir la nota');
  await says(mac.browser, 'Nora deja la lámpara encendida.');

  await chooseFromSpaceMenu(mac.browser, 'Copia en la nube');
  await eventually(() => mac.browser.execute(() => {
    const row = [...document.querySelectorAll('vv-cloud-changes .row')].find((item) => item.textContent.includes('Junta'));
    row?.click();
    return Boolean(row);
  }), Boolean, { message: 'the part both devices changed' });
  await click(mac.browser, 'Ver versiones');
  await eventually(() => page(mac.browser, 'find', 'Versiones de esta rama', 'panel'), (hits) => hits.length > 0, { message: 'its versions in the panel beside it' });
});

test('E128 · she goes into the Library while her trees are still coming, and they come there', async (t) => {
  const copy = bareCopy(t);
  const mac = await device(t);
  await openPage(mac.browser);
  await connect(mac.browser, copy);
  await says(mac.browser, 'Al día');
  // Her voice and her practice guide have come, and the tree stops half way.
  const hold = holdSaveOf('part-2.md');
  t.after(() => hold.releaseAll());
  const { browser, space } = await askFor(t, copy, { env: hold.env });
  t.after(() => hold.dispose());
  await hold.reached();
  await says(browser, 'Ya puedes entrar. El resto sigue llegando.');
  await click(browser, 'Ir a la Biblioteca');
  await says(browser, 'Trayendo tu obra');
  await says(browser, path.basename(space));
  assert.ok(!existsSync(path.join(space, 'tidewater', 'index.md')), 'the tree is still on its way');
  hold.releaseAll();
  await eventually(() => words(browser), (all) => !all.includes('Trayendo tu obra'), { message: 'the whole space' });
  await openWork(browser);
});

test('E121 · what arrives while a part is open waits for her, is told and does not move the cursor', async (t) => {
  const { copy, mac, phone } = await twoDevices(t);
  await click(mac.browser, path.basename(mac.space));
  await openWork(mac.browser);
  await eventually(() => page(mac.browser, 'rows'), (rows) => rows.length > 0);
  await openPartTwo(mac.browser);
  await page(mac.browser, 'caret', 0, 'end');
  change(phone.space, LAST, 'Durante mucho rato solo se oyó el agua contra los pilotes.');
  const caret = () => mac.browser.execute(() => {
    const at = getSelection();
    return `${at.anchorNode?.textContent}@${at.anchorOffset}`;
  });
  const before = await caret();
  await bringTo(mac, phone, copy);
  await eventually(() => text(mac.space, PART), (now) => now.includes('mucho rato'), { message: 'it arrived' });
  await eventually(() => page(mac.browser, 'editor'), (editor) => editor.text.includes('mucho rato'), { message: 'and the editor shows it' });
  await says(mac.browser, 'Esta parte ha cambiado en tu iPhone');
  const marked = await mac.browser.execute(() => [...document.querySelectorAll('.vv-outside-new')].map((mark) => mark.textContent).join(' '));
  assert.match(marked, /mucho/, 'what arrived is marked');
  assert.equal(await caret(), before);
});

/** What the other device sends is asked for here as coming back to the window does, which a window off every screen cannot do. */
async function bringTo(mac, phone, copy) {
  await send(phone, copy);
  await mac.browser.execute(() => window.__TAURI_INTERNALS__.invoke('catch_up_cloud'));
}

/** A new file of the other device's space, with its folders. */
function make(space, file, said) {
  const whole = path.join(space, 'tidewater', file);
  mkdirSync(path.dirname(whole), { recursive: true });
  writeFileSync(whole, said);
}

test('E121 · a part, a root and a note that arrive are on the screens of the open work, and what she writes there stays', async (t) => {
  const { copy, mac, phone } = await twoDevices(t);
  await click(mac.browser, path.basename(mac.space));
  await openWork(mac.browser);
  await eventually(() => page(mac.browser, 'rows'), (rows) => rows.length > 0);
  await page(mac.browser, 'click', 'Raíces', 'navigator');
  await page(mac.browser, 'click', 'Ramas', 'navigator');
  await openPartTwo(mac.browser);
  make(phone.space, 'branches/ep3-harvest-festival/ch-05-iris/part-3.md', '---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 3\n---\n\nIris volvió sola.\n');
  make(phone.space, 'roots/characters/lena.md', '---\ntype: Character\ntitle: Lena\n---\n\nLleva el faro.\n');
  await typeAtEnd(mac.browser, 0, ' Y se callaron.');
  await bringTo(mac, phone, copy);
  const labels = () => page(mac.browser, 'rows').then((rows) => rows.map((row) => row.label));
  await eventually(labels, (all) => all.some((label) => label.startsWith('Parte (III)')), { message: 'the part in the open tree' });
  const editor = await page(mac.browser, 'editor');
  assert.ok(editor.text.includes('Y se callaron.') && editor.focused, 'what she writes and her place in it');
  await page(mac.browser, 'click', 'Raíces', 'navigator');
  await says(mac.browser, 'Lena');

  await openNotes(mac.browser);
  make(phone.space, 'notebook/notes/lamp.md', '---\ntype: Note\ntitle: La lámpara\n---\n\nNora deja la lámpara encendida.\n');
  await bringTo(mac, phone, copy);
  await seen(mac.browser, (now) => now.rows.some((row) => row.includes('La lámpara')), 'the note in the open Cuaderno');
});

test('E121 · a part she has open and deletes on the other device leaves the tree and the editor here too', async (t) => {
  const { copy, mac, phone } = await twoDevices(t);
  await click(mac.browser, path.basename(mac.space));
  await openWork(mac.browser);
  await eventually(() => page(mac.browser, 'rows'), (rows) => rows.length > 0);
  await openPartTwo(mac.browser);
  const before = await page(mac.browser, 'rows');
  unlinkSync(path.join(phone.space, PART));
  await bringTo(mac, phone, copy);
  await eventually(() => page(mac.browser, 'rows'), (rows) => rows.length === before.length - 1, { message: 'the tree without it' });
  await eventually(() => page(mac.browser, 'editor'), (editor) => !editor.text?.includes(FIRST), { message: 'the part beside it' });
});

test('E121 · a part deleted there behind a root that is in front here leaves the tree at once, and «Atrás» leads to the one beside it', async (t) => {
  const copy = bareCopy(t);
  const mac = await device(t, { space: makeSpace({ additions: [['roots', ROOTS]] }) });
  await openPage(mac.browser);
  await connect(mac.browser, copy);
  await says(mac.browser, 'Al día');
  const phone = await bring(t, copy);
  await openPage(phone.browser);
  await says(phone.browser, 'Al día');
  const { browser } = mac;
  await click(browser, path.basename(mac.space));
  await openWork(browser);
  await eventually(() => page(browser, 'rows'), (rows) => rows.length > 0);
  await openPartTwo(browser);
  const secondParts = (rows) => rows.filter((row) => row.label.startsWith('Parte (II)')).length;
  const before = secondParts(await page(browser, 'rows'));
  await page(browser, 'click', 'Raíces', 'navigator');
  await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'the roots' });
  await unfoldRootTypes(browser);
  await openRoot(browser, 'Nora Vance');
  // Listened for before it is sent: the Mac may ask the copy by itself while she types.
  await late(browser, 'cloud-arrived', 0);
  unlinkSync(path.join(phone.space, PART));
  await send(phone, copy);
  await typeAtEnd(browser, -1, ' Calló.');
  await browser.execute(() => window.__TAURI_INTERNALS__.invoke('catch_up_cloud'));
  // Nothing on the screen changes: the file gone and the page told of it say when the deletion has been taken in.
  await eventually(() => existsSync(path.join(mac.space, PART)), (there) => !there, { message: 'deleted here too' });
  await eventually(() => untold(browser), Boolean, { message: 'the app told of it' });
  const root = await page(browser, 'editor');
  assert.ok(root.title === 'Nora Vance' && root.focused, `the root stays in front with her caret in it: ${JSON.stringify(root)}`);
  // No caret is placed: she goes on where she was.
  await type(browser, ' Y volvió.');
  await eventually(() => text(mac.space, NORA), (now) => now.includes('Calló. Y volvió.'), { message: 'her words saved' });
  await page(browser, 'click', 'Ramas', 'navigator');
  await eventually(() => page(browser, 'rows'), (rows) => rows.length > 0 && secondParts(rows) === before - 1, { message: 'the tree without it' });
  assert.equal((await page(browser, 'editor')).title, 'Nora Vance', 'the root still in front');

  await page(browser, 'click', 'Atrás', 'titleBar');
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (I)' && editor.text?.includes('Iris dejó el farol'), { message: 'the part beside it in front' });
  assert.doesNotMatch(await words(browser), /No se ha podido abrir/);
});

async function openPartTwo(browser, said = FIRST) {
  const rows = await page(browser, 'rows');
  const at = rows.findLastIndex((row) => row.label.startsWith('Parte (II)'));
  await page(browser, 'clickRowAt', at);
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.text.includes(said), { message: 'the part on screen' });
}

test('E124 · two versions of one passage are asked, she can go on writing, and keeping both keeps both', async (t) => {
  const { copy, mac, phone } = await twoDevices(t);
  // The phone's goes up first, and then the Mac changes it: the Mac is the one that finds both.
  change(phone.space, FIRST, 'El muelle olía a brea.');
  await send(phone, copy);
  change(mac.space, FIRST, 'El muelle olía a lluvia.');
  await catchUp(mac, 'Hay dos versiones de un pasaje');
  await says(mac.browser, 'Seguir con la del iPhone');
  await click(mac.browser, path.basename(mac.space));
  await openWork(mac.browser);
  const waits = () => page(mac.browser, 'rows').then((rows) => rows.find((row) => JSON.stringify(row).includes('dos versiones')));
  await eventually(waits, Boolean, { message: 'the branch saying it waits' });
  await openPartTwo(mac.browser, 'a lluvia');
  await click(mac.browser, 'Ver diferencias');
  // Each box holds its version; the words that differ are marked, so the text is read box by box.
  const boxed = () => mac.browser.execute(() => [...document.querySelectorAll('.vv-versions-text')].map((box) => box.textContent).join(' '));
  await eventually(boxed, (both) => both.includes('El muelle olía a brea.') && both.includes('El muelle olía a lluvia.'), { message: 'both versions in the text' });
  await click(mac.browser, 'Decidirlo después');
  await eventually(() => words(mac.browser), (all) => !all.includes('Seguir con la del iPhone'), { message: 'put off' });
  await click(mac.browser, 'Dos versiones por decidir');
  await says(mac.browser, 'Dejar las dos, una detrás de otra');
  await click(mac.browser, 'Dejar las dos, una detrás de otra');
  await eventually(() => text(mac.space, PART), (now) => now.includes('a brea') && now.includes('a lluvia'), { message: 'both passages' });
});

test('E125 · deleted on one device and changed on the other: it stays until she answers', async (t) => {
  const { copy, mac, phone } = await twoDevices(t);
  unlinkSync(path.join(phone.space, PART));
  await send(phone, copy);
  change(mac.space, FIRST, 'El muelle olía a lluvia.');
  await click(mac.browser, 'Poner al día');
  await says(mac.browser, '¿Te quedas con');
  assert.ok(existsSync(path.join(mac.space, PART)));
  await click(mac.browser, 'Quedármela');
  await eventually(() => words(mac.browser), (all) => !all.includes('¿Te quedas con'));
  assert.match(text(mac.space, PART), /a lluvia/);
});
