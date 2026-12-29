// gdd:who-knows-1 — «Descubrimientos» (P22) is read from the roots that keep who knows them, and writes nothing to be looked
// at; the old notes of the notebook still show there, read-only. Corrected for E142 and E170: the table of secrets and
// characters gave way to moments and lines, so its crosses, half circles and drafts switch (E46) are gone; changing what a
// person knows from the view is checked in discoveries.test.mjs.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { authorFiles, inNotebook } from '../support/notebook.mjs';
import { launchApp } from '../support/app.mjs';
import { makeSpace, removeSpace, snapshotDiff } from '../support/space.mjs';
import { eventually, openView, openWork, page, openVistas } from '../support/ui.mjs';

const press = (browser, selector, words) => eventually(() => browser.execute((selector, words) => {
  const found = [...document.querySelectorAll(selector)].find((item) => !words || item.textContent.trim() === words);
  found?.click();
  return Boolean(found);
}, selector, words ?? null), Boolean, { message: `${words ?? selector} to press` });
const view = (browser) => browser.execute(() => document.querySelector('vv-who-knows')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
test('who-knows-1 · the view reads each secret from its root, shows the old notes and writes nothing', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  await openView(browser, 'Descubrimientos');
  // What already happened is folded under «Ya pasó».
  await press(browser, 'vv-who-knows button.label');
  const shown = await eventually(() => view(browser), (text) => text.includes('Las cartas'), { message: 'the secrets in the view' });
  assert.match(shown, /Quién se entera de qué/);
  assert.match(shown, /Nora/);
  // The old note of the notebook is still there to read, with no way to edit it from here.
  assert.match(shown, /Notas de antes/);
  assert.match(shown, /Iris no sabe de las cartas/);
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-who-knows textarea').length), 0);
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
  await press(browser, 'vv-who-knows button.row');
  await press(browser, 'vv-who-knows ki-button', 'Abrir la raíz');
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Las cartas', { message: 'the secret where it lives' });
  // S19 of the second review: the lateral shows where the secret lives; its type opens and its row is marked and in sight.
  const row = await eventually(() => browser.execute(() => {
    const marked = document.querySelector('nav .root-row[aria-current="page"]');
    if (!marked) return null;
    const box = marked.getBoundingClientRect();
    const list = marked.closest('.scroll').getBoundingClientRect();
    return { name: marked.textContent.trim(), inSight: box.top >= list.top && box.bottom <= list.bottom };
  }), (found) => Boolean(found?.inSight), { message: 'the secret marked and in sight in the lateral' });
  assert.equal(row.name, 'Las cartas');
}));

test('P22, E161 · with nothing that says who knows it, the Árbol offers no Descubrimientos', async () => {
  const space = makeSpace();
  let app;
  try {
    app = await launchApp(space);
    await openWork(app.browser);
    await openVistas(app.browser);
    assert.equal((await page(app.browser, 'find', 'Calendario', 'navigator')).length, 1, 'the views it does have are listed');
    assert.equal((await page(app.browser, 'find', 'Descubrimientos', 'navigator')).length, 0);
  } finally {
    await app?.close();
    removeSpace(space);
  }
});
