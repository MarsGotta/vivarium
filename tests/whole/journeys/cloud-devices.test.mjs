// «Copia en la nube» (P25) between two devices: what arrives, what is merged alone, what is asked and what comes back.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { PART, catchUp, says, send, twoDevices, words } from '../support/cloud.mjs';
import { click } from '../support/new-tree.mjs';
import { text } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';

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
  await mac.browser.execute(() => [...document.querySelectorAll('vv-cloud-changes .row')].find((row) => row.textContent.includes('Junta')).click());
  await says(mac.browser, 'De tu iPhone');
  await says(mac.browser, 'De este Mac');
  await says(mac.browser, 'La lámpara');
  await says(mac.browser, 'iPhone');
  await click(mac.browser, 'La lámpara').catch(() => mac.browser.execute(() => [...document.querySelectorAll('vv-cloud-changes .row')].find((row) => row.textContent.includes('La lámpara')).click()));
  await says(mac.browser, 'Nora deja la lámpara encendida.');
  await click(mac.browser, 'Abrir');
  await says(mac.browser, 'Nora deja la lámpara encendida.');
});

test('E121 · what arrives while a part is open waits for her, is told and does not move the cursor', async (t) => {
  const { copy, mac, phone } = await twoDevices(t);
  await click(mac.browser, path.basename(mac.space));
  await openWork(mac.browser);
  await eventually(() => page(mac.browser, 'rows'), (rows) => rows.length > 0);
  await openPartTwo(mac.browser);
  await page(mac.browser, 'caret', 0, 'end');
  change(phone.space, LAST, 'Durante mucho rato solo se oyó el agua contra los pilotes.');
  await send(phone, copy);
  const caret = () => mac.browser.execute(() => {
    const at = getSelection();
    return `${at.anchorNode?.textContent}@${at.anchorOffset}`;
  });
  const before = await caret();
  // What coming back to the window does, which a window off every screen cannot do.
  await mac.browser.execute(() => window.__TAURI_INTERNALS__.invoke('catch_up_cloud'));
  await eventually(() => text(mac.space, PART), (now) => now.includes('mucho rato'), { message: 'it arrived' });
  await eventually(() => page(mac.browser, 'editor'), (editor) => editor.text.includes('mucho rato'), { message: 'and the editor shows it' });
  await says(mac.browser, 'Esta parte ha cambiado en tu iPhone');
  const marked = await mac.browser.execute(() => [...document.querySelectorAll('.vv-outside-new')].map((mark) => mark.textContent).join(' '));
  assert.match(marked, /mucho/, 'what arrived is marked');
  assert.equal(await caret(), before);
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
