// app-zoom (the author's decision of 29 December 2026): the one size of Ajustes › Apariencia moves the whole app, with the web
// view's own page zoom, and the text of the work ends at exactly her size.
//
// How it is known to be on screen: a window keeps its points whatever the zoom, so its web view is that many CSS pixels divided
// by the zoom, and each CSS pixel is drawn `zoom` points wide. What a thing measures on screen is its box times that zoom, read
// from the web view's own pixel ratio less the screen's.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart, openSettings, SETTINGS_FILE } from '../support/appearance.mjs';
import { dragGripTo, hoverBlock, order, topOf } from '../support/blocks.mjs';
import { openMap } from '../support/maps.mjs';
import { ROOTS } from '../support/roots.mjs';
import { savedSettings, zoomTo } from '../support/settings.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openWork, waitForLibrary } from '../support/ui.mjs';

/** A space whose author already chose `size` points for her text. */
function spaceAt(size, additions = []) {
  const space = makeSpace({ additions });
  mkdirSync(path.join(space, '.vivarium'), { recursive: true });
  writeFileSync(path.join(space, SETTINGS_FILE), JSON.stringify({ text: { font: 'literata', width: 'medium', size } }));
  return space;
}

const near = (actual, expected, message, slack = 0.6) => assert.ok(Math.abs(actual - expected) <= slack, `${message}: ${actual} against ${expected}`);

/** The zoom of the window the session is in. */
const zoomOfWindow = (browser, label = 'main') => browser.execute(async (label) => {
  const scale = await window.__TAURI_INTERNALS__.invoke('plugin:window|scale_factor', { label });
  return Math.round((devicePixelRatio / scale) * 1000) / 1000;
}, label);

const zoomed = (browser, label, expected) => eventually(() => zoomOfWindow(browser, label), (now) => Math.abs(now - expected) < 0.002,
  { message: `the ${label} window at ${expected}` });

async function choose(browser, percent, size) {
  await browser.switchToWindow('settings');
  await zoomTo(browser, percent);
  return size;
}

/** The three buttons are the system's: they keep their size and their place across, and stand on the line of the bar, which grows. */
async function buttons(browser, zoom) {
  await eventually(() => browser.execute(async () => (await window.__TAURI_INTERNALS__.invoke('debug_window_controls')).main.buttons.map((one) => [one.centre_x, one.centre_y])),
    (centres) => centres.every(([x, y], at) => Math.abs(x - (24 + 20 * at)) < 0.6 && Math.abs(y - 26 * zoom) < 0.6), { message: `the buttons at ${zoom}` });
  const room = await browser.execute(() => document.querySelector('.vv-controls-slot').getBoundingClientRect().right);
  near(room * zoom, 70, 'the room of the buttons ends where they do', 1);
}

/** What a selector measures on screen, in points. */
async function onScreen(browser, selector) {
  const zoom = await zoomOfWindow(browser);
  const box = await eventually(() => browser.execute((at) => {
    const found = document.querySelector(at);
    const rect = found?.getBoundingClientRect();
    return rect?.width ? { left: rect.left, top: rect.top, width: rect.width, height: rect.height, font: parseFloat(getComputedStyle(found).fontSize) } : null;
  }, selector), Boolean, { message: `${selector} on screen` });
  return Object.fromEntries(Object.entries(box).map(([name, value]) => [name, value * zoom]));
}

const PART_TEXT = 'vv-editor-pane .ProseMirror > p';

async function lateralMenu(browser) {
  await browser.execute(() => {
    const row = [...document.querySelectorAll('vv-navigator .vv-row')].find((one) => one.textContent.includes('Parte (II)'));
    const box = row.getBoundingClientRect();
    row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: box.left + 20, clientY: box.top + 4 }));
  });
  return onScreen(browser, '.branch-menu');
}

async function dialog(browser) {
  await browser.execute(() => document.querySelector('.branch-menu [data-menu="delete"]').click());
  const box = await onScreen(browser, 'dialog[data-branch-dialog]');
  await browser.execute(() => document.querySelector('dialog[data-branch-dialog] ki-button[variant="quaternary"]').click());
  await eventually(() => browser.execute(() => !document.querySelector('dialog[data-branch-dialog]')), Boolean, { message: 'the dialog closed' });
  return box;
}

/** The sizes of one thing of each kind, as they are on screen. */
async function sizes(browser) {
  const found = {
    bar: (await onScreen(browser, 'vv-title-bar header')).height,
    row: (await onScreen(browser, 'vv-navigator .vv-row')).height,
    status: (await onScreen(browser, 'vv-status-bar footer')).font,
    text: (await onScreen(browser, PART_TEXT)).font,
  };
  const menu = await lateralMenu(browser);
  Object.assign(found, { menuWidth: menu.width, menuHeight: menu.height });
  const asked = await dialog(browser);
  Object.assign(found, { dialogWidth: asked.width, dialogHeight: asked.height });
  return found;
}

test('app-zoom · at 150 % everything measures one and a half times, Settings too, and at 100 % what it did', async () => {
  const space = makeSpace();
  let app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openSettings(browser);
    await browser.switchToWindow('main');
    await openPart(browser);
    assert.equal(await zoomOfWindow(browser), 1);
    const drawn = await sizes(browser);
    await buttons(browser, 1);
    await choose(browser, 150);
    await eventually(() => savedSettings(space).text?.size, (size) => size === 27, { message: '150 % kept' });
    await zoomed(browser, 'settings', 1.5);
    await browser.switchToWindow('main');
    await zoomed(browser, 'main', 1.5);
    const points = await browser.getWindowSize();
    near(await browser.execute(() => innerWidth) * 1.5, points.width, 'the web view fills the window', 2);
    await buttons(browser, 1.5);
    const large = await sizes(browser);
    for (const [name, was] of Object.entries(drawn)) near(large[name], was * 1.5, `${name} at 150 %`, 1.6);
    await choose(browser, 130);
    await zoomed(browser, 'settings', 23 / 18);
    await browser.switchToWindow('main');
    await zoomed(browser, 'main', 23 / 18);
    const sideways = await browser.execute(() => {
      scrollTo(10, 0);
      return scrollX;
    });
    assert.equal(sideways, 0, 'nothing to reach sideways at a zoom that is no round number');
    await choose(browser, 80);
    await zoomed(browser, 'settings', 1);
    await browser.switchToWindow('main');
    await eventually(async () => (await onScreen(browser, PART_TEXT)).font, (font) => Math.abs(font - 14) < 0.05, { message: 'the text at 80 %' });
    assert.equal(await zoomOfWindow(browser), 1, 'the window never goes under 1');
    await choose(browser, 100);
    await browser.switchToWindow('main');
    await eventually(async () => (await onScreen(browser, PART_TEXT)).font, (font) => Math.abs(font - 18) < 0.05, { message: 'the text back' });
    const back = await sizes(browser);
    for (const [name, was] of Object.entries(drawn)) near(back[name], was, `${name} back at 100 %`);
    await choose(browser, 150);
    await zoomed(browser, 'settings', 1.5);
  } finally {
    await app.close();
  }
  app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    assert.equal(await zoomOfWindow(browser), 1.5, 'hers from the first screen');
    await openPart(browser);
    near((await onScreen(browser, PART_TEXT)).font, 27, 'the text opened again', 0.05);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('app-zoom · the window zooms as far as it has room for, and no frame draws the text at her size twice over', async () => {
  const space = spaceAt(36);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openPart(browser);
    await zoomed(browser, 'main', 1.5);
    near((await onScreen(browser, PART_TEXT)).font, 36, '200 % with room for 150 %', 0.05);
    const scale = await browser.execute(() => window.__TAURI_INTERNALS__.invoke('plugin:window|scale_factor', { label: 'main' }));
    await browser.execute((scale, at) => {
      window.seenText = [];
      const look = () => window.seenText.push(Math.round(parseFloat(getComputedStyle(document.querySelector(at)).fontSize) * devicePixelRatio / scale * 100) / 100);
      addEventListener('resize', look);
      const loop = () => { look(); window.sampling = requestAnimationFrame(loop); };
      loop();
    }, scale, PART_TEXT);
    for (const [width, height, zoom] of [[1200, 900, 1.25], [960, 600, 1], [1000, 900, 1.04], [1440, 900, 1.5]]) {
      await browser.setWindowSize(width, height);
      await zoomed(browser, 'main', zoom);
      await sleep(400);
    }
    const seen = await browser.execute(() => {
      cancelAnimationFrame(window.sampling);
      return window.seenText;
    });
    assert.ok(seen.length > 20, `frames sampled: ${seen.length}`);
    assert.deepEqual([...new Set(seen)], [36], 'the text on screen in every frame');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('app-zoom · Settings keeps its zoom while the pointer holds the slider, and the main window follows', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openSettings(browser);
    await browser.execute(() => document.querySelector('vv-appearance-settings ki-slider').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, pointerId: 3 })));
    await sleep(200);
    await zoomTo(browser, 150);
    await browser.switchToWindow('main');
    await zoomed(browser, 'main', 1.5);
    await browser.switchToWindow('settings');
    assert.equal(await zoomOfWindow(browser, 'settings'), 1, 'still, under the hand');
    await browser.execute(() => window.dispatchEvent(new PointerEvent('pointerup', { pointerId: 3 })));
    await zoomed(browser, 'settings', 1.5);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

/** Where the menu «⋯» of the bar opens from its button, in CSS pixels. */
async function barMenu(browser) {
  await browser.execute(() => document.querySelector('#place-more').click());
  const [button, menu] = await eventually(() => browser.execute(() => ['#place-more', 'ki-menu[anchor="place-more"]'].map((at) => {
    const host = document.querySelector(at);
    const shown = host.tagName === 'KI-MENU' ? host.shadowRoot.querySelector('[role="menu"], [part~="menu"], [part~="surface"]') : host;
    const box = shown.getBoundingClientRect();
    return { right: box.right, top: box.top, bottom: box.bottom, width: box.width };
  })), ([, box]) => box.width > 0, { message: 'the menu of the bar' });
  await browser.keys('Escape');
  return { right: menu.right - button.right, under: menu.top - button.bottom };
}

/** Runs `read` on the map of another launch at 100 %. */
async function atHundred(read) {
  const space = spaceAt(18, [['roots', ROOTS]]);
  const app = await launchApp(space);
  try {
    await openWork(app.browser);
    await openMap(app.browser);
    return await read(app.browser);
  } finally {
    await app.close();
    removeSpace(space);
  }
}

test('app-zoom · at 150 % a menu opens beside its button, a block lands where it is dropped and a node of the Map answers under the pointer', async () => {
  const space = spaceAt(27, [['roots', ROOTS]]);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openPart(browser);
    await zoomed(browser, 'main', 1.5);
    const before = await eventually(() => order(browser), (blocks) => blocks.length >= 3, { message: 'the blocks of the part' });
    await hoverBlock(browser, 2);
    await dragGripTo(browser, (await topOf(browser, 0)) + 2);
    assert.deepEqual((await order(browser)).slice(0, 3), [before[2], before[0], before[1]], 'the block lands where it was dropped');
    await openMap(browser);
    const large = await barMenu(browser);
    const usual = await atHundred(barMenu);
    near(large.right, usual.right, 'the menu ends as far from its button as at 100 %', 1);
    near(large.under, usual.under, 'and hangs as far under it', 1);
    const moved = await browser.execute(async () => {
      const node = () => [...document.querySelectorAll('vv-map .vv-node button')].find((one) => one.textContent.trim() === 'Nora Vance');
      const centre = () => {
        const box = node().getBoundingClientRect();
        return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
      };
      const from = centre();
      const under = document.elementFromPoint(from.x, from.y)?.closest('button') === node();
      const to = { x: from.x + 60, y: from.y + 40 };
      const event = (type, at) => new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 7, isPrimary: true, button: 0, buttons: 1, altKey: true, clientX: at.x, clientY: at.y });
      node().dispatchEvent(event('pointerdown', from));
      document.querySelector('vv-map svg').dispatchEvent(event('pointermove', to));
      document.querySelector('vv-map svg').dispatchEvent(event('pointerup', to));
      await new Promise((resolve) => setTimeout(resolve, 600));
      return { under, to, at: centre() };
    });
    assert.ok(moved.under, 'the node is what is under the pointer at its own place');
    near(moved.at.x, moved.to.x, 'the node follows the pointer across', 2);
    near(moved.at.y, moved.to.y, 'and down', 2);
  } finally {
    await app.close();
    removeSpace(space);
  }
});
