// gdd:menu-bar-3, menu-bar-4 — The macOS menu follows the screen: an item is unavailable when its button is, and choosing one
// runs what the button of the same action runs. (menu-bar-1 and menu-bar-2 are the menu's own declaration, read by the unit
// tests of src-tauri/src/menu.rs.)
// gdd:E152: in a work that goes out all together, the menu's «Marcar como publicada…» is approving, with the level's name.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, waitForLibrary } from '../support/ui.mjs';
import { branchDialog } from '../support/workspace-shell.mjs';

const state = (browser) => browser.executeAsync((done) => {
  window.__TAURI_INTERNALS__.invoke('debug_menu_state').then(done, (error) => done({ error: String(error) }));
});
const choose = (browser, action) => browser.executeAsync((action, done) => {
  window.__TAURI_INTERNALS__.invoke('plugin:event|emit', { event: 'app-menu', payload: action }).then(() => done(true), (error) => done(String(error)));
}, action);
/** A branch with a title of its own: the row says its number and the editor only the title. */
const openRow = async (browser, label) => {
  const rows = await eventually(() => page(browser, 'rows'), (now) => now.some((row) => row.label === label), { message: `the row ${label}` });
  await page(browser, 'clickRowAt', rows.findIndex((row) => row.label === label));
};
const available = (items) => items.filter(([, on]) => on).map(([label]) => label);

// On 24 December 2026 «Comprobar antes de publicar» left the menu: «Revisar» does what it did. On 27 December «Guardar versión
// con nombre» and «Copiar el texto para publicar» left it too (they stay in «⋯», with their shortcuts), and the item that reads
// aloud names the work's own level (board MenusEscribir).
test('menu-bar-3 and menu-bar-4 · the menu is unavailable with no work, follows the open part, and runs what its button runs', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    const idle = await eventually(() => state(browser), (items) => Array.isArray(items) && items.length > 10, { message: 'the menu declared' });
    const labels = idle.map(([label]) => label);
    assert.deepEqual(labels.slice(0, 7), ['Nueva rama', 'Nueva raíz…', 'Añadir material…', 'Revisar', 'Pedir borrador', 'Marcar como publicada…', 'Cerrar ciclo…']);
    assert.deepEqual(labels.slice(7, 12), ['Escuchar', 'Modo foco', 'Ajustes del árbol…', 'Publicar la obra…', 'Mostrar en el Finder']);
    assert.ok(!labels.includes('Guardar versión con nombre…') && !labels.includes('Copiar el texto para publicar'), labels.join(' | '));
    assert.deepEqual(available(idle), [], 'with no work open nothing that acts on a work is available');

    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)');
    const open = await eventually(() => state(browser), (items) => available(items).includes('Marcar como publicada…'), { message: 'the menu following the open part' });
    const on = available(open);
    for (const label of ['Nueva rama', 'Revisar', 'Marcar como publicada…', 'Cerrar ciclo…', 'Escuchar la parte', 'Modo foco', 'Publicar la obra…', 'Mostrar en el Finder']) {
      assert.ok(on.includes(label), `${label} is available with part 2 open: ${on.join(' | ')}`);
    }
    assert.ok(!on.includes('Pedir borrador'), 'with no AI connected the draft is unavailable, as its button is; «Revisar» also checks without one');

    await choose(browser, 'newRoot');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('.root-menu'))), Boolean, { message: 'the menu of new roots opened by «Nueva raíz…»' });
    await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    // ⌥⌘S is no longer the menu's: the screen itself answers it.
    await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyS', key: 's', metaKey: true, altKey: true, bubbles: true })));
    const dialog = await eventually(() => branchDialog(browser), (found) => found?.kind === 'named', { message: 'the question the shortcut opens' });
    assert.match(dialog.text, /Guardar versión con nombre/);
    await page(browser, 'click', 'Cancelar', 'dialog');
    await choose(browser, 'draft');
    assert.equal(await branchDialog(browser), null, 'an action that cannot be done does nothing');

    // The two items that carry the shortcuts the title bar says, ⌃⌘S and ⌥⌘0, do what its buttons do.
    for (const side of ['navigator', 'panel']) {
      const shown = () => page(browser, 'regionExists', side);
      const before = await shown();
      await choose(browser, side);
      await eventually(shown, (now) => now === !before, { message: `the menu changing the ${side}` });
      await choose(browser, side);
      await eventually(shown, (now) => now === before, { message: `the menu putting the ${side} back` });
    }

    // The menu of new roots opens in the lateral, which comes back when it was folded.
    await choose(browser, 'navigator');
    await eventually(() => page(browser, 'regionExists', 'navigator'), (now) => !now, { message: 'the lateral folded' });
    await choose(browser, 'newRoot');
    await eventually(() => browser.execute(() => document.querySelector('.root-menu')?.checkVisibility() ?? false), Boolean, { message: 'the menu of new roots, with the lateral folded before' });
    await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    await choose(browser, 'focus');
    await eventually(() => state(browser), (items) => !available(items).includes('Nueva raíz…'), { message: '«Nueva raíz…» unavailable where there is no lateral to open it in' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('E152 · in a Libre guide the menu approves where a work by installments marks as published', async () => {
  const space = makeSpace({ from: 'pan-de-casa-space' });
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser, 'Pan de casa');
    await openWork(browser, 'Pan de casa');
    await expandAll(browser);
    const label = 'Aprobar el tema';
    await openRow(browser, '3.2 · Reposo en frío');
    const draft = await eventually(() => state(browser), (items) => available(items).includes(label), { message: 'the menu approving the draft' });
    assert.ok(!draft.some(([item]) => item === 'Marcar como publicada…'), 'nothing is marked as published here');
    await openRow(browser, '3.1 · Cuánto amasar');
    await eventually(() => state(browser), (items) => !available(items).includes(label) && available(items).includes('Modo foco'), { message: 'an approved text has nothing to approve' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});
