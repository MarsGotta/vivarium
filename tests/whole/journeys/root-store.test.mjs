// What the store of the open root must go on doing: each of these was once lost, and nothing else held it.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { inRootActions, THEO, NORA, chooseFromRootMenu } from '../support/root-actions.mjs';
import { refuseNext } from '../support/refusals.mjs';
import { ROOTS, editInput, inRoots, openProperty, openRoot } from '../support/roots.mjs';
import { outside } from '../support/outside-files.mjs';
import { text } from '../support/space.mjs';
import { eventually, page, pressBarView, type, typeAtEnd } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const HARBOUR = `${ROOTS}/places/harbour.md`;

/** The heading of what the page of the root says could not be done; none when it says nothing. */
const alert = (browser) => browser.execute(() => document.querySelector('vv-root-pane ki-alert')?.heading ?? null);
const saved = (space, name, holds) => eventually(() => text(space, name), (source) => source.includes(holds), { message: `«${holds}» in ${name}` });
const stands = (browser, words) => eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes(words), { message: `«${words}» on the page` });
/** Says from the lateral how a root goes to the team. */
const goesToTheTeam = (browser, name, how) => eventually(() => browser.execute((name, how) => {
  const entry = document.querySelector(`.root-context [data-context="${how}"]`);
  entry?.click();
  const row = [...document.querySelectorAll('.root-row')].find((one) => one.textContent.trim() === name);
  if (!entry) row?.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
  return Boolean(entry);
}, name, how), Boolean, { message: `${name} to go to the team: ${how}` });

test('root-store-1 · a page read again late leaves the engine holding the root she went to, which is saved', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await stands(browser, 'Miró el agua.');
  await slow(browser, 'peek_root', 4_000);
  outside.replace(space, NORA, 'Miró el agua.', 'Miró el río.');
  await eventually(() => answersHeld(browser), (held) => held > 0, { message: 'the page asking for its root again', timeout: 30_000 });
  await openRoot(browser, 'El puerto');
  await eventually(() => answersHeld(browser), (held) => held === 0, { message: 'the late answer', timeout: 30_000 });
  await typeAtEnd(browser, 0, ' Nadie miraba.');
  await saved(space, HARBOUR, 'Nadie miraba.');
  assert.equal(await alert(browser), null);
}));

test('root-store-2 · a root marked obsolete from the lateral keeps the words just typed in it, and can be brought back', () => inRootActions(async ({ browser, space }) => {
  await openRoot(browser, 'Theo');
  await stands(browser, 'Theo cerró el cuaderno.');
  await typeAtEnd(browser, 0, ' Nadie miraba.', { gap: 0 });
  await chooseFromRootMenu(browser, 'Theo', 'Marcar como obsoleta…');
  await page(browser, 'click', 'Marcar como obsoleta', 'dialog');
  await eventually(() => text(space, THEO), (source) => source.includes('status: deprecated'), { message: 'marked' });
  assert.ok(text(space, THEO).includes('Nadie miraba.'), 'her words were written first');
  await eventually(() => page(browser, 'find', 'Deshacer', null), (hits) => hits.length > 0, { message: 'the way back' });
  await page(browser, 'click', 'Deshacer', null);
  await eventually(() => text(space, THEO), (source) => source.includes('status: draft') && source.includes('Nadie miraba.'), { message: 'brought back with her words' });
}));

test('root-store-3 · saying how the open root goes to the team keeps the words just typed in it', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await stands(browser, 'Miró el agua.');
  await typeAtEnd(browser, 0, ' Nadie miraba.', { gap: 0 });
  await goesToTheTeam(browser, 'Nora Vance', 'never');
  await saved(space, NORA, 'x-vivarium-context: ');
  await saved(space, NORA, 'Nadie miraba.');
  assert.match(text(space, NORA), /^x-vivarium-context: "?never"?$/m);
  await stands(browser, 'Nadie miraba.');
  assert.equal(await alert(browser), null);
}));

test('root-store-4 · a root another program makes while the page is saved is listed all the same', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await stands(browser, 'Miró el agua.');
  await slow(browser, 'list_roots', 8_000);
  outside.write(space, `${ROOTS}/characters/marta-vela.md`, '---\ntype: Character\ntitle: Marta Vela\n---\n\nLlegó tarde.\n');
  await eventually(() => answersHeld(browser), (held) => held > 0, { message: 'the list being read again', timeout: 30_000 });
  await typeAtEnd(browser, 0, ' Nadie miraba.', { gap: 0 });
  await saved(space, NORA, 'Nadie miraba.');
  await eventually(() => page(browser, 'find', 'Marta Vela', 'navigator'), (hits) => hits.length > 0, { message: 'the new root in the list', timeout: 30_000 });
}));

test('root-store-5 · «Volver a intentar» takes the alert away when it writes a property that could not be written', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await stands(browser, 'Miró el agua.');
  await openProperty(browser, 'Papel');
  await refuseNext(browser, 'change_root_property');
  await eventually(() => browser.execute(() => {
    const area = document.querySelector('vv-property-panel ki-textarea')?.shadowRoot?.querySelector('textarea');
    if (!area) return false;
    area.focus();
    area.value = 'Vigila el faro';
    area.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, data: 'Vigila el faro' }));
    return true;
  }), Boolean, { message: 'the field of the property' });
  await eventually(() => alert(browser), (heading) => heading === 'No se ha podido guardar la raíz.', { message: 'the alert' });
  await page(browser, 'click', 'Volver a intentar', 'editor');
  await saved(space, NORA, 'Vigila el faro');
  await eventually(() => alert(browser), (heading) => heading === null, { message: 'no alert' });
}));

test('root-store-6 · the question about what another program wrote stays when something else cannot be done', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await stands(browser, 'Miró el agua.');
  await typeAtEnd(browser, 0, ' Nadie miraba.', { gap: 0 });
  outside.replace(space, NORA, 'Miró el agua.', 'Miró el río.');
  const question = 'El archivo ha cambiado fuera de Vivarium. Tus cambios siguen aquí.';
  await eventually(() => alert(browser), (heading) => heading === question, { message: 'the question' });
  await refuseNext(browser, 'set_root_context');
  await goesToTheTeam(browser, 'Iris Calloway', 'never');
  await new Promise((resolve) => setTimeout(resolve, 1500));
  assert.equal(await alert(browser), question);
  assert.ok(!text(space, NORA).includes('Nadie miraba.'), 'nothing of hers was written over the other words');
}));


test('root-store-7 · «Deshacer» puts a property back once the words written since have been saved', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await stands(browser, 'Miró el agua.');
  await openProperty(browser, 'Papel');
  await eventually(() => browser.execute(() => {
    const button = [...document.querySelectorAll('vv-property-panel ki-button')].find((one) => one.textContent.trim() === 'Quitar de Nora');
    button?.click();
    return Boolean(button);
  }), Boolean, { message: 'the property taken out' });
  await eventually(() => page(browser, 'find', 'Deshacer', null), (hits) => hits.length > 0, { message: 'the way back' });
  await typeAtEnd(browser, 0, ' Nadie miraba.', { gap: 0 });
  await saved(space, NORA, 'Nadie miraba.');
  assert.ok(!text(space, NORA).includes('Vigila el puerto'));
  await page(browser, 'click', 'Deshacer', null);
  await saved(space, NORA, 'Vigila el puerto');
  assert.ok(text(space, NORA).includes('Nadie miraba.'));
  assert.equal(await alert(browser), null);
}));

test('root-store-8 · words not saved yet go with their root to the place another program moves it to', () => inRoots(async (browser, space) => {
  const moved = `${ROOTS}/characters/nora.md`;
  await openRoot(browser, 'Nora Vance');
  await stands(browser, 'Miró el agua.');
  // A paragraph of hers, saved: the page names it, and the file read anew would name it otherwise.
  await page(browser, 'caret', 0, 'end');
  await browser.keys('Enter');
  await type(browser, 'Se sentó.');
  await saved(space, NORA, 'Se sentó.');
  await slow(browser, 'open_root', 3_000);
  outside.move(space, NORA, moved);
  await eventually(() => answersHeld(browser), (held) => held > 0, { message: 'the page opening its root where it is now', timeout: 30_000 });
  await typeAtEnd(browser, 1, ' Nadie miraba.', { gap: 0 });
  await saved(space, moved, 'Se sentó. Nadie miraba.');
  await stands(browser, 'Nadie miraba.');
  await eventually(() => alert(browser), (heading) => heading === null, { message: 'no alert' });
  assert.ok(!(existsSync(path.join(space, NORA)) && text(space, NORA).includes('Nadie miraba.')), 'nothing of hers is written where the file was');
  await typeAtEnd(browser, 1, ' Esperó.');
  await saved(space, moved, 'Nadie miraba. Esperó.');
}));

test('root-store-11 · a root another program moved and changed says so, keeps her words, and is read where it is now', () => inRoots(async (browser, space) => {
  const moved = `${ROOTS}/characters/nora.md`;
  await openRoot(browser, 'Nora Vance');
  await stands(browser, 'Miró el agua.');
  await slow(browser, 'open_root', 3_000);
  // The pause saves while the page is still opening the new place, and is answered after it.
  await slow(browser, 'save_root', 4_000);
  outside.move(space, NORA, moved);
  writeFileSync(path.join(space, moved), text(space, moved).replace('Miró el agua.', 'Miró el río.'));
  await eventually(() => answersHeld(browser), (held) => held > 0, { message: 'the page opening its root where it is now', timeout: 30_000 });
  await typeAtEnd(browser, 0, ' Nadie miraba.', { gap: 0 });
  await eventually(() => alert(browser), (heading) => heading === 'El archivo ha cambiado fuera de Vivarium. Tus cambios siguen aquí.', { message: 'what happened' });
  assert.ok((await page(browser, 'shownText', 'editor')).includes('Nadie miraba.'), 'her words stay on the page');
  // The old place is gone, or holds only the note that says where the root went.
  assert.ok(![NORA, moved].some((file) => existsSync(path.join(space, file)) && text(space, file).includes('Nadie miraba.')), 'nothing of hers is written over either file');
  await page(browser, 'click', 'Descartar mis cambios y recargar', 'editor');
  await stands(browser, 'Miró el río.');
  await eventually(() => alert(browser), (heading) => heading === null, { message: 'no alert' });
}));

test('root-store-9 · a root the map wrote in, which is not the open one, can still be changed from the list', () => inRoots(async (browser, space) => {
  const connection = 'x-vivarium-connections:\n  - with: ../places/harbour.md\n    labels: [{ value: vive allí }]\n';
  const nora = path.join(space, NORA);
  writeFileSync(nora, readFileSync(nora, 'utf8').replace('x-other-tool:', `${connection}x-other-tool:`));
  await openRoot(browser, 'El puerto');
  await pressBarView(browser, 'Mapa');
  await eventually(() => browser.execute(() => {
    const label = [...document.querySelectorAll('vv-map .vv-edge-label')].find((one) => one.textContent.trim() === 'vive allí');
    document.querySelector(`vv-map [data-hit="${label?.dataset.edge}"]`)?.dispatchEvent(new MouseEvent('click', { bubbles: true }));
    return Boolean(document.querySelector('vv-map-edge ki-input'));
  }), Boolean, { message: 'the panel of the line' });
  await editInput(browser, 'vv-map-edge ki-input', 'amarra allí');
  await browser.execute(() => document.querySelector('vv-map-edge ki-input').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
  await saved(space, NORA, 'amarra allí');
  await new Promise((resolve) => setTimeout(resolve, 1000));
  await goesToTheTeam(browser, 'Nora Vance', 'never');
  await eventually(() => text(space, NORA), (source) => /^x-vivarium-context: "?never"?$/m.test(source), { message: 'kept from the team' });
}));

test('root-store-10 · «Volver a intentar» does again what could not be written beside the page', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await stands(browser, 'Miró el agua.');
  await refuseNext(browser, 'set_root_context');
  await goesToTheTeam(browser, 'Nora Vance', 'never');
  await eventually(() => alert(browser), (heading) => heading === 'No se ha podido guardar la raíz.', { message: 'the alert' });
  await page(browser, 'click', 'Volver a intentar', 'editor');
  await saved(space, NORA, 'x-vivarium-context: ');
  await eventually(() => alert(browser), (heading) => heading === null, { message: 'no alert' });
}));

test('root-store-11 · a root another program writes so that it draws the same goes on being saved', () => inRoots(async (browser, space) => {
  await openRoot(browser, 'Nora Vance');
  await stands(browser, 'Miró el agua.');
  await slow(browser, 'peek_root', 1_000);
  outside.write(space, NORA, `${text(space, NORA)}\n`);
  await eventually(() => answersHeld(browser), (held) => held > 0, { message: 'the page reading its root again', timeout: 30_000 });
  await eventually(() => answersHeld(browser), (held) => held === 0, { message: 'the file read', timeout: 30_000 });
  await new Promise((resolve) => setTimeout(resolve, 1500));
  await typeAtEnd(browser, 0, ' Nadie miraba.');
  await saved(space, NORA, 'Nadie miraba.');
  assert.equal(await alert(browser), null);
}));
