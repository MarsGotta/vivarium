// gdd:practice-guide-1, practice-guide-2, practice-guide-3, practice-guide-4, practice-guide-5, practice-guide-6, practice-guide-7 — The practice guide and its
// log: documents of the author space, opened from the foot of the navigator, saved as the author pauses.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, typeAtEnd, chooseFromSpaceMenu, showsPhrase, waitForLibrary } from '../support/ui.mjs';
import { showText } from '../support/document-views.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const GUIDE = 'practice/narrative-guide.md';
const LOG = 'practice/practice-log.md';

async function withPart2(run) {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    await openWork(app.browser);
    await expandAll(app.browser);
    await openBranch(app.browser, 'Parte (II)');
    await run({ browser: app.browser, space });
  } finally {
    await app.close();
    removeSpace(space);
  }
}

/** The guide is a document of the editor: what the author types goes at the end of its last paragraph. */
const writeInGuide = (browser, text) => typeAtEnd(browser, -1, text, { gap: 20 });
const back = (browser) => page(browser, 'click', 'Atrás', 'titleBar');

test('practice-guide-1 · the author space menu at the foot of the lateral lists «Tu voz», «Guía de práctica» and «Ajustes» in that order', () => withPart2(async ({ browser }) => {
  await browser.execute(() => document.querySelector('#space-menu').click());
  const words = await eventually(() => page(browser, 'shownWords', null), (shown) => shown.includes('Tu voz'), { message: 'the space menu' });
  const rows = ['Tu voz', 'Guía de práctica', 'Ajustes'].map((label) => words.indexOf(label));
  assert.ok(rows.every((at) => at >= 0), `the menu shows the three entries: ${words.slice(-6).join(' | ')}`);
  assert.deepEqual([...rows].sort((a, b) => a - b), rows, 'in that order');
}));

test('practice-guide-2 and practice-guide-3 · with no guide the screen offers to create it from the kit, and what is written is saved as the author pauses', () => withPart2(async ({ browser, space }) => {
  await chooseFromSpaceMenu(browser, 'Guía de práctica');
  await eventually(() => page(browser, 'shownWords', null), (words) => words.includes('Aún no tienes una guía de práctica'), { message: 'the screen saying there is no guide' });
  assert.ok(!existsSync(path.join(space, GUIDE)), 'opening creates nothing');
  await page(browser, 'click', 'Crear la guía', null);
  await eventually(() => existsSync(path.join(space, GUIDE)), Boolean, { message: 'the guide created' });
  assert.match(readFileSync(path.join(space, GUIDE), 'utf8'), /^# Guía de práctica\n\n## Ahora\n/, 'the kit\'s starting text');
  const seed = readFileSync(path.join(space, GUIDE), 'utf8');
  // P19: the guide opens in its Vista; this check writes in its text, which «Texto» shows.
  await showText(browser);
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-practice .ProseMirror'))), Boolean, { message: 'the document to edit, in the editor and not in a text box' });
  assert.equal(await browser.execute(() => document.querySelector('vv-practice textarea')), null, 'no Markdown box');
  await writeInGuide(browser, ' Una frase mía.');
  const saved = await eventually(() => readFileSync(path.join(space, GUIDE), 'utf8'), (now) => now.includes('Una frase mía.'), { timeout: 8000, message: 'the pause saving what was written' });
  assert.ok(saved.startsWith('# Guía de práctica\n\n## Ahora\n') && saved.length > seed.length, 'the headings and the rest of the file are as they were');
  assert.equal(saved.replace(' Una frase mía.', ''), seed, 'nothing else changed: the author\'s bytes are kept');
}));

test('practice-guide-4 · going back returns to the same work, branch and text', () => withPart2(async ({ browser, space }) => {
  await typeAtEnd(browser, -1, ' Una frase más.', { gap: 20 });
  await chooseFromSpaceMenu(browser, 'Guía de práctica');
  await eventually(() => page(browser, 'shownWords', null), (words) => words.includes('Bitácora de práctica') === false && words.includes('Aún no tienes una guía de práctica'), { message: 'the guide' });
  await back(browser);
  const shown = await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { message: 'part 2 open again' });
  assert.ok(shown.blocks.at(-1).text.endsWith('Una frase más.'), `the sentence is in the text: ${shown.blocks.at(-1).text}`);
  await sleep(500);
  assert.ok(readFileSync(path.join(space, 'tidewater/branches/ep3-harvest-festival/ch-05-iris/part-2.md'), 'utf8').includes('Una frase más.'), 'and it is saved');
}));

test('practice-guide-5 · the log opens from the guide once it exists', () => withPart2(async ({ browser, space }) => {
  await chooseFromSpaceMenu(browser, 'Guía de práctica');
  await page(browser, 'click', 'Crear la guía', null);
  await eventually(() => existsSync(path.join(space, GUIDE)), Boolean, { message: 'the guide created' });
  assert.deepEqual((await page(browser, 'find', 'Abrir la bitácora de práctica', null)), [], 'no way into a log that does not exist');
  // The log is made by the close, which belongs to another change: here it is as the author could have made it.
  writeFileSync(path.join(space, LOG), '# Bitácora de práctica\n\n## 2026-12-10\n\nSubtexto: dos escenas.\n');
  await back(browser);
  await eventually(() => page(browser, 'rows'), (rows) => rows.length > 0, { message: 'the work again' });
  await chooseFromSpaceMenu(browser, 'Guía de práctica');
  await page(browser, 'click', 'Abrir la bitácora de práctica', null);
  const shown = await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.blocks.some((block) => block.text.includes('Subtexto: dos escenas.')), { message: 'the log as a document' });
  assert.ok(shown.blocks[0].text.includes('Bitácora de práctica'), 'its title is a heading of the editor');
  await writeInGuide(browser, ' Otra línea.');
  await eventually(() => readFileSync(path.join(space, LOG), 'utf8'), (saved) => saved.includes('Otra línea.'), { timeout: 8000, message: 'the log saved' });
}));

/** Whether a page of the author space (the guide, Tu voz, Preferencias, Topes) is in the window. */
const authorPageShown = (browser) => browser.execute(() => Boolean(document.querySelector('vv-practice, vv-voice, vv-preferences, vv-caps')));

test('practice-guide-6 · from the guide, «Tu voz» shows the voice in its place, and «Biblioteca» then leads to the library with no page over it', () => withPart2(async ({ browser }) => {
  await chooseFromSpaceMenu(browser, 'Guía de práctica');
  await eventually(() => page(browser, 'shownWords', null), (words) => showsPhrase(words, 'Aún no tienes una guía de práctica'), { message: 'the guide' });
  await chooseFromSpaceMenu(browser, 'Tu voz');
  await eventually(() => page(browser, 'shownWords', null), (words) => showsPhrase(words, 'Voz actual'), { message: 'the voice screen in the centre' });
  assert.equal(await browser.execute(() => Boolean(document.querySelector('vv-practice'))), false, 'the guide gave way to the voice');
  await chooseFromSpaceMenu(browser, 'Biblioteca');
  await waitForLibrary(browser);
  assert.equal(await authorPageShown(browser), false, 'no page of the author space is left over the library');
}));

test('practice-guide-7 · «Biblioteca» from the guide saves what was just typed in it and leads to the library', () => withPart2(async ({ browser, space }) => {
  await chooseFromSpaceMenu(browser, 'Guía de práctica');
  await page(browser, 'click', 'Crear la guía', null);
  await eventually(() => existsSync(path.join(space, GUIDE)), Boolean, { message: 'the guide created' });
  // P19: the guide opens in its Vista; this check writes in its text, which «Texto» shows.
  await showText(browser);
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-practice .ProseMirror'))), Boolean, { message: 'the guide to edit' });
  await writeInGuide(browser, ' Antes de irme.');
  await chooseFromSpaceMenu(browser, 'Biblioteca');
  await waitForLibrary(browser);
  assert.equal(await authorPageShown(browser), false, 'no page of the author space is left over the library');
  assert.ok(readFileSync(path.join(space, GUIDE), 'utf8').includes('Antes de irme.'), 'what was typed in the guide is saved');
}));

test('practice-guide-8 · while the log is on its way nothing can be typed in the guide it takes the place of, and it can once it is there', () => withPart2(async ({ browser, space }) => {
  const writable = () => browser.execute(() => document.querySelector('vv-practice .ProseMirror')?.isContentEditable ?? null);
  await chooseFromSpaceMenu(browser, 'Guía de práctica');
  await page(browser, 'click', 'Crear la guía', null);
  await eventually(() => existsSync(path.join(space, GUIDE)), Boolean, { message: 'the guide created' });
  writeFileSync(path.join(space, LOG), '# Bitácora de práctica\n\n## 2026-12-10\n\nSubtexto: dos escenas.\n');
  await back(browser);
  await eventually(() => page(browser, 'rows'), (rows) => rows.length > 0, { message: 'the work again' });
  await chooseFromSpaceMenu(browser, 'Guía de práctica');
  await showText(browser);
  await eventually(writable, Boolean, { message: 'the guide to edit' });
  await writeInGuide(browser, ' Antes de cambiar.');
  await slow(browser, 'open_space_document', 3_000);
  await page(browser, 'click', 'Abrir la bitácora de práctica', null);
  await eventually(() => answersHeld(browser), (held) => held === 1, { message: 'the log on its way' });
  assert.equal(await writable(), false, 'the guide is on screen, and closed');
  await eventually(() => page(browser, 'editor'), (editor) => editor.blocks?.some((block) => block.text.includes('Subtexto: dos escenas.')), { message: 'the log' });
  await eventually(writable, Boolean, { message: 'the log can be written' });
  assert.ok(readFileSync(path.join(space, GUIDE), 'utf8').includes('Antes de cambiar.'), 'what was typed before is in the guide');
}));

test('practice-guide-4 · opened from the library, its bar has «Atrás», as every page of the author space', async () => {
  const space = makeSpace();
  mkdirSync(path.join(space, 'practice'), { recursive: true });
  writeFileSync(path.join(space, GUIDE), '# Guía de práctica\n\nAhora: subtexto en el diálogo.\n');
  const app = await launchApp(space);
  try {
    await waitForLibrary(app.browser);
    await eventually(() => page(app.browser, 'find', 'Guía de práctica', 'library'), (hits) => hits.length > 0, { message: 'the way to the guide' });
    await page(app.browser, 'click', 'Guía de práctica', 'library');
    await eventually(() => app.browser.execute(() => Boolean(document.querySelector('vv-practice .bar ki-icon-button'))), Boolean, { message: '«Atrás» in its bar' });
    await app.browser.execute(() => document.querySelector('vv-practice .bar ki-icon-button').click());
    await eventually(() => app.browser.execute(() => !document.querySelector('vv-practice') && Boolean(document.querySelector('vv-library'))), Boolean, { message: 'the library again' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});
