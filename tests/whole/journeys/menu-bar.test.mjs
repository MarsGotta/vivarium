// gdd:menu-bar-3, menu-bar-4 — The macOS menu follows the screen: an item is unavailable when its button is, and choosing one
// runs what the button of the same action runs. (menu-bar-1 and menu-bar-2 are the menu's own declaration, read by the unit
// tests of src-tauri/src/menu.rs.)
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, waitForLibrary } from '../support/ui.mjs';
import { branchDialog } from '../support/workspace-shell.mjs';

const state = (browser) => browser.executeAsync((done) => {
  window.__TAURI_INTERNALS__.invoke('menu_state').then(done, (error) => done({ error: String(error) }));
});
const choose = (browser, action) => browser.executeAsync((action, done) => {
  window.__TAURI_INTERNALS__.invoke('plugin:event|emit', { event: 'app-menu', payload: action }).then(() => done(true), (error) => done(String(error)));
}, action);
const available = (items) => items.filter(([, on]) => on).map(([label]) => label);

// On 24 December 2026 «Comprobar antes de publicar» left the menu: «Revisar» does what it did.
test('menu-bar-3 and menu-bar-4 · the menu is unavailable with no work, follows the open part, and runs what its button runs', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    const idle = await eventually(() => state(browser), (items) => Array.isArray(items) && items.length > 10, { message: 'the menu declared' });
    const labels = idle.map(([label]) => label);
    assert.deepEqual(labels.slice(0, 6), ['Nueva rama', 'Nueva raíz…', 'Revisar', 'Pedir borrador', 'Marcar como publicada…', 'Cerrar ciclo…']);
    assert.ok(labels.includes('Guardar versión con nombre…') && labels.includes('Mostrar en el Finder'));
    assert.deepEqual(available(idle), [], 'with no work open nothing that acts on a work is available');

    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)');
    const open = await eventually(() => state(browser), (items) => available(items).includes('Guardar versión con nombre…'), { message: 'the menu following the open part' });
    const on = available(open);
    for (const label of ['Nueva rama', 'Revisar', 'Marcar como publicada…', 'Cerrar ciclo…', 'Guardar versión con nombre…', 'Copiar el texto para publicar', 'Modo foco', 'Mostrar en el Finder']) {
      assert.ok(on.includes(label), `${label} is available with part 2 open: ${on.join(' | ')}`);
    }
    assert.ok(!on.includes('Pedir borrador'), 'with no AI connected the draft is unavailable, as its button is; «Revisar» also checks without one');

    await choose(browser, 'newRoot');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('.root-menu'))), Boolean, { message: 'the menu of new roots opened by «Nueva raíz…»' });
    await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    await choose(browser, 'named');
    const dialog = await eventually(() => branchDialog(browser), (found) => found?.kind === 'named', { message: 'the question the cycle menu opens' });
    assert.match(dialog.text, /Guardar versión con nombre/);
    await page(browser, 'click', 'Cancelar', 'dialog');
    await choose(browser, 'draft');
    assert.equal(await branchDialog(browser), null, 'an action that cannot be done does nothing');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
