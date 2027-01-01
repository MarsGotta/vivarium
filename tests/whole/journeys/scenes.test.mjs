// gdd:scenes-1, scenes-5 (@assumed, owner decision of 2026-12-12)
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { PART_2 } from '../support/paths.mjs';
import { openRoot } from '../support/roots.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const ONE = 'El muelle olía a sal y a gasóleo frío de la noche.';
const TWO = 'Cuando la campana dio las diez, Iris se volvió por fin.';

/** Part 2 with two marked scenes; the front matter is the fixture's. */
function twoScenes(space) {
  const file = path.join(space, PART_2);
  const original = readFileSync(file, 'utf8');
  const front = original.slice(0, original.indexOf('\n---', 4) + 5);
  const marked = `${front}\n<!-- scene: aaa111 -->\n\n${ONE}\n\n* * *\n<!-- scene: bbb222\nplace: El muelle\n-->\n\n${TWO}\n`;
  writeFileSync(file, marked);
  return { file, marked };
}

const dividers = (browser) => browser.execute(() => [...document.querySelectorAll('.vv-prose .vv-scene')].map((el) => ({
  scene: el.dataset.scene, tab: el.querySelector('.vv-scene-tab')?.textContent, rule: Boolean(el.querySelector('hr.vv-rule')),
})));

test('scenes-1 · the editor shows each scene break as a divider, hides the markers, and typing changes only the typed word', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const { file, marked } = twoScenes(space);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await eventually(() => dividers(browser), (found) => found.length === 2);
  const found = await dividers(browser);
  assert.deepEqual(found.map((d) => [d.tab, d.rule]), [['Escena 1', false], ['Escena 2', true]]);
  assert.equal(await browser.execute(() => document.querySelector('.vv-prose').textContent.includes('scene:')), false, 'no marker text is shown');
  await page(browser, 'caretInBlock', TWO, 'beforeLast');
  await sleep(100);
  await browser.keys(' despacio'.split(''));
  await eventually(() => readFileSync(file, 'utf8'), (now) => now !== marked, { timeout: 8000, message: 'the part is saved' });
  await sleep(500);
  assert.equal(readFileSync(file, 'utf8'), marked.replace(TWO, TWO.replace(/\.$/, ' despacio.')));
});

test('scenes-5 · joining a scene from its popover removes its break and marker and keeps the first marker', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const { file, marked } = twoScenes(space);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await eventually(() => dividers(browser), (found) => found.length === 2);
  await browser.execute(() => document.querySelector('.vv-scene-break .vv-scene-tab').click());
  await eventually(() => page(browser, 'find', 'Unir con la anterior', 'dialog'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Unir con la anterior', 'dialog');
  await eventually(() => readFileSync(file, 'utf8'), (now) => now !== marked, { timeout: 8000 });
  const after = readFileSync(file, 'utf8');
  assert.ok(after.includes('<!-- scene: aaa111 -->') && !after.includes('bbb222') && !after.includes('* * *'), after);
  assert.ok(after.includes(ONE) && after.includes(TWO));
});

test('scenes · a scene pressed in the lateral while a root\'s page stands over its part opens the part there', async (t) => {
  const space = makeSpace({ additions: [['roots', 'tidewater/roots']] });
  t.after(() => removeSpace(space));
  twoScenes(space);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await eventually(() => dividers(browser), (found) => found.length === 2);
  await browser.execute(() => document.querySelector('nav .vv-row-scenes[aria-label*="Parte (II)"]').click());
  await page(browser, 'click', 'Raíces', 'navigator');
  await openRoot(browser, 'Nora Vance');
  await page(browser, 'click', 'Ramas', 'navigator');
  await eventually(() => browser.execute(() => {
    const scene = [...document.querySelectorAll('nav .vv-scene-row')][1];
    scene?.click();
    return Boolean(scene);
  }), Boolean, { message: 'the row of the second scene' });
  await eventually(() => dividers(browser), (found) => found.length === 2, { message: 'the text of the part again' });
});
