// What the author sees is what is kept (E15): a line of a block still empty never keeps the rest of the part from being saved, and
// a cell of a table, which is one line in the file, is one line in the editor too.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { withDrafts } from '../support/ai-drafts.mjs';
import { press } from '../support/blocks.mjs';
import { offered, typeKeys } from '../support/insert.mjs';
import { PART_2 } from '../support/paths.mjs';
import { text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const LAST = 'Ellas dos conocían el muelle.';

/** Opens a new line under the first paragraph and puts in it the block with this id of the «/» menu. */
async function insert(browser, action) {
  await page(browser, 'caret', 0, 'end');
  await browser.keys('Enter');
  await typeKeys(browser, '/');
  await eventually(() => offered(browser), (rows) => rows.length > 0, { message: 'the menu is open' });
  await browser.execute((id) => document.querySelector(`.slash-menu [data-action="${id}"]`).click(), action);
  await sleep(300);
}

const saved = (space, words, message) => eventually(() => text(space, PART_2), (source) => source.includes(words), { timeout: 12_000, message });

/** Pastes a piece of a page, as it comes from another program. */
const paste = (browser, html) => browser.execute((given) => {
  const data = new DataTransfer();
  data.setData('text/html', given);
  data.setData('text/plain', 'sin formato');
  document.querySelector('.prose-host > .ProseMirror').dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
}, html);

test('empty-lines-1 · E15: with the item of a list still empty, what is written elsewhere is saved', () => withDrafts(async (browser, space) => {
  await insert(browser, 'bullet');
  await typeKeys(browser, 'uno');
  await browser.keys('Enter');
  await saved(space, '- uno\n-\n\n', 'the list with its empty item');
  await page(browser, 'caret', -1, 'end');
  await typeKeys(browser, ' Siempre.');
  await saved(space, `${LAST} Siempre.`, 'the words of the last paragraph');
}));

test('empty-lines-2 · E15: a list with nothing in it is not written, and what is written elsewhere is saved', () => withDrafts(async (browser, space) => {
  const before = text(space, PART_2);
  await insert(browser, 'ordered');
  await page(browser, 'caret', -1, 'end');
  await typeKeys(browser, ' Siempre.');
  await saved(space, `${LAST} Siempre.`, 'the words of the last paragraph');
  assert.equal(text(space, PART_2), before.replace(LAST, `${LAST} Siempre.`), 'nothing else changed');
}));

test('empty-lines-3 · E15: with the line Enter opens in a quote still empty, the rest is saved', () => withDrafts(async (browser, space) => {
  await insert(browser, 'quote');
  await typeKeys(browser, 'uno');
  await browser.keys('Enter');
  await saved(space, '> uno\n\n', 'the quote');
  await typeKeys(browser, 'dos');
  await saved(space, '> uno\n>\n> dos\n\n', 'the two lines of the quote');
}));

test('empty-lines-4 · E15: an item with two paragraphs is saved, and what is written after it too', () => withDrafts(async (browser, space) => {
  await page(browser, 'caret', 0, 'end');
  await browser.keys('Enter');
  await paste(browser, '<ol><li><p>uno</p><p>uno y medio</p></li><li><p>dos</p></li></ol>');
  await saved(space, '1. uno\n\n   uno y medio\n', 'the item with its two paragraphs');
  await page(browser, 'caret', -1, 'end');
  await typeKeys(browser, ' Siempre.');
  await saved(space, `${LAST} Siempre.`, 'the words written after it');
}));

test('empty-lines-5 · E15: italics that take in the space beside them never keep the part from being saved', () => withDrafts(async (browser, space) => {
  await page(browser, 'caret', 0, 'end');
  await browser.keys('Enter');
  await typeKeys(browser, 'Hacia el ');
  await press(browser, 'i', ['meta']);
  await typeKeys(browser, 'faro ');
  await saved(space, 'Hacia el *faro*', 'the words, with the space she has just typed in italics');
  await typeKeys(browser, 'viejo ');
  await press(browser, 'i', ['meta']);
  await typeKeys(browser, 'y vuelta.');
  await saved(space, 'Hacia el *faro viejo* y vuelta.\n', 'the words in italics, and the space after them in none');
  assert.equal(await browser.execute(() => [...document.querySelectorAll('.vv-prose em')].map((em) => em.textContent).join('|')), 'faro viejo ');
  await page(browser, 'caret', -1, 'end');
  await browser.keys('Enter');
  await paste(browser, '<p>Una<b> frase </b>corta, <i>y otra</i>; 3 * 4 * 5.</p>');
  await saved(space, 'Una **frase** corta, *y otra*; 3 \\* 4 \\* 5.', 'what is pasted, with its asterisks');
}));

test('table-cells-1 · E15: Enter in a cell is a space, and the marks of a list are words there', () => withDrafts(async (browser, space) => {
  await insert(browser, 'table');
  await typeKeys(browser, 'peras');
  await browser.keys('Enter');
  await typeKeys(browser, 'uvas');
  await browser.keys('Tab');
  await typeKeys(browser, '1. higos');
  await saved(space, '| peras uvas | 1. higos |  |', 'the cells as they are read');
  const cells = await browser.execute(() => [...document.querySelectorAll('.vv-prose th')].map((cell) => [cell.children.length, cell.textContent]));
  assert.deepEqual(cells, [[1, 'peras uvas'], [1, '1. higos'], [1, '']], 'the editor shows what is kept');
}));

test('table-cells-2 · E15: a list pasted inside a cell keeps all its words', () => withDrafts(async (browser, space) => {
  await page(browser, 'caret', 0, 'end');
  await browser.keys('Enter');
  await paste(browser, '<table><tr><td><ul><li>uno</li><li>dos <b>tres</b></li></ul></td><td><p>cuatro</p><p>cinco</p></td></tr></table>');
  await saved(space, '| uno dos **tres** | cuatro cinco |', 'the words of the two cells');
}));

test('table-cells-3 · the «/» menu of a cell offers what fits in a line', () => withDrafts(async (browser) => {
  await insert(browser, 'table');
  await typeKeys(browser, '/');
  const rows = await eventually(() => offered(browser), (found) => found.length > 0, { message: 'the menu is open' });
  for (const block of ['Lista', 'Título 1', 'Cita', 'Tabla', 'Imagen', 'Código']) assert.ok(!rows.includes(block), `«${block}» does not fit in a cell`);
  assert.ok(rows.includes('Fecha'), 'a date does');
}));
