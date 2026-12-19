// gdd:block-handles-design — The handle of a block, its «+», the drop line, the blocks selected whole, the handle's menu and the
// lock of a protected part match the design canvas: «Bloques.dc.html» and its Oscuro twin. Each piece is measured with the same
// page-side function in the app (through WebDriver) and on the drawing (rendered in WebKit), in light and dark.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { MORE_PART, dragGripTo, hoverBlock, openMenu, hoverChild, press, topOf } from '../support/blocks.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { PART_2 } from '../support/paths.mjs';
import { BLOCKS_PART } from '../support/blocks.mjs';
import { git, makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';
import { openPart } from '../support/appearance.mjs';
import { showText } from '../support/document-views.mjs';

/** The handle at rest, where it sits against the text and how its two buttons are set. */
function measureHandle(inApp) {
  const handle = document.querySelector('.vv-handle');
  const prose = document.querySelector('.vv-prose');
  const block = inApp ? prose.children[1] : handle.nextElementSibling;
  const hb = handle.getBoundingClientRect();
  const pb = prose.getBoundingClientRect();
  const bb = block.getBoundingClientRect();
  const line = parseFloat(getComputedStyle(block).lineHeight);
  const [add, grip] = handle.querySelectorAll('button');
  const css = (el) => {
    const c = getComputedStyle(el);
    return [c.width, c.height, c.borderRadius, c.color, c.backgroundColor, c.cursor];
  };
  const glyph = (button) => {
    const icon = button.querySelector('ki-icon');
    const r = icon.getBoundingClientRect();
    return [icon.getAttribute('name'), icon.getAttribute('size'), Math.round(r.width), Math.round(r.height)];
  };
  return {
    box: [hb.width, hb.height],
    gapToText: Math.round(pb.left - hb.right),
    centre: Math.round((hb.top + hb.bottom) / 2 - (bb.top + line / 2)) || 0,
    add: [...css(add), ...glyph(add)],
    grip: [...css(grip), ...glyph(grip)],
    labels: [add.getAttribute('aria-label'), grip.getAttribute('aria-label')],
  };
}

/**
 * The grip with the pointer on it. A window kept off screen has no pointer to hover with, so the app's own rule for the
 * hovered grip is applied to a grip made for the purpose, and what it computes is read.
 */
function measureHover(inApp) {
  let grip = document.querySelector('.vv-handle-grip[data-hover]');
  if (inApp) {
    const rule = [...document.styleSheets].flatMap((sheet) => [...sheet.cssRules]).find((r) => r.selectorText?.includes('.vv-handle button:hover'));
    const source = document.querySelector('.vv-handle-grip');
    grip = source.cloneNode(true);
    grip.style.cssText = rule.style.cssText;
    source.parentElement.append(grip);
  }
  const c = getComputedStyle(grip);
  const seen = [c.color, c.backgroundColor, c.borderRadius];
  if (inApp) grip.remove();
  return seen;
}

/** The line where a dragged block would land, and the block lifted from its place. */
function measureDrag(inApp) {
  const prose = document.querySelector('.vv-prose');
  const line = document.querySelector('.vv-block-drop');
  const lifted = document.querySelector('.vv-block-lifted');
  const c = getComputedStyle(line);
  const lb = line.getBoundingClientRect();
  const pb = prose.getBoundingClientRect();
  return {
    line: [c.height, c.backgroundColor, c.borderRadius, Math.round(lb.left - pb.left), Math.round(lb.width - pb.width)],
    lifted: [lifted.localName, getComputedStyle(lifted).opacity],
    inApp,
  };
}

/** The blocks selected whole: their outline, fill and how many. */
function measureSelected() {
  const all = [...document.querySelectorAll('.vv-block-selected')];
  const c = getComputedStyle(all[0]);
  return { count: all.length, outline: [c.outlineWidth, c.outlineStyle, c.outlineColor, c.outlineOffset], fill: c.backgroundColor, radius: c.borderRadius };
}

/** The handle's menu: its entries, their shortcuts and icons, its group, and where its surface stands against the grip. */
function measureMenu() {
  const menu = document.querySelector('.vv-blocks-host ki-menu, ki-menu[open]');
  const grip = document.querySelector('.vv-handle-grip[aria-haspopup="menu"], .vv-handle-grip');
  const popup = menu.shadowRoot?.querySelector('[part="popup"]');
  const pb = popup?.getBoundingClientRect();
  const gb = grip.getBoundingClientRect();
  return {
    label: menu.getAttribute('label'),
    placement: menu.getAttribute('placement'),
    items: [...menu.querySelectorAll('ki-menu-item')].map((item) => [item.textContent.trim(), item.getAttribute('shortcut'), item.getAttribute('tone'), item.querySelector('ki-icon')?.getAttribute('name'), item.hasAttribute('disabled')]),
    group: [...menu.querySelectorAll('ki-menu-group')].map((group) => group.getAttribute('label')),
    surface: pb ? [Math.round(pb.left - gb.left), Math.round(pb.width)] : null,
  };
}

/** The handle of an item of a list, and the one of a read-only block the menu acts on: where each sits against the text and its block. */
function measureItem(inApp) {
  const prose = document.querySelector(inApp ? '.vv-prose' : '.bk-items').closest('.vv-prose');
  const handle = inApp ? document.querySelector('.vv-handle') : document.querySelector('.bk-items').parentElement.querySelector('.vv-handle');
  const item = inApp ? prose.children[2].querySelectorAll(':scope > li')[1] : document.querySelector('.bk-items').querySelectorAll('li')[1];
  const hb = handle.getBoundingClientRect();
  const pb = prose.getBoundingClientRect();
  const ib = item.getBoundingClientRect();
  const line = parseFloat(getComputedStyle(item).lineHeight);
  return {
    box: [hb.width, hb.height],
    gapToText: Math.round(pb.left - hb.right),
    centre: Math.round((hb.top + hb.bottom) / 2 - (ib.top + line / 2)) || 0,
    buttons: [...handle.querySelectorAll('button')].map((b) => b.getAttribute('aria-label')),
  };
}

/** The lock a protected part shows where the handle would be. */
function measureLock() {
  const lock = document.querySelector('.vv-handle-lock');
  const c = getComputedStyle(lock);
  const r = lock.getBoundingClientRect();
  const icon = lock.querySelector('ki-icon');
  return { box: [r.width, r.height], color: c.color, title: lock.title, icon: [icon.getAttribute('name'), icon.getAttribute('size')], noButtons: [...lock.parentElement.querySelectorAll('button')].every((b) => getComputedStyle(b).display === 'none') };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`block-handles-design · the handle, the drop line, the selected blocks, the menu and the lock match the board in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawing = (await renderer.render(`${prefix}Bloques`)).page;
    const space = makeSpace();
    t.after(() => removeSpace(space));
    const tone = 'tidewater/tone.md';
    writeFileSync(path.join(space, tone), '---\ntype: Tone\n---\n\nFrases cortas.\n\nNada de adverbios.\n\nLa voz es de Nora.\n\nSin rodeos al final.\n');
    git(space, 'add', '-A');
    git(space, 'commit', '-qm', 'Tono');
    const app = await launchApp(space, { appearance });
    t.after(() => app.close());
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await sleep(400);
    await page(browser, 'click', 'Tono', 'navigator');
    // P19: the Tono opens in its Vista; this check works in its text, which «Texto» shows.
    await showText(browser);
    await eventually(() => browser.execute(() => document.querySelectorAll('.vv-prose > *').length), (count) => count === 4, { message: 'the Tono is open' });
    await hoverBlock(browser, 1);
    assert.deepEqual(await browser.execute(measureHandle, true), await drawing.evaluate(measureHandle, false));
    assert.deepEqual(await browser.execute(measureHover, true), await drawing.evaluate(measureHover, false));
    await dragGripTo(browser, (await topOf(browser, 3)) + 2, { release: false });
    const dragged = await browser.execute(measureDrag, true);
    const drawn = await drawing.evaluate(measureDrag, false);
    assert.deepEqual({ ...dragged, inApp: undefined }, { ...drawn, inApp: undefined });
    await browser.execute(() => window.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1 })));
    await sleep(300);
    // The block dropped is held selected; Esc lets go of it and Esc again selects the block the caret is in.
    await press(browser, 'Escape');
    await press(browser, 'Escape');
    await press(browser, 'ArrowDown', ['shift']);
    assert.deepEqual(await browser.execute(measureSelected), await drawing.evaluate(measureSelected));
    await press(browser, 'Escape');
    await hoverBlock(browser, 1);
    await openMenu(browser);
    const menu = await browser.execute(measureMenu);
    const board = await drawing.evaluate(measureMenu);
    assert.deepEqual({ ...menu, surface: undefined }, { ...board, surface: undefined });
    assert.deepEqual(menu.surface, board.surface, 'the surface opens under the grip, as drawn');
  });

  test(`block-handles-design · the lock of a protected part matches the board in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawing = (await renderer.render(`${prefix}Bloques`)).page;
    const space = makeSpace({ additions: BLOCKS_PART });
    writeFileSync(path.join(space, PART_2), text(space, PART_2).replace('status: draft', 'status: approved'));
    git(space, 'commit', '-qam', 'Approved');
    t.after(() => removeSpace(space));
    const app = await launchApp(space, { appearance });
    t.after(() => app.close());
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openPart(browser);
    await eventually(() => browser.execute(() => document.querySelectorAll('.vv-prose > *').length), (count) => count > 3, { message: 'the part is open' });
    await hoverBlock(browser, 2);
    assert.deepEqual(await browser.execute(measureLock), await drawing.evaluate(measureLock));
  });
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`block-handles-design · the handle of a list item matches the board in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawing = (await renderer.render(`${prefix}Bloques`)).page;
    const space = makeSpace({ additions: MORE_PART });
    t.after(() => removeSpace(space));
    const app = await launchApp(space, { appearance });
    t.after(() => app.close());
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openPart(browser);
    await eventually(() => browser.execute(() => document.querySelectorAll('.vv-prose > *').length), (count) => count > 5, { message: 'the part is open' });
    await hoverChild(browser, 2, 1);
    assert.deepEqual(await browser.execute(measureItem, true), await drawing.evaluate(measureItem, false));
  });
}
