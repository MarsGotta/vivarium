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
      key, bubbles: true, cancelable: true, metaKey: mods.includes('meta'), shiftKey: mods.includes('shift'), altKey: mods.includes('alt'),
    }));
  }, key, mods);

/** The part as saved, once what the author did has reached the file. */
export async function savedPart(space, before) {
  const now = await eventually(() => text(space, PART_2), (source) => source !== before, { timeout: 12_000, message: 'the part is saved' });
  await sleep(700);
  return text(space, PART_2) === now ? now : text(space, PART_2);
}

export const MORE_PART = [['space-additions/part-2-handles-more.md', PART_2]];

/** Presses the grip of the handle that shows as a mouse does: pointerdown, pointerup and then the click that follows them. */
export async function openMenu(browser) {
  await browser.execute(() => {
    const grip = document.querySelector('.vv-handle-grip');
    const r = grip.getBoundingClientRect();
    const at = { bubbles: true, composed: true, cancelable: true, button: 0, pointerId: 1, pointerType: 'mouse', clientX: r.left + 5, clientY: r.top + 5 };
    grip.dispatchEvent(new PointerEvent('pointerdown', at));
    grip.dispatchEvent(new PointerEvent('pointerup', at));
    grip.dispatchEvent(new MouseEvent('click', { ...at, detail: 1 }));
  });
  await sleep(500);
}

/** Opens the menu of the grip that shows with the keyboard: the grip has the focus and Enter is pressed. */
export async function openMenuByKey(browser) {
  await browser.execute(() => document.querySelector('.vv-handle-grip').focus());
  await browser.keys(['Enter']);
  await sleep(500);
}

/** Whether the handle's menu is open. */
export const menuOpen = (browser) => browser.execute(() => document.querySelector('.vv-blocks-host ki-menu').open === true);

/** The entries of the open menu, with «(off)» after those that cannot be chosen. */
export const menuLabels = (browser) =>
  browser.execute(() => [...document.querySelectorAll('.vv-blocks-host ki-menu-item')].map((i) => i.textContent.trim() + (i.disabled ? ' (off)' : '')));

/** The entries of the menu since 24 December (InsertarEstados «El asa de un bloque»), for several blocks or an item of a list. */
export const ACTIONS = ['Duplicar', 'Subir', 'Bajar', 'Eliminar'];

/** Chooses an entry of the open menu. */
export async function chooseEntry(browser, label) {
  await browser.execute((label) => {
    const item = [...document.querySelectorAll('.vv-blocks-host ki-menu-item')].find((i) => i.textContent.trim() === label);
    item.shadowRoot.querySelector('[part="item"]').click();
  }, label);
  await sleep(500);
}

/** Hovers the item or row `child` of block `index`, so the handle is for it. */
export async function hoverChild(browser, index, child) {
  const box = await browser.execute((i, c) => {
    const block = document.querySelector('.vv-prose').children[i];
    const r = [...(block.querySelector('table') ? block.querySelectorAll('tr') : block.querySelectorAll(':scope > li'))][c].getBoundingClientRect();
    return [r.left, r.top];
  }, index, child);
  await browser.action('pointer').move({ x: Math.round(box[0] + 60), y: Math.round(box[1] + 6) }).perform();
  await sleep(250);
  await browser.action('pointer').move({ x: Math.round(box[0] + 64), y: Math.round(box[1] + 8) }).perform();
  await sleep(250);
}

/** The text of each item or row of block `index`. */
export const childrenOf = (browser, index) =>
  browser.execute((i) => { const block = document.querySelector('.vv-prose').children[i]; return [...(block.querySelector('table') ? block.querySelectorAll('tr') : block.querySelectorAll(':scope > li'))].map((e) => e.textContent.trim().replace(/\s+/g, ' ')); }, index);

/** Presses in the margin left of block `from`, drags to the height of block `to` and lets go: the blocks in between are selected. */
export async function marginSelect(browser, from, to) {
  await browser.execute((from, to) => {
    const blocks = [...document.querySelector('.vv-prose').children];
    const text = document.querySelector('.vv-prose').getBoundingClientRect();
    const a = blocks[from].getBoundingClientRect();
    const b = blocks[to].getBoundingClientRect();
    const x = text.left - 40;
    const down = document.elementFromPoint(x, a.top + 8) ?? document.body;
    const init = (y) => ({ bubbles: true, composed: true, button: 0, pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 1, clientX: x, clientY: y });
    down.dispatchEvent(new PointerEvent('pointerdown', init(a.top + 8)));
    window.dispatchEvent(new PointerEvent('pointermove', init((a.top + b.top) / 2)));
    window.dispatchEvent(new PointerEvent('pointermove', init(b.top + 8)));
    window.dispatchEvent(new PointerEvent('pointerup', init(b.top + 8)));
  }, from, to);
  await sleep(400);
}
