// The bar over a selection (owner decision, 24 December 2026): it stands over the whole window, always whole and on one line, also
// over the panel beside the text; it only moves aside at the edge of the window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { sizeViewport } from '../support/design-page.mjs';
import { languageApp, languageSpace, openPart } from '../support/language.mjs';
import { eventually, page } from '../support/ui.mjs';

const FIRST = 'Nora esperaba en el muelle mientras la marea subía despacio y las barcas golpeaban la madera con un ruido hueco y repetido.';
const MORE = Array.from({ length: 40 }, (_, at) => `Párrafo ${at + 1}. Iris cuenta las barcas del puerto una por una y no se equivoca, aunque la noche está cerrada y no hay farol.`);
const BODY = `${[FIRST, ...MORE].join('\n\n')}\n`;

const bar = (browser) => browser.execute(() => {
  const box = document.querySelector('vv-selection-bar .bar');
  if (!box?.checkVisibility()) return null;
  const edges = (node) => { const { top, right, bottom, left, height } = node.getBoundingClientRect(); return { top, right, bottom, left, height }; };
  const range = getSelection().getRangeAt(0).getBoundingClientRect();
  const actions = [...box.querySelectorAll('ki-button')];
  return {
    ...edges(box),
    labels: actions.map((action) => action.textContent.trim()),
    heights: [...new Set(actions.map((action) => Math.round(edges(action).height)))],
    // What a pointer finds at the bar's right end: the bar itself, and not the panel it stands over.
    onTop: box.contains(document.elementFromPoint(edges(actions.at(-1)).right - 6, edges(actions.at(-1)).top + 10)),
    words: { top: range.top, bottom: range.bottom, left: range.left },
    text: edges(document.querySelector('vv-editor-pane .pane')),
    window: { width: innerWidth, height: innerHeight },
  };
});
const seen = (browser, held, message) => eventually(() => bar(browser), (found) => found !== null && held(found), { interval: 60, message });

/** Selects the last words of the first line of the block that starts with `start`: the ones that touch the panel. */
const selectAtTheEdge = (browser, start) => browser.execute((start) => {
  const block = [...document.querySelectorAll('.tiptap > p')].find((item) => item.textContent.startsWith(start));
  const walker = document.createTreeWalker(block, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  const line = (node, at) => { range.setStart(node, at); range.setEnd(node, at + 1); return range.getBoundingClientRect().top; };
  let node = walker.nextNode();
  const first = line(node, 0);
  let last = null;
  for (; node; node = walker.nextNode()) for (let at = 0; at < node.length; at += 1) if (/\p{L}/u.test(node.data[at]) && Math.abs(line(node, at) - first) < 8) last = [node, at];
  document.querySelector('.tiptap').focus({ preventScroll: true });
  range.setStart(last[0], Math.max(0, last[1] - 4));
  range.setEnd(last[0], last[1] + 1);
  getSelection().removeAllRanges();
  getSelection().addRange(range);
  document.dispatchEvent(new Event('selectionchange'));
}, start);

async function start(t, width = 1040) {
  const { browser } = await languageApp(t, languageSpace(t, BODY));
  await openPart(browser, FIRST.slice(0, 8));
  await sizeViewport(browser, width, 800);
  if (!(await browser.execute(() => document.querySelector('vv-panel .panel')?.checkVisibility()))) await page(browser, 'click', 'Mostrar el panel (⌥⌘0)');
  return browser;
}

test('selection-bar-1 · beside the panel the bar is whole, on one line and over it, at the edge of the window at most', async (t) => {
  const browser = await start(t);
  await selectAtTheEdge(browser, 'Párrafo 2.');
  const shown = await seen(browser, (found) => found.right <= found.window.width - 7 && Math.abs(found.bottom - found.words.top) < 12, 'the bar over the words at the edge');
  assert.equal(shown.heights.length, 1, `every action on one line: ${shown.heights}`);
  assert.ok(shown.heights[0] <= 32, `and no label broken in two: ${shown.heights}`);
  assert.ok(shown.right > shown.text.right, `it goes over the panel: ${shown.right} past ${shown.text.right}`);
  assert.ok(shown.onTop, 'and stands in front of it');
  assert.ok(shown.left >= 8 && shown.right <= shown.window.width - 7, `inside the window: ${shown.left}–${shown.right} of ${shown.window.width}`);
});

test('selection-bar-2 · the bar goes with its words, waits while they are out of sight, and stands under them when there is no room above', async (t) => {
  const browser = await start(t, 1440);
  await selectAtTheEdge(browser, 'Párrafo 3.');
  const before = await seen(browser, (found) => Math.abs(found.bottom - found.words.top) < 12, 'the bar over its words');
  const scroll = (by) => browser.execute((by) => { document.querySelector('vv-editor-pane .pane').scrollTop += by; }, by);
  await scroll(60);
  // The bar follows its words after they move, on a busy Mac well after: what is waited for is where it has to end.
  const apart = before.top - before.words.top;
  const after = await seen(browser, (found) => found.top < before.top - 30 && Math.abs(found.top - found.words.top - apart) < 2, 'the bar with its words, at the same distance of them');
  await scroll(after.words.top - after.text.top - 4);
  await seen(browser, (found) => found.top > found.words.bottom && found.top - found.words.bottom < 16, 'the bar just under the words at the top of the text');
  await scroll(900);
  await eventually(() => bar(browser), (found) => found === null, { message: 'no bar while the words are out of sight' });
  await scroll(-900);
  await seen(browser, () => true, 'the bar back with its words');
});

test('selection-bar-3 · another place opened over the text takes the bar with it', async (t) => {
  const browser = await start(t, 1440);
  await selectAtTheEdge(browser, 'Párrafo 2.');
  await seen(browser, () => true, 'the bar');
  await page(browser, 'click', 'Métricas');
  await eventually(() => bar(browser), (found) => found === null, { message: 'no bar over the metrics' });
});
