// gdd:settings-5 — Another folder becomes the author space with something open in the main window: that window goes there once what
// she wrote is saved in the space it belongs to, and stays where it was, saying so in Ajustes, when it cannot be saved.
import assert from 'node:assert/strict';
import { chmodSync, mkdtempSync, realpathSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { click, treeDetails, typeIn } from '../support/new-tree.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { refuseNext } from '../support/refusals.mjs';
import { goToSection } from '../support/settings.mjs';
import { makeSpace, snapshot, snapshotDiff, text } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, page, statusBar, typeAtEnd, waitForLibrary } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const FERRY = 'Se oyó el ferry.';

/** The main window on Parte (II), with Ajustes asked for from the foot of the lateral. */
async function fromThePart(browser) {
  await openPart(browser);
  await chooseFromSpaceMenu(browser, 'Ajustes');
}

/** The main window on the library, with Ajustes asked for from its head. */
async function fromTheLibrary(browser) {
  await waitForLibrary(browser);
  await page(browser, 'click', 'Ajustes', 'library');
}

/**
 * The app on a space, with Ajustes opened from where `start` leaves the main window and set at «Espacio de autoría», whose button picks
 * `other`, the second space.
 */
async function betweenTwoSpaces(t, start = fromThePart, more = {}) {
  const home = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-home-')));
  const space = makeSpace({ root: home });
  const other = makeSpace({ root: home });
  const env = { ...more, HOME: home, VIVARIUM_DEBUG_PICK_FOLDER: other, VIVARIUM_DEBUG_SPACE_SETTINGS: path.join(home, 'author-space.json') };
  const app = await launchApp(space, { env });
  t.after(async () => {
    chmodSync(path.join(space, CHAPTER_5), 0o755);
    await app.close();
    rmSync(home, { recursive: true, force: true });
  });
  const { browser } = app;
  await start(browser);
  await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'), { message: 'the Settings window' });
  await browser.switchToWindow('settings');
  await eventually(() => page(browser, 'find', 'Espacio de autoría'), (hits) => hits.length > 0, { message: 'the sections of Settings' });
  await goToSection(browser, 'Espacio de autoría', 'Elegir otra carpeta…');
  await browser.switchToWindow('main');
  return { browser, space, other };
}

const folderShown = (browser) => browser.execute(() => document.querySelector('vv-space-settings .path')?.textContent.trim());

test('settings-5 · what she has just written is saved in its space before the window goes to another one', async (t) => {
  const { browser, space, other } = await betweenTwoSpaces(t);
  const before = snapshot(other);
  await typeAtEnd(browser, -1, ` ${FERRY}`, { gap: 0 });
  await browser.switchToWindow('settings');
  await page(browser, 'click', 'Elegir otra carpeta…');
  await eventually(() => folderShown(browser), (folder) => folder === `~/${path.basename(other)}`, { message: 'the other space' });
  assert.ok(text(space, PART_2).includes(FERRY), 'the space she left holds her words');
  await browser.switchToWindow('main');
  await waitForLibrary(browser);
  assert.equal((await page(browser, 'editor')).exists, false, 'no text of the other space stays open');
  assert.equal(snapshotDiff(before, snapshot(other)), '', 'nothing was written in the space she went to');
});

test('settings-5 · with words that cannot be saved she stays in her space, Ajustes says why, and they are saved once they can be', async (t) => {
  const { browser, space, other } = await betweenTwoSpaces(t);
  chmodSync(path.join(space, CHAPTER_5), 0o555);
  await typeAtEnd(browser, -1, ` ${FERRY}`, { gap: 0 });
  await eventually(() => statusBar(browser), (said) => (said ?? '').includes('Sin guardar'), { message: 'the bar saying it is not saved' });
  await browser.switchToWindow('settings');
  await page(browser, 'click', 'Elegir otra carpeta…');
  await eventually(() => browser.execute(() => document.querySelector('vv-space-settings [role="status"]')?.textContent ?? ''),
    (said) => said.includes('no se ha podido guardar'), { message: 'why the space did not change' });
  assert.equal(await folderShown(browser), `~/${path.basename(space)}`);
  assert.notEqual(path.basename(space), path.basename(other));
  await browser.switchToWindow('main');
  const editor = await page(browser, 'editor');
  assert.equal(editor.title, 'Parte (II)');
  assert.ok(editor.text.includes(FERRY), 'her words are still in the editor');
  chmodSync(path.join(space, CHAPTER_5), 0o755);
  await typeAtEnd(browser, -1, ' Luego, nada.', { gap: 0 });
  await eventually(() => text(space, PART_2), (source) => source.includes(`${FERRY} Luego, nada.`), { message: 'both sentences saved in her space' });
});

test('settings-5 · a tree she had begun to plant in one space is not left on the screen in the other', async (t) => {
  const { browser, other } = await betweenTwoSpaces(t, fromTheLibrary);
  await page(browser, 'click', 'Nuevo árbol');
  await eventually(() => browser.execute(() => !!document.querySelector('vv-new-tree ki-input')), Boolean, { message: 'the new tree' });
  await browser.switchToWindow('settings');
  await page(browser, 'click', 'Elegir otra carpeta…');
  await eventually(() => folderShown(browser), (folder) => folder === `~/${path.basename(other)}`, { message: 'the other space' });
  await browser.switchToWindow('main');
  await waitForLibrary(browser);
});

test('settings-5 · what she sent about a new tree in one space is not put in the message field of the other when no answer comes', async (t) => {
  const fake = fakeClaude({ review: 'new-tree' });
  t.after(() => fake.close());
  const { browser, other } = await betweenTwoSpaces(t, fromTheLibrary, fake.env);
  await treeDetails(browser);
  await click(browser, 'Continuar a la conversación');
  // The assistant is slow and then fails, so that she has gone to the other space by the time the page hears of it.
  await refuseNext(browser, 'discuss_tree');
  await slow(browser, 'discuss_tree', 6_000);
  await typeIn(browser, 'vv-new-tree .conversation ki-prompt-input', 'Una farera se queda en el faro.');
  await eventually(() => browser.execute(() => {
    const send = document.querySelector('vv-new-tree ki-prompt-input')?.shadowRoot?.querySelector('[part~="send"]');
    if (!send || send.disabled) return false;
    send.click();
    return true;
  }), Boolean, { message: 'sending the idea' });
  await eventually(() => answersHeld(browser), (held) => held > 0, { message: 'the message sent' });
  await browser.switchToWindow('settings');
  await page(browser, 'click', 'Elegir otra carpeta…');
  await eventually(() => folderShown(browser), (folder) => folder === `~/${path.basename(other)}`, { message: 'the other space' });
  await browser.switchToWindow('main');
  await waitForLibrary(browser);
  await eventually(() => answersHeld(browser), (held) => held === 0, { message: 'the page hearing of the failure' });
  await treeDetails(browser, 'El faro');
  await click(browser, 'Continuar a la conversación');
  assert.equal(await browser.execute(() => document.querySelector('vv-new-tree .conversation ki-prompt-input').value ?? ''), '');
});
