// The list of the roots keeps itself up to date: whoever writes a root, in this window or another, the engine says it, and a change
// asked from the list is not refused. The list is read again only when it says something else.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { IRIS, NORA, THEO, chooseFromRootMenu, inRootActions } from '../support/root-actions.mjs';
import { ROOTS, editInput, inRoots, openRoot } from '../support/roots.mjs';
import { refuseNext } from '../support/refusals.mjs';
import { text } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, page, typeAtEnd } from '../support/ui.mjs';

const MADRE = `${ROOTS}/characters/la-madre-de-theo.md`;

/** Theo and his mother answer to the same name, which Salud puts right by leaving it to one of them. */
const oneAliasForTwo = (space) => {
  for (const file of [THEO, MADRE]) {
    const root = path.join(space, file);
    const named = readFileSync(root, 'utf8').replace('x-vivarium-alias: []', 'x-vivarium-alias:\n  - Chico');
    // His mother's file of the fixture says no type, and one that cannot be read answers to no name.
    writeFileSync(root, named.includes('type:') ? named : named.replace('---\n', '---\ntype: Character\n'));
  }
};

/** An entry of the menu of a row that opens a question, and the question there. */
async function askFromTheList(browser, name, entry) {
  await chooseFromRootMenu(browser, name, entry);
  await eventually(() => browser.execute(() => Boolean(document.querySelector('dialog[open]'))), Boolean, { message: `the question of «${entry}»` });
}

/** «Eliminar…» from the menu of a row of the list, and yes to the question. */
async function deleteFromTheList(browser, space, name, file) {
  await askFromTheList(browser, name, 'Eliminar…');
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, file)), Boolean, { message: `${name} deleted, and not refused` });
}

/** Presses a button of Salud by its words, in the row that says `row`. */
const pressInHealth = (browser, row, button) => eventually(() => browser.execute((row, button) => {
  const item = [...document.querySelectorAll('vv-health-settings ki-list-item')].find((one) => one.textContent.includes(row));
  const found = [...(item?.querySelectorAll('ki-button') ?? [])].find((one) => one.textContent.trim().startsWith(button));
  found?.shadowRoot.querySelector('button').click();
  return Boolean(found);
}, row, button), Boolean, { message: `«${button}» in the row of ${row}` });

/** From now on the page counts how many times it asks for the list of roots. */
const countLists = (browser) => browser.execute(() => {
  const fetching = window.fetch;
  window.listsAsked = 0;
  window.fetch = (input, init) => {
    if (decodeURIComponent(String(input?.url ?? input)).split('/').pop() === 'list_roots') window.listsAsked += 1;
    return fetching.call(window, input, init);
  };
});

test('root-list-1 · a root written from the window of Ajustes can be deleted from the list of the main one', () => inRootActions(async ({ browser, space }) => {
  await chooseFromSpaceMenu(browser, 'Ajustes');
  await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'), { message: 'the window of Ajustes' });
  await browser.switchToWindow('settings');
  await eventually(() => page(browser, 'find', 'Modelos y salud'), (hits) => hits.length > 0, { message: 'its sections' });
  await page(browser, 'click', 'Modelos y salud');
  await pressInHealth(browser, 'Chico', 'Elegir');
  await pressInHealth(browser, 'Chico', 'Dejarlo en Theo');
  // The row goes once the call has answered and the trees are read again: the file is written before that.
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-health-settings ki-list-item')].some((one) => one.textContent.includes('Chico'))),
    (still) => !still, { message: 'the row of the name gone from Salud' });
  assert.ok(!text(space, MADRE).includes('- Chico'), 'the name taken off his mother');
  await browser.switchToWindow('main');
  await deleteFromTheList(browser, space, 'La madre de Theo', MADRE);
}, { prepare: oneAliasForTwo }));

test('root-list-2 · typing in an open root asks for no list, and its row can be changed once another is open', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Nora Vance', { message: 'her page' });
  await new Promise((resolve) => setTimeout(resolve, 1500));
  await countLists(browser);
  await typeAtEnd(browser, 0, ' Nadie miraba.');
  await eventually(() => text(space, NORA), (source) => source.includes('Nadie miraba.'), { message: 'saved' });
  await new Promise((resolve) => setTimeout(resolve, 1500));
  assert.equal(await browser.execute(() => window.listsAsked), 0, 'the list is not read again for her words');
  await openRoot(browser, 'El puerto');
  await deleteFromTheList(browser, space, 'Nora Vance', NORA);
}));

/** Another program changes the name in a root's file, so that its row says when the list has heard of the write. */
async function renamedOutside(browser, space, file, was, now) {
  const root = path.join(space, file);
  writeFileSync(root, readFileSync(root, 'utf8').replace(was, now));
  await eventually(() => page(browser, 'find', now, 'navigator'), (hits) => hits.length > 0, { message: `the list has heard of ${now}` });
}

const questionGone = (browser) => eventually(() => browser.execute(() => !document.querySelector('dialog[open]')), Boolean, { message: 'the question answered, and not refused' });

test('root-list-3 · a question that stood while another program wrote its root is answered over the root as it is now', () => inRootActions(async ({ browser, space }) => {
  await askFromTheList(browser, 'Theo', 'Eliminar…');
  await renamedOutside(browser, space, THEO, 'Theo', 'Teodoro');
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, THEO)), Boolean, { message: 'Theo deleted, and not refused' });
  await questionGone(browser);

  await askFromTheList(browser, 'Nora Vance', 'Marcar como obsoleta…');
  await renamedOutside(browser, space, NORA, 'Nora Vance', 'Nora Vega');
  await page(browser, 'click', 'Marcar como obsoleta', 'dialog');
  await eventually(() => text(space, NORA), (source) => source.includes('status: deprecated'), { message: 'Nora marked, and not refused' });
  await questionGone(browser);

  await askFromTheList(browser, 'Iris Calloway', 'Renombrar…');
  await renamedOutside(browser, space, IRIS, 'Iris Calloway', 'Iris Cole');
  await editInput(browser, 'vv-root-name-dialog ki-input', 'Iris Marsh');
  await page(browser, 'click', 'Renombrar', 'dialog');
  await eventually(() => text(space, IRIS), (source) => source.includes('Iris Marsh'), { message: 'Iris renamed, and not refused' });
}));

test('root-list-4 · a question the engine refuses because the root is another reads the list again, to be tried again', () => inRoots(async (browser, space) => {
  await askFromTheList(browser, 'Nora Vance', 'Eliminar…');
  await countLists(browser);
  await refuseNext(browser, 'delete_root', 'externalEditConflict');
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => browser.execute(() => document.querySelector('dialog[open]')?.textContent ?? ''), (said) => said.includes('Vuelve a intentarlo'), { message: 'the refusal is said' });
  await eventually(() => browser.execute(() => window.listsAsked), (asked) => asked > 0, { message: 'the list read again', timeout: 5000 });
  await page(browser, 'click', 'Eliminar', 'dialog');
  await eventually(() => !existsSync(path.join(space, NORA)), Boolean, { message: 'deleted at the second try' });
}));
