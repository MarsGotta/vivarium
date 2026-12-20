// gdd:mentions-8 norm-15 comments-9 — the names of roots, the norm slips and the comments are marked on the
// words of a heading, a list item, a quote and a table cell, where the editor shows them, and the norm fix
// changes only those words: every marker, row and layout of the blocks stays as the file wrote it.
//
// The part is written here from the invented story of Tidewater: nothing reads the product's rules.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { makeListenSpace, openListenPart } from '../support/listen.mjs';
import { marks } from '../support/mentions.mjs';
import { pressComprobar, pressInPanel, waitForResult } from '../support/norm.mjs';
import { LEAVES } from '../support/publish.mjs';
import { ROOTS } from '../support/roots.mjs';
import { removeSpace, text } from '../support/space.mjs';
import { PART_2 } from '../support/paths.mjs';
import { eventually } from '../support/ui.mjs';

const BODY = [
  '# Nora Vance y el faro...',
  '',
  'Nora Vance miró la bahía.',
  '',
  '- Nora Vance sube  despacio',
  '- Theo baja',
  '',
  '> Nora Vance calla "siempre"',
  '',
  '| Quién | Dónde |',
  '|---|---|',
  '| Nora Vance | el faro |',
  '',
].join('\n');

const FIXED_BODY = BODY
  .replace('el faro...', 'el faro…')
  .replace('sube  despacio', 'sube despacio')
  .replace('"siempre"', '«siempre»');

/** A comment saved on a word of the table's header, as a review file keeps it: the words around it, and no placement recorded. */
const COMMENT = {
  version: 1,
  comments: [{
    id: '735bf8e1-f71f-4f20-917a-abac5059a4e7', author: 'ai', label: 'voz', quote: 'Dónde', prefix: 'Quién\n', suffix: '\nNora Vance\nel faro',
    rationale: 'Pregunta por el lugar.', proposal: null, status: 'open', reason: null, createdAt: '2026-12-09T12:00:00Z', thread: [],
  }],
};

function space() {
  const dir = makeListenSpace(BODY, { additions: [['roots', ROOTS]] });
  const leaves = path.join(dir, LEAVES);
  mkdirSync(path.dirname(leaves), { recursive: true });
  writeFileSync(leaves, `${JSON.stringify(COMMENT)}\n`);
  return dir;
}

const underlined = (browser, selector) => browser.execute((selector) => [...document.querySelectorAll(selector)].map((element) => element.textContent), selector);

async function opened(t) {
  const dir = space();
  t.after(() => removeSpace(dir));
  const app = await launchApp(dir);
  t.after(() => app.close());
  await openListenPart(app.browser, 'Nora Vance y el faro');
  return { dir, browser: app.browser };
}

test('mentions-8 · a name is underlined in a heading, a paragraph, a list item, a quote and a table cell', async (t) => {
  const { dir, browser } = await opened(t);
  const before = readFileSync(path.join(dir, PART_2));
  const shown = await eventually(() => marks(browser), (items) => items.length >= 5, { message: 'the five names are underlined' });
  assert.deepEqual(shown, Array(5).fill('Nora Vance'));
  const places = await browser.execute(() => [...document.querySelectorAll('.tiptap .vv-mention')]
    .map((element) => ['h1', 'li', 'blockquote', 'td'].find((selector) => element.closest(selector)) ?? 'p'));
  assert.deepEqual(places.sort(), ['blockquote', 'h1', 'li', 'p', 'td']);
  assert.ok(readFileSync(path.join(dir, PART_2)).equals(before), 'underlining writes nothing');
});

test('comments-9 · a comment stands on a word of a table header, with no place recorded for it, and again after reopening', async (t) => {
  const dir = space();
  t.after(() => removeSpace(dir));
  const original = readFileSync(path.join(dir, PART_2));
  for (const visit of ['first', 'second']) {
    const app = await launchApp(dir);
    try {
      await openListenPart(app.browser, 'Nora Vance y el faro');
      const found = await eventually(() => underlined(app.browser, '.tiptap .vv-leaf[data-comment-id]'), (items) => items.length > 0, { message: `the comment is on its words (${visit} visit)` });
      assert.deepEqual(found, ['Dónde']);
    } finally {
      await app.close();
    }
  }
  assert.ok(readFileSync(path.join(dir, PART_2)).equals(original), 'the part is untouched');
  const saved = JSON.parse(readFileSync(path.join(dir, LEAVES), 'utf8'));
  assert.equal(saved.comments.length, 1, 'the comment is kept once');
});

test('norm-15 · the slips in a heading, a list item and a quote are underlined where they are written and fixed in place', async (t) => {
  const { dir, browser } = await opened(t);
  await pressComprobar(browser);
  await waitForResult(browser);
  const found = await eventually(() => underlined(browser, '.tiptap .vv-norm'), (items) => items.length === 3, { message: 'three slips are underlined' });
  assert.deepEqual(found.sort(), ['  ', '"siempre"', '...'].sort());
  await pressInPanel(browser, 'Arreglar los 3');
  const source = await eventually(() => text(dir, PART_2), (now) => now.includes('«siempre»'), { timeout: 12_000, message: 'the part is fixed' });
  assert.ok(source.endsWith(`${FIXED_BODY}`) || source.includes(FIXED_BODY), `only those words changed:\n${source}`);
  await eventually(() => underlined(browser, '.tiptap .vv-norm'), (items) => items.length === 0, { message: 'no slip is left underlined' });
});
