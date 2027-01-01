// gdd:navigation-1, navigation-2, navigation-3 — One place stands in the centre at a time: a page of the author space and a view
// of the work give way to each other, the row menu's «Abrir» brings the part back over a view, and «Atrás» passes over a part
// that is gone.
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { CHAPTER_5 } from '../support/paths.mjs';
import { chooseFromRootMenu } from '../support/root-actions.mjs';
import { NORA, inRoots, openRoot } from '../support/roots.mjs';
import { chooseFromSpaceMenu, eventually, openBranch, openView, page, showsPhrase } from '../support/ui.mjs';
import { PART_2_ID, chooseFromBranchMenu, openBranchMenu, withWork } from '../support/workspace-shell.mjs';

const PART_2 = `${CHAPTER_5}/part-2.md`;
const shown = (browser, selector) => browser.execute((selector) => Boolean(document.querySelector(selector)), selector);
const mapShown = (browser) => shown(browser, 'vv-map');

test('navigation-1 · «Tu voz» over the map takes its place, and «Mapa» in the lateral then brings the map back in place of the voice', () => withWork(async ({ browser }) => {
  await openBranch(browser, 'Parte (II)');
  await openView(browser, 'Mapa');
  await eventually(() => mapShown(browser), Boolean, { message: 'the map' });
  await chooseFromSpaceMenu(browser, 'Tu voz');
  await eventually(() => page(browser, 'shownWords', null), (words) => showsPhrase(words, 'Voz actual'), { message: 'the voice screen' });
  assert.equal(await mapShown(browser), false, 'the map gave way to the voice: the two do not share the centre');
  await openView(browser, 'Mapa');
  await eventually(() => mapShown(browser), Boolean, { message: 'the map back from the lateral' });
  assert.equal(await shown(browser, 'vv-voice'), false, 'the voice gave way to the map');
}));

test('navigation-2 · «Abrir» in the row menu of the part already open brings it back in place of the map', () => withWork(async ({ browser }) => {
  await openBranch(browser, 'Parte (II)');
  await openView(browser, 'Mapa');
  await eventually(() => mapShown(browser), Boolean, { message: 'the map' });
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'open');
  await eventually(() => mapShown(browser), (map) => map === false, { message: 'the map giving way to the part' });
  const editor = await eventually(() => page(browser, 'editor'), (seen) => seen.exists, { message: 'the editor' });
  assert.equal(editor.title, 'Parte (II)');
}));

test('navigation-3 · «Atrás» right after deleting the open part passes over it and goes to the place before', () => withWork(async ({ browser, space }) => {
  await openBranch(browser, 'Parte (II)');
  await openView(browser, 'Mapa');
  await eventually(() => mapShown(browser), Boolean, { message: 'the map' });
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranch(browser, 'Parte (I)');
  await openBranch(browser, 'Parte (II)');
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'delete');
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, PART_2)), Boolean, { message: 'part 2 deleted' });
  await eventually(() => page(browser, 'editor'), (seen) => seen.exists && seen.title === 'Parte (I)', { message: 'its neighbour, part 1, open' });
  await page(browser, 'click', 'Atrás', 'titleBar');
  await eventually(() => mapShown(browser), Boolean, { message: 'one «Atrás» passing over the deleted part and over part 1, where the author is, to the map' });
}));

test('navigation-3 · «Atrás» passes over a root deleted since, and says nothing of it', () => inRoots(async (browser, space) => {
  await openView(browser, 'Mapa');
  await eventually(() => mapShown(browser), Boolean, { message: 'the map' });
  await openRoot(browser, 'Nora Vance');
  await openRoot(browser, 'Iris Calloway');
  await chooseFromRootMenu(browser, 'Nora Vance', 'Eliminar…');
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, NORA)), Boolean, { message: 'Nora deleted' });
  await page(browser, 'click', 'Atrás', 'titleBar');
  await eventually(() => mapShown(browser), Boolean, { message: 'one «Atrás» passing over the deleted root to the map' });
  assert.equal(await browser.execute(() => document.body.innerText.includes('No se ha podido abrir')), false, 'no notice about a place she did not ask for');
}));
