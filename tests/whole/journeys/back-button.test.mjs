// «Atrás» in the title bar of every view of a work (polish after the author's test): it goes back to the screen the author was on,
// one level up the trail when there is none, ⌘[ does the same, and the library home has no button.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { mentionSpace, openMentionBranch } from '../support/mentions.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openWork, page, waitForLibrary } from '../support/ui.mjs';

const backButtons = (browser) => browser.execute(() => [...document.querySelectorAll('ki-icon-button[label="Atrás"]')].filter((button) => button.getClientRects().length).length);
const crumb = (browser) => browser.execute(() => document.querySelector('header .trail .crumb')?.textContent.trim() ?? null);
const pressBack = (browser) => browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: '[', metaKey: true, bubbles: true, cancelable: true })));

test('polish-5 · «Atrás» walks back through the views and the parts, ⌘[ does the same, and the library has no button', async () => {
  const space = mentionSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    assert.equal(await backButtons(browser), 0, 'the library home has no «Atrás»');
    await openWork(browser);
    await openMentionBranch(browser);
    assert.equal(await backButtons(browser), 1, 'a work has it, at the left of the trail');
    const place = await browser.execute(() => {
      const element = document.querySelector('header ki-icon-button[label="Atrás"]');
      const button = element.getBoundingClientRect();
      const trail = document.querySelector('header .trail').getBoundingClientRect();
      return { before: button.right <= trail.left + 1, tip: element.closest('ki-tooltip')?.label };
    });
    assert.deepEqual(place, { before: true, tip: 'Atrás (⌘[)' });
    assert.equal((await page(browser, 'editor')).title, 'Parte (II)');

    await page(browser, 'click', 'Mapa', 'titleBar');
    await eventually(() => crumb(browser), (text) => text?.startsWith('Mapa'), { message: 'the map' });
    await page(browser, 'click', 'Métricas', 'titleBar');
    await eventually(() => crumb(browser), (text) => text?.startsWith('Métricas'), { message: 'the metrics' });
    await page(browser, 'click', 'Atrás', 'titleBar');
    await eventually(() => crumb(browser), (text) => text?.startsWith('Mapa'), { message: 'back to the map' });
    await page(browser, 'click', 'Atrás', 'titleBar');
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { message: 'back to the work, in the part it was' });

    await new Promise((resolve) => setTimeout(resolve, 300));
    await page(browser, 'click', 'Parte (I)', 'navigator');
    await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (I)', { message: 'part I open' });
    await pressBack(browser);
    await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (II)', { message: '⌘[ back to part II' });

    for (let step = 0; step < 8 && await backButtons(browser) > 0; step += 1) {
      await page(browser, 'click', 'Atrás', 'titleBar');
      await new Promise((resolve) => setTimeout(resolve, 400));
    }
    assert.equal(await backButtons(browser), 0, 'with nothing to go back to, «Atrás» goes up the trail to the library, which has no button');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
