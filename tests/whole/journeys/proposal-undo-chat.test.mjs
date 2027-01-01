// gdd:undo-1 undo-2 undo-3
import assert from 'node:assert/strict';
import { cpSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { enterFocus } from '../support/focus.mjs';
import { openComments } from '../support/review-comments.mjs';
import { goToSection } from '../support/settings.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { enlarge } from '../support/chat-window.mjs';
import { removeSpace } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, page } from '../support/ui.mjs';

const root = 'tidewater/roots/relationships/nora-iris.md';
const press = (browser, scope, label) => browser.execute((where, text) => [...document.querySelectorAll(`${where} ki-button`)]
  .find((button) => button.textContent.trim() === text).shadowRoot.querySelector('button').click(), scope, label);

test('undo-1, undo-2 · a chat acceptance says so, can be taken back, and the card opens again', async () => {
  const space = makeChatSpace();
  const fake = fakeClaude({ review: 'chat-documents' });
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    const { browser } = app;
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    const original = readFileSync(`${space}/${root}`, 'utf8');
    await sendChat(browser, '¿Cómo podría Theo descubrir el plan?');
    fake.finish();
    await waitForText(browser, 'Editar', 'panel');
    await press(browser, 'vv-chat-proposal', 'Aceptar');
    await waitForText(browser, 'Propuesta aplicada en');
    await waitForText(browser, 'Aceptada · la raíz cambió y el mapa se recalculó', 'panel');
    assert.notEqual(readFileSync(`${space}/${root}`, 'utf8'), original);
    await press(browser, 'vv-chat-proposal', 'Deshacer');
    await eventually(() => readFileSync(`${space}/${root}`, 'utf8'), (now) => now === original, { message: 'the root put back' });
    await waitForText(browser, 'Editar', 'panel');
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
});

/** A conversation whose proposal about a root was accepted in the panel. */
async function withAccepted(run, more = () => ({})) {
  const space = makeChatSpace();
  const fake = fakeClaude({ review: 'chat-documents' });
  let app;
  try {
    app = await launchApp(space, { env: { ...fake.env, ...more() } });
    const { browser } = app;
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Cómo podría Theo descubrir el plan?');
    fake.finish();
    await waitForText(browser, 'Editar', 'panel');
    await press(browser, 'vv-chat-proposal', 'Aceptar');
    await waitForText(browser, 'Aceptada · la raíz cambió y el mapa se recalculó', 'panel');
    await run(browser, space, fake);
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

/** «Deshacer» of the passing notice, and what the notice says now. */
const pressNotice = (browser) => browser.execute(() => document.querySelector('vv-notices ki-toast ki-button').shadowRoot.querySelector('button').click());
const notice = (browser) => browser.execute(() => document.querySelector('vv-notices ki-toast')?.textContent.replace(/\s+/g, ' ').trim() ?? '');

test('chat-notice-1 · «Deshacer» of the notice stays on offer while a reply is being written, and takes it back after', () => withAccepted(async (browser, space, fake) => {
  const accepted = readFileSync(`${space}/${root}`, 'utf8');
  fake.hold();
  await sendChat(browser, '¿Y qué hace Iris?');
  await waitForText(browser, 'Puedes seguir escribiendo mientras responde', 'panel');
  await pressNotice(browser);
  await sleep(500);
  assert.match(await notice(browser), /Propuesta aplicada en.*Deshacer$/, 'the offer is gone, with nothing undone');
  assert.equal(readFileSync(`${space}/${root}`, 'utf8'), accepted);
  fake.finish();
  await eventually(() => browser.execute(() => document.querySelector('vv-panel')?.textContent.includes('Puedes seguir escribiendo mientras responde') ?? false), (answering) => !answering, { message: 'the reply over' });
  await pressNotice(browser);
  await eventually(() => readFileSync(`${space}/${root}`, 'utf8'), (now) => now !== accepted, { message: 'the root put back' });
}));

test('chat-notice-2 · a «Deshacer» of the notice that cannot be made says so with the chat out of sight', () => withAccepted(async (browser, space) => {
  writeFileSync(`${space}/${root}`, `${readFileSync(`${space}/${root}`, 'utf8')}\nUna nota hecha fuera de Vivarium.\n`);
  await page(browser, 'click', 'Ocultar el panel (⌥⌘0)', 'titleBar');
  await pressNotice(browser);
  await eventually(() => notice(browser), (said) => said.startsWith('El documento cambió desde que aceptaste la propuesta'), { message: 'that it could not' });
}));

test('undo-3 · «Ver versiones» of an undo that could not be made shows them from the whole window too', () => withAccepted(async (browser, space) => {
  writeFileSync(`${space}/${root}`, `${readFileSync(`${space}/${root}`, 'utf8')}\nUna nota hecha fuera de Vivarium.\n`);
  await enlarge(browser);
  await press(browser, 'vv-chat-window vv-chat-proposal', 'Deshacer');
  await eventually(() => browser.execute(() => Boolean([...document.querySelectorAll('vv-chat-window vv-chat-notice ki-button')]
    .find((button) => button.textContent.trim() === 'Ver versiones'))), Boolean, { message: 'the undo that could not be made' });
  await press(browser, 'vv-chat-window vv-chat-notice', 'Ver versiones');
  await eventually(() => browser.execute(() => ({
    whole: Boolean(document.querySelector('vv-chat-window')),
    versions: Boolean(document.querySelector('vv-panel .about')?.checkVisibility()),
  })), ({ whole, versions }) => !whole && versions, { message: 'the versions beside the text' });
}));

test('undo-3 · «Ver versiones» of an undo that could not be made leaves focus mode, where the panel is not drawn', () => withAccepted(async (browser, space) => {
  writeFileSync(`${space}/${root}`, `${readFileSync(`${space}/${root}`, 'utf8')}\nUna nota hecha fuera de Vivarium.\n`);
  await enterFocus(browser);
  await browser.execute(() => document.querySelector('vv-focus-assistant .mark').click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-focus-assistant vv-chat-proposal ki-button'))), Boolean, { message: 'the card of the conversation' });
  await press(browser, 'vv-focus-assistant vv-chat-proposal', 'Deshacer');
  await eventually(() => browser.execute(() => Boolean([...document.querySelectorAll('vv-focus-assistant vv-chat-notice ki-button')]
    .find((button) => button.textContent.trim() === 'Ver versiones'))), Boolean, { message: 'the undo that could not be made' });
  await press(browser, 'vv-focus-assistant vv-chat-notice', 'Ver versiones');
  await eventually(() => browser.execute(() => ({
    focused: Boolean(document.querySelector('.workspace.focus-mode')),
    versions: Boolean(document.querySelector('vv-panel .about')?.checkVisibility()),
  })), ({ focused, versions }) => !focused && versions, { message: 'the versions beside the text' });
}));

test('settings-5 · what can be taken back belongs to the space it was accepted in: a copy of it offers no «Deshacer»', async (t) => {
  const home = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-home-')));
  t.after(() => rmSync(home, { recursive: true, force: true }));
  const copy = path.join(home, 'copy');
  const offered = (browser) => browser.execute(() => [...document.querySelectorAll('vv-panel vv-chat-proposal ki-button')].map((button) => button.textContent.trim()));
  await withAccepted(async (browser, space) => {
    assert.ok((await offered(browser)).includes('Deshacer'), 'it can be taken back where it was accepted');
    cpSync(space, copy, { recursive: true });
    await chooseFromSpaceMenu(browser, 'Ajustes');
    await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'), { message: 'the Settings window' });
    await browser.switchToWindow('settings');
    await eventually(() => page(browser, 'find', 'Espacio de autoría'), (hits) => hits.length > 0, { message: 'the sections of Settings' });
    await goToSection(browser, 'Espacio de autoría', 'Elegir otra carpeta…');
    await page(browser, 'click', 'Elegir otra carpeta…');
    await eventually(() => browser.execute(() => document.querySelector('vv-space-settings .path')?.textContent.trim()),
      (folder) => folder === '~/copy', { message: 'the other space' });
    await browser.switchToWindow('main');
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Aceptada · la raíz cambió y el mapa se recalculó', 'panel');
    assert.equal((await offered(browser)).includes('Deshacer'), false, 'the copy has nothing to take back');
  }, () => ({ HOME: home, VIVARIUM_DEBUG_PICK_FOLDER: copy, VIVARIUM_DEBUG_SPACE_SETTINGS: path.join(home, 'author-space.json') }));
});
