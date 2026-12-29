// gdd:who-knows-1 — an old note about who knows what is read in Raíces › Quién sabe qué, and only there (owner's decision of
// 26 December 2026): its «Frases retiradas» come out under it, and whatever opens such a note takes her to it, never to a Cuaderno
// that does not show it.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { authorFiles, detail, notebookSpace, openNotebook, openRow, WORK } from '../support/notebook.mjs';
import { pressReview, waitForResult } from '../support/norm.mjs';
import { crumbs } from '../support/search.mjs';
import { git, removeSpace } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, openBranch, openView, openWork, page } from '../support/ui.mjs';

const KNOWLEDGE = 'notebook/knowledge';
const PLAIN = `${KNOWLEDGE}/lena-no-pregunta.md`;
const PHRASES = ['Theo no se enteró de nada', 'el muelle olía a sal'];

const files = {
  [`${KNOWLEDGE}/theo-lo-sabe.md`]: `---\ntype: Knowledge\ntitle: Theo lo sabe desde el principio\nx-vivarium-date: "2026-12-02"\nx-vivarium-who: Theo\nx-vivarium-retired-phrases:\n${PHRASES.map((phrase) => `  - ${phrase}\n`).join('')}---\n\nTheo lo sabe.\n`,
  [PLAIN]: '---\ntype: Knowledge\ntitle: Lena no pregunta\nx-vivarium-date: "2026-12-03"\nx-vivarium-who: Lena\n---\n\nLena guardaba el farol azul. Ver [el plan](plan.md).\n',
  'notebook/decisions/el-farol.md': '---\ntype: Decision\ntitle: El farol ya no es azul\nx-vivarium-decided-on: "2026-12-12"\nx-vivarium-retired-phrases:\n  - el farol azul\nx-vivarium-state: decidida\n---\n\nEl farol es verde.\n',
};

async function inNotes(run) {
  const space = notebookSpace();
  for (const [name, words] of Object.entries(files)) writeFileSync(path.join(space, WORK, name), words);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Old notes');
  const app = await launchApp(space);
  try {
    await openWork(app.browser);
    const before = authorFiles(space);
    await run(app.browser);
    assert.deepEqual(authorFiles(space), before, 'reading an old note writes nothing');
  } finally {
    try {
      await app.close();
    } finally {
      removeSpace(space);
    }
  }
}

/** What Quién sabe qué shows of its old notes: each with the state of its button and the phrases under it. */
const notes = (browser) => browser.execute(() => [...document.querySelectorAll('vv-who-knows .note-list > li')].map((row) => {
  const button = [...row.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === 'Frases retiradas');
  const box = row.getBoundingClientRect();
  return {
    title: row.querySelector('.note-title').textContent.trim(),
    open: button ? button.getAttribute('aria-expanded') : null,
    phrases: [...row.querySelectorAll('.note-phrases [data-phrase]')].map((phrase) => phrase.textContent.trim()),
    seen: box.top >= 0 && box.bottom <= window.innerHeight,
    focused: row.contains(document.activeElement),
  };
}));
const named = async (browser, title) => (await notes(browser)).find((note) => note.title === title);

const press = (browser, title) => browser.execute((title) => {
  const row = [...document.querySelectorAll('vv-who-knows .note-list > li')].find((item) => item.querySelector('.note-title').textContent.trim() === title);
  [...row.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === 'Frases retiradas').click();
}, title);

/** She is at the note, in Quién sabe qué: it is on screen, it has the keys, and no Cuaderno is over it. */
async function atNote(browser, title, message) {
  const note = await eventually(() => named(browser, title), (found) => Boolean(found?.seen && found.focused), { message });
  assert.match(await crumbs(browser), /Descubrimientos/, message);
  assert.equal(await browser.execute(() => Boolean(document.querySelector('vv-notebook-pane')?.checkVisibility())), false, 'the Cuaderno is not on screen');
  return note;
}

test('who-knows-1 · «Frases retiradas» opens them under the note, in the same page, and closes them', () => inNotes(async (browser) => {
  await openView(browser, 'Descubrimientos');
  await eventually(() => notes(browser), (all) => all.length === 3, { message: 'the old notes' });
  assert.deepEqual((await named(browser, 'Lena no pregunta')).open, null, 'a note without phrases has no button');
  assert.equal((await named(browser, 'Theo lo sabe desde el principio')).open, 'false');
  await press(browser, 'Theo lo sabe desde el principio');
  const open = await eventually(() => named(browser, 'Theo lo sabe desde el principio'), (note) => note.phrases.length > 0, { message: 'the phrases under the note' });
  assert.deepEqual([open.open, open.phrases], ['true', PHRASES]);
  assert.match(await crumbs(browser), /Descubrimientos/, 'she stays where she was');
  await press(browser, 'Theo lo sabe desde el principio');
  await eventually(() => named(browser, 'Theo lo sabe desde el principio'), (note) => note.open === 'false' && note.phrases.length === 0, { message: 'closed again' });
}));

test('who-knows-1 · «Ir a la frase» of a decision still told in an old note takes her to that note', () => inNotes(async (browser) => {
  await openNotebook(browser);
  await openRow(browser, 'El farol ya no es azul');
  await eventually(() => detail(browser), (words) => words.includes('Ir a la frase'), { message: 'the decision is still told in the note' });
  await page(browser, 'click', 'Ir a la frase', 'editor');
  await atNote(browser, 'Lena no pregunta', 'the note that tells it');
}));

test('who-knows-1 · «Ver la decisión» of a phrase an old note retired takes her to that note with its phrases open', () => inNotes(async (browser) => {
  await openBranch(browser, 'Parte (II)');
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El muelle olía a sal'), { message: 'part 2' });
  await pressReview(browser);
  await waitForResult(browser);
  // The part also tells the phrase of a decision of the Cuaderno: the card pressed is the one of the old note.
  await eventually(() => browser.execute(() => {
    const card = [...document.querySelectorAll('vv-retired-cards .card')].find((item) => item.textContent.includes('Theo lo sabe desde el principio'));
    card?.querySelector('ki-button').click();
    return Boolean(card);
  }), Boolean, { message: 'the card of the phrase' });
  const note = await atNote(browser, 'Theo lo sabe desde el principio', 'the note that retired it');
  assert.deepEqual([note.open, note.phrases], ['true', PHRASES]);
}));

test('who-knows-1 · Salud opens an old note where it is read, also with Quién sabe qué already on screen', () => inNotes(async (browser) => {
  const main = await browser.getWindowHandle();
  await chooseFromSpaceMenu(browser, 'Ajustes');
  await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'));
  await browser.switchToWindow('settings');
  await eventually(() => page(browser, 'find', 'Modelos y salud'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Modelos y salud');
  const open = () => browser.execute(() => {
    const row = [...document.querySelectorAll('vv-health-settings ki-list-item')].find((item) => item.textContent.includes('Lena no pregunta'));
    row?.querySelector('ki-button').shadowRoot.querySelector('button').click();
    return Boolean(row);
  });
  for (const from of ['the editor', 'Descubrimientos']) {
    await eventually(open, Boolean, { message: 'the note whose link leads nowhere' });
    await browser.switchToWindow(main);
    await atNote(browser, 'Lena no pregunta', `opened from Salud over ${from}`);
    await browser.execute(() => document.activeElement?.blur());
    await browser.switchToWindow('settings');
  }
  await browser.switchToWindow(main);
}));
