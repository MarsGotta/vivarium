// «Copia en la nube» (P25) from the places that lead to it, and what deleting a tree does with a copy.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, truncateSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openSettings } from '../support/appearance.mjs';
import { PART, bareCopy, connect, device, folderFor, openPage, says } from '../support/cloud.mjs';
import { act, press } from '../support/library-page.mjs';
import { click, typeIn, welcome } from '../support/new-tree.mjs';
import { goToSection } from '../support/settings.mjs';
import { chooseFromSpaceMenu, eventually, openWork, page } from '../support/ui.mjs';

test('E120 · P25 · the page is reached from beside «Guardado», the menu of the space and Settings', async (t) => {
  const copy = bareCopy(t);
  const { browser, space } = await device(t);
  await openPage(browser);
  await connect(browser, copy);
  await says(browser, 'Al día');
  await click(browser, path.basename(space));
  await openWork(browser);
  await says(browser, 'Copia al día');
  await click(browser, 'Copia al día');
  await says(browser, 'Tus dispositivos');
  await chooseFromSpaceMenu(browser, 'Biblioteca');
  await openWork(browser);
  await chooseFromSpaceMenu(browser, 'Copia en la nube');
  await says(browser, 'Últimos cambios');
  await chooseFromSpaceMenu(browser, 'Biblioteca');
  await openSettings(browser);
  await goToSection(browser, 'Espacio de autoría', 'Copia en la nube');
  await click(browser, 'Abrir');
  await browser.switchToWindow('main');
  await says(browser, 'Tus dispositivos');
});

test('E127 · E79 · deleting a tree warns of what would be lost, and it comes back from the page', async (t) => {
  const copy = bareCopy(t);
  const { browser, space } = await device(t);
  const video = path.join(space, 'tidewater', 'media', 'harbour.mp4');
  mkdirSync(path.dirname(video), { recursive: true });
  writeFileSync(video, '');
  truncateSync(video, 101 * 1024 * 1024);
  const before = readFileSync(path.join(space, PART));
  await openPage(browser);
  await connect(browser, copy);
  await says(browser, 'Al día');
  await click(browser, path.basename(space));
  await act(browser, 'tidewater', 'Eliminar');
  await says(browser, 'También se quita de tus otros dispositivos');
  await says(browser, 'No se podrá recuperar lo que no cabe en la copia: harbour.mp4.');
  // «Eliminar» waits while Vivarium counts what the copy does not hold.
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-tree-removal ki-button')].some((one) => one.textContent.trim() === 'Eliminar' && !one.disabled && one.shadowRoot?.querySelector('button:not([disabled])'))), Boolean, { message: 'the button ready' });
  await press(browser, 'vv-tree-removal ki-button', 'Eliminar');
  await eventually(() => existsSync(path.join(space, 'tidewater')), (there) => !there, { message: 'the tree gone' });
  await openPage(browser);
  await says(browser, 'Árbol eliminado');
  await browser.execute(() => [...document.querySelectorAll('vv-cloud-changes .row')].find((row) => row.textContent.includes('Árbol eliminado')).click());
  await click(browser, 'Recuperar el árbol');
  await eventually(() => existsSync(path.join(space, PART)), Boolean, { message: 'the tree back' });
  assert.deepEqual(readFileSync(path.join(space, PART)), before);
  assert.ok((await page(browser, 'shownWords', null)).length > 0);
});

test('E116 · P25 · a new space that also wants a copy starts on its first step', async (t) => {
  const folder = folderFor(t, 'welcome');
  const app = await launchApp(undefined, { env: { VIVARIUM_DEBUG_PICK_FOLDER: folder } });
  t.after(() => app.close());
  const { browser } = app;
  await welcome(browser);
  await click(browser, 'Cambiar…');
  await typeIn(browser, 'vv-author-space ki-input', 'Mareas');
  await browser.execute(() => [...document.querySelectorAll('vv-author-space ki-checkbox')].find((box) => box.textContent.includes('copia en la nube')).click());
  await click(browser, 'Crear el espacio');
  await says(browser, '¿Dónde guardamos tu copia?');
});
