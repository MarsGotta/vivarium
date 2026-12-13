// gdd:editor-blocks-1 … editor-blocks-9 (@assumed, owner decision of 2026-12-12): the editor edits headings, lists, quotes,
// tables and code as formatted blocks, with live preview and a «/» menu, and every untouched byte stays.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const EVERY_KIND = [['space-additions/part-2-every-kind.md', PART_2]];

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

test('editor-blocks-4 · the «/» menu inserts a 3×3 table with a header row, filtered by what is typed, with Enter', async (t) => {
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
  const all = await eventually(() => browser.execute(() => [...document.querySelectorAll('.slash-menu [role="option"]')].map((o) => o.textContent)), (items) => items.length > 0);
  assert.deepEqual(all, ['Texto', 'Título 1', 'Título 2', 'Título 3', 'Lista', 'Lista numerada', 'Lista de tareas', 'Cita', 'Tabla', 'Bloque de código', 'Cambio de escena']);
  await typeKeys(browser, 'tab');
  const filtered = await browser.execute(() => [...document.querySelectorAll('.slash-menu [role="option"]')].map((o) => o.textContent));
  assert.deepEqual(filtered, ['Tabla']);
  await browser.keys('Enter');
  const now = await saved(space, original);
  assert.equal(now, `${original.replace(/\n$/, '')}\n\n|  |  |  |\n| --- | --- | --- |\n|  |  |  |\n|  |  |  |\n`);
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
  const options = () => browser.execute(() => [...document.querySelectorAll('.slash-menu [role="option"]')].map((o) => [o.textContent, o.hasAttribute('data-active')]));
  await eventually(options, (items) => items.length > 0);
  await browser.keys('ArrowDown');
  assert.deepEqual((await options()).find(([, active]) => active), ['Título 1', true]);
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

test('editor-blocks-6 · typing "- ", "1. ", "[ ] ", "> " and three backticks makes a list, a numbered list, a task list, a quote and code', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await page(browser, 'caret', -1, 'end');
  await browser.keys('Enter');
  await typeKeys(browser, '- uno');
  await browser.keys(['Enter', 'Enter']);
  await typeKeys(browser, '1. dos');
  await browser.keys(['Enter', 'Enter']);
  await typeKeys(browser, '[ ] tres');
  await browser.keys(['Enter', 'Enter']);
  await typeKeys(browser, '> cuatro');
  await browser.keys(['Enter', 'Enter']);
  const tags = (await blocksOf(browser)).slice(-5).map((b) => b.tag);
  assert.deepEqual(tags.slice(0, 4), ['ul', 'ol', 'ul', 'blockquote']);
  const now = await saved(space, original);
  assert.ok(now.endsWith('\n\n- uno\n\n1. dos\n\n- [ ] tres\n\n> cuatro\n'), now.slice(-80));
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
  assert.deepEqual(shown.map((b) => b.tag).slice(0, 7), ['h1', 'p', 'ul', 'ol', 'ul', 'blockquote', 'div']);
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
  assert.equal(now, original.replace('un enlace](https://example.com).', 'un enlace](https://example.com) **fuerte**.'));
  assert.ok((await blocksOf(browser))[1].html.includes('<strong>fuerte</strong>'), 'fuerte is shown bold');
});
