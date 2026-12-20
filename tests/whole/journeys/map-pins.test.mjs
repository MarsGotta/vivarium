// gdd:maps-11
// Round 11: a node the author moves on the map stays where she put it, kept under `.vivarium/` by root, and «Reordenar» clears it.
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { sizeViewport } from '../support/design-page.mjs';
import { inMaps, nodes, openMap } from '../support/maps.mjs';
import { eventually, page } from '../support/ui.mjs';

const PINS = 'tidewater/.vivarium/map-pins.json';
const NORA = 'tidewater/roots/characters/nora.md';

/** Where a node is drawn, in the graph's own pixels. */
const where = (browser, name) =>
  browser.execute((name) => {
    const holder = [...document.querySelectorAll('vv-map .vv-node')].find((node) => node.querySelector('button')?.textContent.trim() === name);
    return holder ? { x: parseFloat(holder.style.left), y: parseFloat(holder.style.top) } : null;
  }, name);

/** A press with Option held on a node, a move and the release: the way the author puts a node down somewhere else. */
const optionDrag = (browser, name, dx, dy) =>
  browser.execute((name, dx, dy) => {
    const button = [...document.querySelectorAll('vv-map .vv-node button')].find((node) => node.textContent.trim() === name);
    const box = button.getBoundingClientRect();
    const init = (x, y) => ({ bubbles: true, cancelable: true, pointerId: 9, isPrimary: true, button: 0, buttons: 1, pointerType: 'mouse', altKey: true, clientX: x, clientY: y });
    const [x, y] = [box.left + box.width / 2, box.top + box.height / 2];
    button.dispatchEvent(new PointerEvent('pointerdown', init(x, y)));
    document.dispatchEvent(new PointerEvent('pointermove', init(x + dx, y + dy)));
    document.dispatchEvent(new PointerEvent('pointerup', init(x + dx, y + dy)));
  }, name, dx, dy);

const mode = (browser, name) => page(browser, 'click', name, 'editor');
const reorder = (browser) => browser.execute(() => document.querySelector('vv-map-controls .reorder')?.textContent.trim() ?? null);

test('maps-11 · a node moved with Option stays where it was put, and «Reordenar» puts every node back where the links place it', () =>
  inMaps(async (browser, space) => {
    await sizeViewport(browser, 1440, 900);
    await openMap(browser);
    const before = await where(browser, 'Theo');
    const other = await where(browser, 'Iris');
    assert.ok(before && other);
    assert.equal(await reorder(browser), null, '«Reordenar» waits until a node is put in place');
    const nora = readFileSync(path.join(space, NORA));
    await optionDrag(browser, 'Theo', 60, 40);
    const moved = await eventually(() => where(browser, 'Theo'), (now) => now && (now.x !== before.x || now.y !== before.y), { message: 'Theo drawn somewhere else' });
    assert.deepEqual(await where(browser, 'Iris'), other, 'the other nodes stay where the links put them');
    assert.equal(await eventually(() => reorder(browser), Boolean, { message: 'the «Reordenar» button' }), 'Reordenar');
    const kept = await eventually(() => (existsSync(path.join(space, PINS)) ? JSON.parse(readFileSync(path.join(space, PINS), 'utf8')) : null), Boolean, { message: 'the file of her choice' });
    assert.deepEqual(Object.keys(kept.pins), ['roots/characters/theo.md']);
    assert.deepEqual(kept.pins['roots/characters/theo.md'], moved);
    assert.deepEqual(readFileSync(path.join(space, NORA)), nora, 'no root file is touched');
    // Looking around one root and coming back leaves the node where she put it.
    await mode(browser, 'Alrededor de');
    await mode(browser, 'Todo');
    assert.deepEqual(await eventually(() => where(browser, 'Theo'), Boolean, { message: 'Theo back' }), moved);
    // A plain drag is still a line, not a move: the file holds one point only.
    await browser.execute(() => document.querySelector('vv-map-controls .reorder').click());
    assert.deepEqual(await eventually(() => where(browser, 'Theo'), (now) => now && now.x === before.x && now.y === before.y, { message: 'Theo where the links put him' }), before);
    assert.equal(await reorder(browser), null);
    const cleared = await eventually(() => JSON.parse(readFileSync(path.join(space, PINS), 'utf8')), (file) => Object.keys(file.pins).length === 0, { message: 'the file with no point' });
    assert.deepEqual(cleared.pins, {});
    assert.ok((await nodes(browser)).includes('Theo'));
  }));
