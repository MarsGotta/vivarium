// gdd:scene-undo-1 (@assumed, owner decision of 2026-12-12): «Cambio de escena» starts a scene however long the menu was open.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { DRAFT, withDrafts } from '../support/ai-drafts.mjs';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { chosen, typeKeys } from '../support/insert.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const breaks = (space) => (text(space, PART_2).match(/^\* \* \*$/gm) ?? []).length;

async function start(t) {
  const space = makeSpace({});
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await openPart(app.browser);
  return { space, browser: app.browser };
}

/** Opens the menu in a new line under the first paragraph, narrows it, and waits `pause` before choosing with the keys. */
async function choose(browser, words, pause, from = 'first') {
  if (from === 'first') await page(browser, 'caret', 0, 'end');
  await browser.keys('Enter');
  await typeKeys(browser, words);
  await eventually(() => chosen(browser), (name) => name === 'Cambio de escena', { message: 'the keys on «Cambio de escena»' });
  await sleep(pause);
  await browser.keys('Enter');
}

function onlyTheBreak(space) {
  const now = text(space, PART_2);
  assert.ok(!now.includes('/cam') && breaks(space) === 1, now);
}

for (const [name, pause] of [['at once', 0], ['once the line has been saved', 4000]]) {
  test(`scene-from-menu-1 · «Cambio de escena» chosen ${name} writes the break and leaves nothing of what was typed`, async (t) => {
    const { space, browser } = await start(t);
    await choose(browser, '/cam', pause);
    await eventually(() => breaks(space), (count) => count === 1, { timeout: 12_000, message: 'a break in the file' });
    await sleep(2500);
    onlyTheBreak(space);
  });
}

test('scene-from-menu-2 · it follows a paragraph written a moment before, and more than one empty line', async (t) => {
  const { space, browser } = await start(t);
  await page(browser, 'caret', 0, 'end');
  await browser.keys('Enter');
  await typeKeys(browser, 'Nadie más vino.');
  await browser.keys('Enter');
  await browser.keys('Enter');
  await choose(browser, '/cam', 0, 'here');
  const now = await eventually(() => text(space, PART_2), (source) => /^\* \* \*$/m.test(source), { timeout: 12_000, message: 'a break in the file' });
  assert.match(now, /Nadie más vino\.\n\n\* \* \*\n<!-- scene: /);
  onlyTheBreak(space);
});

for (const [name, pause] of [['at once', 0], ['once the line has been saved', 4000]]) {
  test(`scene-from-menu-3 · «Pedir un borrador aquí» chosen ${name} from an empty line writes the draft after the paragraph above`, () =>
    withDrafts(async (browser, space) => {
      const [first] = await page(browser, 'editor').then((shown) => shown.text.split('\n').filter(Boolean));
      await page(browser, 'caret', 0, 'end');
      await browser.keys('Enter');
      await typeKeys(browser, '/borr');
      await eventually(() => chosen(browser), (label) => label === 'Pedir un borrador aquí', { message: 'the keys on the draft' });
      await sleep(pause);
      await browser.keys('Enter');
      await eventually(() => page(browser, 'find', 'Pedir borrador', 'dialog'), (hits) => hits.length > 0, { message: 'the request' });
      await page(browser, 'click', 'Pedir borrador', 'dialog');
      await waitForText(browser, DRAFT, 'editor');
      const order = await browser.execute((above, draft) => {
        const shown = document.querySelector('.prose-host > .ProseMirror').textContent;
        return shown.indexOf(draft) - shown.indexOf(above);
      }, first, DRAFT);
      assert.ok(order > 0, 'the draft stands after the paragraph above');
      await sleep(2500);
      assert.ok(!text(space, PART_2).includes('/borr'));
    }));
}

test('scene-from-menu-4 · a draft asked for in the empty scene the author has just started goes in that scene', () =>
  withDrafts(async (browser, space) => {
    await page(browser, 'caret', -1, 'end');
    await browser.keys('Enter');
    await typeKeys(browser, '/cam');
    await eventually(() => chosen(browser), (label) => label === 'Cambio de escena', { message: 'the keys on the break' });
    await browser.keys('Enter');
    await eventually(() => breaks(space), (count) => count === 1, { timeout: 12_000, message: 'a break in the file' });
    await sleep(500);
    await typeKeys(browser, '/borr');
    await eventually(() => chosen(browser), (label) => label === 'Pedir un borrador aquí', { message: 'the keys on the draft' });
    await browser.keys('Enter');
    await eventually(() => page(browser, 'find', 'Pedir borrador', 'dialog'), (hits) => hits.length > 0, { message: 'the request' });
    await page(browser, 'click', 'Pedir borrador', 'dialog');
    await waitForText(browser, DRAFT, 'editor');
    await page(browser, 'click', 'Aceptar', 'editor');
    await eventually(() => text(space, PART_2), (source) => /\* \* \*\n<!-- scene: \w+ -->\n\nIris dejó el farol\./.test(source), { timeout: 12_000, message: 'the draft in the new scene' });
  }));

test('scene-from-menu-5 · the caret waits in an empty line under the break: what is typed next is the new scene', async (t) => {
  const { space, browser } = await start(t);
  await choose(browser, '/cam', 0);
  await eventually(() => breaks(space), (count) => count === 1, { timeout: 12_000, message: 'a break in the file' });
  await sleep(500);
  await typeKeys(browser, 'Amanece en el muelle.');
  await eventually(() => text(space, PART_2), (source) => /\* \* \*\n<!-- scene: \w+ -->\n\nAmanece en el muelle\.\n\n/.test(source), { timeout: 12_000, message: 'the words in the new scene' });
  onlyTheBreak(space);
});
