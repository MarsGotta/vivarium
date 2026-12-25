// gdd:who-knows-1, gdd:E46 — Raíces › Quién sabe qué (P22) is computed from the Secret roots at the end of a part: a table of
// secrets and characters whose changes are written in the secret; the old notes of the notebook still show there, read-only.
// Updated for P22: the list of «Lo saben»/«No lo saben» is now that table, and a secret opens from the detail at its right.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { authorFiles, inNotebook } from '../support/notebook.mjs';
import { inRoots, ROOTS } from '../support/roots.mjs';
import { launchApp } from '../support/app.mjs';
import { makeSpace, removeSpace, snapshotDiff } from '../support/space.mjs';
import { eventually, openView, openWork, page } from '../support/ui.mjs';

const LETTERS = `${ROOTS}/secrets/letters.md`;
const view = (browser) => browser.execute(() => document.querySelector('vv-who-knows')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
const cross = (browser, name) => browser.execute((name) => document.querySelector(`vv-who-knows button.cross[aria-label^="${name},"]`)?.getAttribute('aria-label') ?? '', name);
const side = (browser) => browser.execute(() => document.querySelector('vv-who-knows aside')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
const press = (browser, selector, words) => eventually(() => browser.execute((selector, words) => {
  const found = [...document.querySelectorAll(selector)].find((item) => !words || item.textContent.trim() === words || item.getAttribute('aria-label')?.startsWith(words));
  found?.click();
  return Boolean(found);
}, selector, words ?? null), Boolean, { message: `${words ?? selector} to press` });
const drafts = (browser) => browser.execute(() => {
  const toggle = document.querySelector('vv-who-knows ki-switch');
  toggle.checked = !toggle.checked;
  toggle.dispatchEvent(new Event('change', { bubbles: true }));
});
const says = (browser, name, words) => eventually(() => cross(browser, name), (label) => label.includes(words), { message: `${name}: ${words}` });

test('who-knows-1 · the table crosses each secret with each character, from the secrets, and writes nothing', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  await openView(browser, 'Quién sabe qué');
  const shown = await eventually(() => view(browser), (text) => text.includes('Las cartas'), { message: 'the secrets in the view' });
  assert.match(shown, /Lo sabe, y desde cuándo/);
  assert.match(shown, /Nora/);
  // The old note of the notebook is still there to read, with no way to edit it from here.
  assert.match(shown, /Notas de antes/);
  assert.match(shown, /Iris no sabe de las cartas/);
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-who-knows textarea').length), 0);
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
  await press(browser, 'vv-who-knows button.cross', 'Nora');
  await press(browser, 'vv-who-knows ki-button', 'Abrir el secreto');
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

test('E46 · a suspicion draws a half circle from its part, goes away without drafts, is written in the secret and is undone', () => inRoots(async (browser, space) => {
  const file = path.join(space, LETTERS);
  const before = readFileSync(file, 'utf8');
  await openView(browser, 'Quién sabe qué');
  await says(browser, 'Nora Vance', 'lo sabe desde');
  await says(browser, 'Iris Calloway', 'no lo sabe');
  await press(browser, 'vv-who-knows button.cross', 'Iris Calloway');
  await eventually(() => side(browser), (text) => text.includes('En este momento'), { message: 'the detail at the right' });
  await press(browser, 'vv-who-knows aside .vv-seg button', 'Lo sospecha');
  await says(browser, 'Iris Calloway', 'lo sospecha desde');
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-who-knows button.cross .vv-sabe[data-s="medio"]').length), 1);
  assert.match(await side(browser), /Borrador\. Será firme cuando la publiques\./);
  assert.match(readFileSync(file, 'utf8'), /iris-calloway\.md[\s\S]*certainty[\s\S]*suspects/);
  await drafts(browser);
  await says(browser, 'Iris Calloway', 'no lo sabe');
  await drafts(browser);
  await says(browser, 'Iris Calloway', 'lo sospecha desde');
  await press(browser, 'vv-who-knows vv-toast ki-button', 'Deshacer');
  await says(browser, 'Iris Calloway', 'no lo sabe');
  assert.equal(readFileSync(file, 'utf8'), before);
}));

test('P22 · a work with no secrets says how the first one appears', async () => {
  const space = makeSpace();
  let app;
  try {
    app = await launchApp(space);
    await openWork(app.browser);
    await page(app.browser, 'click', 'Raíces', 'navigator');
    await openView(app.browser, 'Quién sabe qué');
    await eventually(() => view(app.browser), (text) => text.includes('Crea un secreto en Raíces'), { message: 'the empty state' });
  } finally {
    await app?.close();
    removeSpace(space);
  }
});
