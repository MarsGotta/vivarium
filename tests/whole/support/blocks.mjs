// What the block handle's journeys share: the part with a few paragraphs, a scene break and a block the editor cannot
// model, how the blocks read, and the pointer and keys the author uses on them.
import { setTimeout as sleep } from 'node:timers/promises';
import { PART_2 } from './paths.mjs';
import { eventually } from './ui.mjs';
import { text } from './space.mjs';

export const BLOCKS_PART = [['space-additions/part-2-blocks.md', PART_2]];

/** The blocks of the editor, in order: what each shows and what kind of element it is. */
export const blocksOf = (browser) =>
  browser.execute(() => [...document.querySelector('.vv-prose').children].map((el) => ({
    tag: el.localName,
    text: el.textContent.trim().slice(0, 12),
    selected: el.classList.contains('vv-block-selected'),
    lifted: el.classList.contains('vv-block-lifted'),
  })));

/** The first words of each paragraph and fixed block, to compare orders. */
export const order = async (browser) => (await blocksOf(browser)).map((b) => b.text.split('.')[0]);

/** The pointer moves over a block, as the author's does, and the handle shows at its left. */
export async function hoverBlock(browser, index, dy = 8) {
  const box = await browser.execute((i) => {
    const r = document.querySelector('.vv-prose').children[i].getBoundingClientRect();
    return [r.left, r.top];
  }, index);
  await browser.action('pointer').move({ x: Math.round(box[0] + 60), y: Math.round(box[1] + dy) }).perform();
  await sleep(250);
  await browser.action('pointer').move({ x: Math.round(box[0] + 64), y: Math.round(box[1] + dy + 2) }).perform();
  await sleep(250);
}

/** What the handle looks like now: whether it shows, where, and for which mode. */
export const handleState = (browser) =>
  browser.execute(() => {
    const h = document.querySelector('.vv-handle');
    if (!h) return null;
    const r = h.getBoundingClientRect();
    const shown = !h.hidden && getComputedStyle(h).display !== 'none';
    return { shown, mode: h.dataset.mode, left: Math.round(r.left), top: Math.round(r.top), right: Math.round(r.right) };
  });

/** Drags the grip of the handle that shows to the height `y`, with the pointer events the window gets from a mouse. */
export async function dragGripTo(browser, y, { release = true } = {}) {
  await browser.execute((y, release) => {
    const grip = document.querySelector('.vv-handle-grip');
    const box = grip.getBoundingClientRect();
    const x = box.left + box.width / 2;
    const init = (cy) => ({ bubbles: true, composed: true, button: 0, pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 1, clientX: x, clientY: cy });
    grip.dispatchEvent(new PointerEvent('pointerdown', init(box.top + 10)));
    window.dispatchEvent(new PointerEvent('pointermove', init(box.top + 20)));
    window.dispatchEvent(new PointerEvent('pointermove', init(y)));
    if (release) window.dispatchEvent(new PointerEvent('pointerup', init(y)));
  }, y, release);
  await sleep(300);
}

/** The height of the upper edge of a block. */
export const topOf = (browser, index) => browser.execute((i) => document.querySelector('.vv-prose').children[i].getBoundingClientRect().top, index);
/** The height of the lower edge of a block. */
export const bottomOf = (browser, index) => browser.execute((i) => document.querySelector('.vv-prose').children[i].getBoundingClientRect().bottom, index);

/** Presses the keys of a chord on the editor, as a keyboard sends them. */
export const press = (browser, key, mods = []) =>
  browser.execute((key, mods) => {
    const target = document.querySelector('.vv-prose');
    target.focus();
    target.dispatchEvent(new KeyboardEvent('keydown', {
      key, bubbles: true, cancelable: true, metaKey: mods.includes('meta'), shiftKey: mods.includes('shift'),
    }));
  }, key, mods);

/** The part as saved, once what the author did has reached the file. */
export async function savedPart(space, before) {
  const now = await eventually(() => text(space, PART_2), (source) => source !== before, { timeout: 12_000, message: 'the part is saved' });
  await sleep(700);
  return text(space, PART_2) === now ? now : text(space, PART_2);
}
