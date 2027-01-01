// A text written where a view draws it, and a view in the narrowest window, for the design tests of the documents drawn as views.
import assert from 'node:assert/strict';
import { sizeViewport } from './design-page.mjs';
import { inView } from './document-views.mjs';
import { eventually } from './ui.mjs';

/** Where the first words of an element start and their type, and whether something of the page is wider than its room. */
export const standing = (browser, selector) => browser.execute((wanted) => {
  const from = document.querySelector(wanted);
  const words = document.createTreeWalker(from, NodeFilter.SHOW_TEXT, (node) => (node.data.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP));
  const range = document.createRange();
  range.selectNodeContents(words.nextNode());
  const { left, top } = range.getClientRects()[0];
  const { fontFamily, fontSize, lineHeight } = getComputedStyle(words.currentNode.parentElement);
  const pane = from.closest('main');
  return { left: Math.round(left), top: Math.round(top + pane.scrollTop), type: [fontFamily, fontSize, lineHeight].join(' '), wide: pane.scrollWidth > pane.clientWidth };
}, selector);

/** A press on the text that `selector` finds, open once it is written in. */
export async function openInPlace(browser, selector) {
  await browser.execute((wanted) => document.querySelector(wanted).click(), selector);
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: `${selector} open in place` });
}

export async function closeInPlace(browser) {
  await inView(browser, 'pressInPlace', 'Escape');
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0, { message: 'the text closed' });
}

/** The words of a view that run out of the box they are in, or out of the view: a card too narrow, a label cut short. */
const outOfRoom = (browser, view) => browser.execute((wanted) => {
  const root = document.querySelector(wanted);
  const texts = (from) => [...from.querySelectorAll('*')].filter((el) => !el.matches('.vv-in-place-pencil')).flatMap((el) => [
    ...[...el.childNodes].filter((node) => node.nodeType === Node.TEXT_NODE && node.data.trim()),
    ...(el.shadowRoot ? texts(el.shadowRoot) : []),
  ]);
  const boxOf = (node) => {
    let box = node.parentElement;
    while (box !== root && ['inline', 'contents'].includes(getComputedStyle(box).display)) box = box.parentElement ?? root;
    return box.getBoundingClientRect();
  };
  const range = document.createRange();
  const edge = root.getBoundingClientRect().right;
  return texts(root).filter((node) => {
    range.selectNodeContents(node);
    const { right, width } = range.getBoundingClientRect();
    const box = boxOf(node);
    return width > 1 && box.width > 1 && right > Math.min(box.right, edge) + 1;
  }).map((node) => node.data.trim());
}, view);

/** Every word of the view has its room in the narrowest window, at the usual size and at the largest. */
export async function fitsInTheNarrowest(browser, view) {
  await sizeViewport(browser, 960, 600);
  for (const size of ['1', '2']) {
    await browser.execute((scale) => document.documentElement.style.setProperty('--vv-text-scale', scale), size);
    assert.deepEqual(await outOfRoom(browser, view), [], `words of ${view} out of their room in the narrowest window, ${size} times their size`);
  }
}
