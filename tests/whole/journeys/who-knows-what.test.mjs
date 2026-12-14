// gdd:who-knows-1 — Raíces › Quién sabe qué is computed from the Secret roots; the old notes of the notebook show there, read-only.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { authorFiles, inNotebook } from '../support/notebook.mjs';
import { snapshotDiff } from '../support/space.mjs';
import { eventually, openView, page } from '../support/ui.mjs';

const view = (browser) => browser.execute(() => document.querySelector('vv-who-knows')?.innerText.replace(/\s+/g, ' ').trim() ?? '');

test('who-knows-1 · the view lists each secret with who knows it and who does not, from the secrets, and writes nothing', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  await openView(browser, 'Quién sabe qué');
  const shown = await eventually(() => view(browser), (text) => text.includes('Las cartas'), { message: 'the secrets in the view' });
  assert.match(shown, /Lo saben/);
  assert.match(shown, /Nora/);
  // The old note of the notebook is still there to read, with no way to edit it from here.
  assert.match(shown, /Notas de antes/);
  assert.match(shown, /Iris no sabe de las cartas/);
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-who-knows textarea, vv-who-knows input').length), 0);
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
  await page(browser, 'click', 'Abrir el secreto Las cartas', 'editor');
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
