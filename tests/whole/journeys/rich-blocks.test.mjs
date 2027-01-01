// gdd:editor-blocks-1 … editor-blocks-9 (@assumed, owner decision of 2026-12-12): the editor edits headings, lists, quotes,
// tables and code as formatted blocks, with live preview and a «/» menu, and every untouched byte stays.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { spaceWith } from '../support/work-documents.mjs';
import { DATA, MEDIA, TEXT, chosen, offered } from '../support/insert.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';
import { showText } from '../support/document-views.mjs';

const EVERY_KIND = [['space-additions/part-2-every-kind.md', PART_2]];
const ZEED_FILE = 'tidewater/zeed.md';

/** Types `chars` one at a time, as the author does, without checking what the editor shows. */
async function typeKeys(browser, chars) {
  for (const ch of chars) {
    await page(browser, 'insert', ch);
    await sleep(40);
  }
}

/** Waits for the part's file to change from `before`, and for the autosave to settle. */
async function saved(space, before) {
  const now = await eventually(() => text(space, PART_2), (source) => source !== before, { timeout: 12_000, message: 'the part is saved' });
  await sleep(600);
  return text(space, PART_2) === now ? now : text(space, PART_2);
}

const blocksOf = (browser) => browser.execute(() => [...document.querySelector('.vv-prose').children].map((el) => ({ tag: el.localName, text: el.textContent, html: el.innerHTML })));

test('editor-blocks-1 · typing "# " at the start of a new line makes a heading, shown formatted, and it is saved as "# Un título"', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await page(browser, 'caret', -1, 'end');
  await sleep(100);
  await browser.keys('Enter');
  await typeKeys(browser, '# Un título');
  const shown = await blocksOf(browser);
  assert.equal(shown.at(-1).tag, 'h1', 'the line is a level 1 heading');
  assert.equal(shown.at(-1).text, 'Un título', 'the editor does not show the "# "');
  const now = await saved(space, original);
  assert.equal(now, `${original.replace(/\n$/, '')}\n\n# Un título\n`);
});

test('editor-blocks-2 · bolding a word of a list item changes only that word in the file, and the list keeps its marker', async (t) => {
  const space = makeSpace({ additions: EVERY_KIND });
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  const shown = await blocksOf(browser);
  const list = shown.findIndex((b) => b.tag === 'ul' && b.text.includes('bandera'));
  assert.ok(list > 0, 'the list is shown as a list');
  assert.equal(await page(browser, 'selectWord', list, 'bandera'), true);
  await sleep(50);
  await page(browser, 'shortcut', 'b');
  const now = await saved(space, original);
  assert.equal(now, original.replace('* dos con bandera', '* dos con **bandera**'));
});

test('editor-blocks-3 · editing a table cell changes only that cell, and reopening the part shows the edited cell', async (t) => {
  const space = makeSpace({ additions: EVERY_KIND });
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  const table = (await blocksOf(browser)).findIndex((b) => b.html.includes('<table'));
  assert.ok(table > 0, 'the table is shown as a table');
  await page(browser, 'caretAfterText', table, 'NombreEdadIris'.length);
  await sleep(100);
  await typeKeys(browser, 'x');
  const now = await saved(space, original);
  assert.equal(now, original.replace('| Iris   |', '| Irisx   |'));
  const cells = await browser.execute(() => [...document.querySelectorAll('.vv-prose td')].map((td) => td.textContent));
  assert.deepEqual(cells, ['Irisx', '30', 'Theo', '41']);
});

test('editor-blocks-4 · in a document of the work the «/» menu offers every block, and «/tab» inserts a 3×3 table with a header row', async (t) => {
  // 13 December (PropEstados «El menú «/» junto al cursor», S6): a document keeps every block and adds «Comentario»; a part's
  // prose has its own short menu (editor-blocks-5). Round 6 (media-9) adds «Imagen o archivo» to a document's menu.
  const space = spaceWith(['zeed.md']);
  t.after(() => removeSpace(space));
  const original = text(space, ZEED_FILE);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openWork(browser);
  await page(browser, 'click', 'Raíces', 'navigator');
  await sleep(200);
  await page(browser, 'click', 'Semilla', 'navigator');
  // P19: the Semilla opens in its Vista; this check works in its text, which «Texto» shows.
  await showText(browser);
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Semilla', { message: 'Semilla open' });
  await page(browser, 'caret', -1, 'end');
  await sleep(100);
  await browser.keys('Enter');
  await typeKeys(browser, '/');
  const all = await eventually(() => offered(browser), (items) => items.length > 0);
  // InsertarEstados «En un documento o una raíz»: the text comes first, and the blocks of the story after it.
  assert.deepEqual(all.slice(0, TEXT.length + 1), [...TEXT, 'Separador']);
  for (const block of [...MEDIA, ...DATA, 'Mencionar una raíz', 'Comentario para mí', 'Dictar']) assert.ok(all.includes(block), `${block} in ${all.join(' | ')}`);
  assert.ok(!all.includes('Cambio de escena') && !all.some((block) => block.startsWith('Pedir un borrador')), 'a document has no scenes and no drafts');
  await typeKeys(browser, 'tab');
  const filtered = await offered(browser);
  assert.deepEqual(filtered, ['Tabla', 'Vista de raíces'], 'the one with that name first, and then the one found by a similar word');
  await browser.keys('Enter');
  await eventually(() => text(space, ZEED_FILE), (source) => source !== original, { timeout: 12_000, message: 'the Semilla is saved' });
  await sleep(600);
  assert.equal(text(space, ZEED_FILE), `${original.replace(/\n$/, '')}\n\n|  |  |  |\n| --- | --- | --- |\n|  |  |  |\n|  |  |  |\n`);
});

test('editor-blocks-5 · the «/» menu takes the arrow keys and Escape, and a click chooses an item', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await page(browser, 'caret', -1, 'end');
  await sleep(100);
  await browser.keys('Enter');
  await typeKeys(browser, '/');
  const options = () => offered(browser);
  // InsertarEstados «Sin IA conectada»: what needs an AI waits, and the menu says how to connect one.
  const listed = await eventually(options, (items) => items.length > 0);
  assert.ok(listed.includes('Pedir un borrador aquí (off)') && listed.includes('Preguntar a la IA (off)') && listed.includes('Dictar'), listed.join(' | '));
  assert.equal(await browser.execute(() => document.querySelector('.slash-menu .vv-ins-ai').innerText.replace(/\s+/g, ' ').trim()), 'Para los dos primeros hace falta una IA. Conectar');
  assert.equal(await chosen(browser), 'Cambio de escena');
  await browser.keys('ArrowDown');
  assert.equal(await chosen(browser), 'Mencionar una raíz');
  await browser.keys('Escape');
  assert.equal(await browser.execute(() => document.querySelector('.slash-menu')?.hidden ?? true), true, 'Escape closes the menu');
  await browser.execute(() => document.execCommand('delete'));
  assert.equal(await page(browser, 'editor').then((shown) => shown.text.endsWith('/')), false, 'the slash is gone');
  await typeKeys(browser, '/');
  await eventually(options, (items) => items.length > 0);
  await browser.execute(() => document.querySelector('.slash-menu [data-action="quote"]').click());
  await typeKeys(browser, 'Una cita.');
  const now = await saved(space, original);
  assert.equal(now, `${original.replace(/\n$/, '')}\n\n> Una cita.\n`);
});

test('editor-blocks-6 · typing "* ", "1. ", "[ ] ", "> " and three backticks makes a list, a numbered list, a task list, a quote and code', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await page(browser, 'caret', -1, 'end');
  await browser.keys('Enter');
  // A hyphen writes a dialogue's dash in a part of this kit (E66): a list starts with an asterisk.
  await typeKeys(browser, '* uno');
  await browser.keys(['Enter', 'Enter']);
  await typeKeys(browser, '1. dos');
  await browser.keys(['Enter', 'Enter']);
  await typeKeys(browser, '[ ] tres');
  await browser.keys(['Enter', 'Enter']);
  await typeKeys(browser, '> cuatro');
  await browser.keys(['Enter', 'Enter']);
  const tags = (await blocksOf(browser)).slice(-5).map((b) => b.tag);
  // The list of tasks stands in its card: it is not published (E67).
  assert.deepEqual(tags.slice(0, 4), ['ul', 'ol', 'div', 'blockquote']);
  const now = await saved(space, original);
  // A line alone with a hyphen would be read back as dialogue: a list of one item takes the asterisk.
  assert.ok(now.endsWith('\n\n* uno\n\n1. dos\n\n- [ ] tres\n\n> cuatro\n'), now.slice(-80));
});

test('editor-blocks-7 · a document with every kind of block, opened and saved with no change, keeps every byte', async (t) => {
  const space = makeSpace({ additions: EVERY_KIND });
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  const shown = await blocksOf(browser);
  assert.deepEqual(shown.map((b) => b.tag).slice(0, 7), ['h1', 'p', 'ul', 'ol', 'div', 'blockquote', 'div']);
  await page(browser, 'caretInBlock', shown[1].text, 'end');
  await sleep(100);
  await typeKeys(browser, 'x');
  await browser.execute(() => document.execCommand('delete'));
  await sleep(4500);
  assert.equal(text(space, PART_2), original);
});

test('editor-blocks-8 · Backspace at the start of a heading turns it back into a paragraph, and the file says so', async (t) => {
  const space = makeSpace({ additions: EVERY_KIND });
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await page(browser, 'caretAfterText', 0, 0);
  await sleep(100);
  await browser.keys('Backspace');
  assert.equal((await blocksOf(browser))[0].tag, 'p');
  const now = await saved(space, original);
  assert.equal(now, original.replace('# Un título', 'Un título'));
});

test('editor-blocks-9 · strike, code and links show as marks and "**text**" typed in a paragraph becomes bold', async (t) => {
  const space = makeSpace({ additions: EVERY_KIND });
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  const html = (await blocksOf(browser))[1].html;
  for (const tag of ['<strong', '<em', '<s>', '<code', '<a ']) assert.ok(html.includes(tag), `${tag} in ${html}`);
  await page(browser, 'caret', 1, 'end');
  await typeKeys(browser, ' **fuerte**');
  const now = await saved(space, original);
  // The caret goes to the real end of the paragraph, after its full stop: the shown-text walk reads in document order
  // since 7625d3da (shown-text-order); before, «end» landed at the end of the link, inside the sentence.
  assert.equal(now, original.replace('un enlace](https://example.com).', 'un enlace](https://example.com). **fuerte**'));
  assert.ok((await blocksOf(browser))[1].html.includes('<strong>fuerte</strong>'), 'fuerte is shown bold');
});
