// gdd:who-knows-1 — the old notes in Raíces › Quién sabe qué say who they are about and until when, from their file, can be filtered
// by who, and each can be taken out: the file goes through the store and the history keeps a copy.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { notebookSpace, WORK } from '../support/notebook.mjs';
import { git, removeSpace } from '../support/space.mjs';
import { eventually, openView, openWork, page } from '../support/ui.mjs';

const NOTES = `${WORK}/notebook/knowledge`;
const IRIS = `${NOTES}/iris-no-sabe.md`;
const NORA = `${NOTES}/nora-ya-lo-sabe.md`;
const note = (title, who, until) => `---\ntype: Knowledge\ntitle: ${title}\nx-vivarium-date: "2026-12-02"\nx-vivarium-who: ${who}\nx-vivarium-until: ${until}\n---\n\n${title}.\n`;

const view = (browser) => browser.execute(() => document.querySelector('vv-who-knows')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
const noteTitles = (browser) => browser.execute(() => [...document.querySelectorAll('vv-who-knows .note-list li .note-title')].map((item) => item.textContent.trim()));

async function inNotes(run) {
  const space = notebookSpace();
  writeFileSync(path.join(space, IRIS), note('Iris no sabe de la carta', 'Iris', 'episodio 6'));
  writeFileSync(path.join(space, NORA), note('Nora ya lo sabe', 'Nora', 'el final'));
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Two notes');
  const app = await launchApp(space);
  try {
    await openWork(app.browser);
    return await run({ browser: app.browser, space });
  } finally {
    try {
      await app.close();
    } finally {
      removeSpace(space);
    }
  }
}

test('who-knows-1 · an old note says who it is about and until when, and the list is filtered by who without touching a file', () => inNotes(async ({ browser, space }) => {
  const before = readFileSync(path.join(space, IRIS), 'utf8');
  await openView(browser, 'Descubrimientos');
  const shown = await eventually(() => view(browser), (text) => text.includes('Nora ya lo sabe'), { message: 'the old notes' });
  assert.match(shown, /Iris no sabe de la carta Quién: Iris · hasta episodio 6/, 'who and until when, from the file');
  assert.equal((await noteTitles(browser)).length, 3, 'the fixture\'s own note and the two');
  await browser.execute(() => {
    // P22 adds the moment's select above the table: the notes' own are found by their names.
    const select = document.querySelector('vv-who-knows ki-select[label="Filtrar por quién"]');
    select.value = 'Iris';
    select.dispatchEvent(new Event('change', { bubbles: true }));
  });
  assert.deepEqual(await eventually(() => noteTitles(browser), (titles) => titles.length === 1, { message: 'the notes of Iris' }), ['Iris no sabe de la carta']);
  // «Hasta» is a field to filter on too.
  await browser.execute(() => {
    const [who, until] = document.querySelectorAll('vv-who-knows vv-knowledge-notes ki-select');
    who.value = '';
    who.dispatchEvent(new Event('change', { bubbles: true }));
    until.value = 'el final';
    until.dispatchEvent(new Event('change', { bubbles: true }));
  });
  assert.deepEqual(await eventually(() => noteTitles(browser), (titles) => titles.length === 1 && titles[0] === 'Nora ya lo sabe', { message: 'the notes that hold until the end' }), ['Nora ya lo sabe']);
  assert.equal(readFileSync(path.join(space, IRIS), 'utf8'), before, 'filtering rewrites nothing');
}));

test('who-knows-1 · «Quitar» asks first, says the file goes and stays in the versions, and removes it through the store', () => inNotes(async ({ browser, space }) => {
  await openView(browser, 'Descubrimientos');
  await eventually(() => noteTitles(browser), (titles) => titles.includes('Nora ya lo sabe'), { message: 'the old notes' });
  await browser.execute(() => document.querySelector('vv-who-knows ki-button[aria-label="Quitar la nota «Nora ya lo sabe»"]').click());
  const text = await eventually(() => browser.execute(() => { const dialog = document.querySelector('vv-who-knows ki-dialog[open]'); return dialog ? `${dialog.getAttribute('heading')} ${dialog.innerText}` : ''; }), Boolean, { message: 'the question before removing' });
  assert.match(text, /¿Quitar «Nora ya lo sabe»\?/);
  assert.match(text, /archivo sale de tu carpeta/);
  assert.match(text, /copia en el historial de versiones/);
  assert.ok(existsSync(path.join(space, NORA)), 'asking removes nothing');
  await page(browser, 'click', 'Cancelar', 'dialog');
  assert.ok(existsSync(path.join(space, NORA)), 'cancelling removes nothing');
  await browser.execute(() => document.querySelector('vv-who-knows ki-button[aria-label="Quitar la nota «Nora ya lo sabe»"]').click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-who-knows ki-dialog[open]'))), Boolean, { message: 'the question again' });
  await page(browser, 'click', 'Quitar', 'dialog');
  await eventually(() => !existsSync(path.join(space, NORA)), Boolean, { message: 'the file gone from the disk' });
  await eventually(() => noteTitles(browser), (titles) => !titles.includes('Nora ya lo sabe'), { message: 'the note leaves the list' });
  const deleted = git(space, 'log', '--diff-filter=D', '--name-only', '--format=', '-1').split('\n').filter(Boolean);
  assert.deepEqual(deleted, [NORA], 'the removal is a version of its own');
  assert.match(git(space, 'show', `HEAD~1:${NORA}`), /Nora ya lo sabe/, 'the version before holds it');
  assert.ok(existsSync(path.join(space, IRIS)), 'the other note stays');
}));
