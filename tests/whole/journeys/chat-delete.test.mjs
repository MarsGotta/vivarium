// The author's request of 19 December 2026: an old conversation can be deleted from «Conversaciones del árbol». Since 24 December
// she is asked first (E82, ChatVentanaEstados «Eliminar»); then it goes at once, with a calm notice and «Deshacer»; deleted for good, it stays in the versions and is gone after a restart.
import assert from 'node:assert/strict';
import { chmodSync, existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { conversationId } from '../support/agent-memory.mjs';
import { openComments } from '../support/review-comments.mjs';
import { git, removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { stayed, watch } from '../support/waits.mjs';

const listed = (browser) => browser.execute(() => [...document.querySelectorAll('vv-chat nav .name')].map((row) => row.textContent.trim()));
const notice = (browser) => browser.execute(() => document.querySelector('vv-notices ki-toast')?.textContent.replace(/\s+/g, ' ').trim() ?? '');

async function openChat(browser) {
  await openComments(browser);
  await page(browser, 'click', 'Chat', 'panel');
  await waitForText(browser, 'Nueva conversación', 'panel');
}

/**
 * «Eliminar conversación» for the conversation `id`: from its row's «⋯» when the panel is wide enough to list the
 * conversations, else from the conversation menu of the title row, which acts on the open one.
 */
async function deleteFromList(browser, id) {
  const anchor = await browser.execute((row) => {
    const button = document.getElementById(`chat-row-${row}`);
    const trigger = button?.checkVisibility() ? button : document.getElementById('chat-conversations');
    trigger.shadowRoot.querySelector('button').click();
    return trigger.id;
  }, id);
  await eventually(() => browser.execute((trigger) => {
    const menu = document.querySelector(`ki-menu[anchor="${trigger}"]`);
    const item = menu?.querySelector('ki-menu-item[value="delete"]');
    const part = item?.shadowRoot?.querySelector('[part~=item]');
    if (!menu?.open || !part) return false;
    part.click();
    return true;
  }, anchor), Boolean, { message: 'the delete item of the menu' });
}

/** The same, with «Eliminar» in the question that follows. */
async function deleteForSure(browser, id) {
  await deleteFromList(browser, id);
  await eventually(() => browser.execute(() => {
    const yes = document.querySelector('vv-conversation-removal ki-button[tone="danger"]')?.shadowRoot?.querySelector('button');
    yes?.click();
    return Boolean(yes);
  }), Boolean, { message: 'the question before it goes' });
}

test('chat-delete-1 · a conversation is deleted at once, comes back with «Deshacer», and deleted for good is gone after a restart', async () => {
  const space = makeChatSpace();
  const claude = fakeClaude({ review: 'success' });
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await openChat(app.browser);
    await sendChat(app.browser, '¿Qué falla en esta escena?');
    await waitForText(app.browser, 'La campana marca la salida.', 'panel');
    const id = await eventually(() => conversationId(space), Boolean, { message: 'the conversation kept' });
    const file = path.join(space, `tidewater/.vivarium/conversations/${id}.json`);
    const saved = readFileSync(file);
    const [title] = await listed(app.browser);
    await deleteForSure(app.browser, id);
    await eventually(() => existsSync(file), (there) => !there, { message: 'the file removed' });
    assert.deepEqual(await listed(app.browser), [], 'it leaves the list at once');
    await waitForText(app.browser, 'Nueva conversación', 'panel');
    assert.match(await eventually(() => notice(app.browser), Boolean, { message: 'the notice' }), /^Conversación eliminada\s*Deshacer$/);
    assert.equal(await app.browser.execute(() => document.querySelector('vv-notices ki-toast ki-icon')?.name), 'check', 'what was done carries a check');
    await app.browser.execute(() => document.querySelector('vv-notices ki-toast ki-button').shadowRoot.querySelector('button').click());
    await eventually(() => existsSync(file), Boolean, { message: 'the conversation back' });
    assert.deepEqual(readFileSync(file), saved, 'the same bytes come back');
    await eventually(() => listed(app.browser), (rows) => rows.includes(title), { message: 'back in the list' });
    await waitForText(app.browser, 'La campana marca la salida.', 'panel');
    await watch(app.browser, () => document.querySelector('vv-notices ki-toast')?.textContent.trim() ?? '');
    await deleteForSure(app.browser, id);
    await eventually(() => existsSync(file), (there) => !there, { message: 'deleted for good' });
    const up = await stayed(app.browser);
    assert.ok(up <= 15_000, `the notice goes by itself: it stayed ${up} ms`);
    const removed = git(space, 'log', '--diff-filter=D', '--name-only', '--format=', '--', file);
    assert.match(removed, new RegExp(`${id}\\.json`), 'the versions keep what it was');
    await app.close();
    app = await launchApp(space, { env: claude.env });
    await openChat(app.browser);
    assert.deepEqual(await listed(app.browser), [], 'gone after a restart');
    assert.equal(existsSync(file), false);
  } catch (error) {
    if (claude.saw('error')) throw new Error(claude.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
});

/** A chat space with the fake Claude in `review`, the app open on the chat. */
async function withChat(review, body) {
  const space = makeChatSpace();
  const claude = fakeClaude({ review });
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await openChat(app.browser);
    await body(app.browser, space, claude);
  } catch (error) {
    if (claude.saw('error')) throw new Error(claude.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

test('chat-delete-2 · a conversation still answering is not deleted, and the notice that says so goes when the reply ends', () =>
  withChat('chat-thinking', async (browser, space, claude) => {
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'Puedes seguir escribiendo mientras responde', 'panel');
    const id = await eventually(() => conversationId(space), Boolean, { message: 'the conversation kept' });
    await deleteFromList(browser, id);
    await waitForText(browser, 'Esta conversación aún está respondiendo. Podrás eliminarla cuando termine.', 'panel');
    assert.ok(existsSync(path.join(space, `tidewater/.vivarium/conversations/${id}.json`)));
    claude.finish();
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    await eventually(() => browser.execute(() => document.querySelector('vv-chat-notice')?.textContent.includes('aún está respondiendo') ?? false),
      (shown) => !shown, { message: 'the notice gone with the reply' });
  }));

test('chat-delete-4 · a «Deshacer» that cannot bring the conversation back says so with the chat out of sight', () =>
  withChat('success', async (browser, space) => {
    await sendChat(browser, '¿Qué falla en esta escena?');
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    const id = await eventually(() => conversationId(space), Boolean, { message: 'the conversation kept' });
    const folder = path.join(space, 'tidewater/.vivarium/conversations');
    await deleteForSure(browser, id);
    await eventually(() => notice(browser), Boolean, { message: 'the notice' });
    await page(browser, 'click', 'Ocultar el panel (⌥⌘0)', 'titleBar');
    chmodSync(folder, 0o555);
    try {
      await browser.execute(() => document.querySelector('vv-notices ki-toast ki-button').shadowRoot.querySelector('button').click());
      await eventually(() => notice(browser), (said) => said.startsWith('No se ha podido recuperar la conversación.'), { message: 'that it could not' });
    } finally {
      chmodSync(folder, 0o755);
    }
  }));

test('chat-delete-3 · deleting a conversation takes away the offer to undo an acceptance made in it', () =>
  withChat('chat-documents', async (browser, space, claude) => {
    await sendChat(browser, '¿Cómo podría Theo descubrir el plan?');
    claude.finish();
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    await browser.execute(() => {
      const card = document.querySelectorAll('vv-chat-proposal')[1];
      [...card.querySelectorAll('ki-button')].find((button) => button.textContent.trim() === 'Aceptar').shadowRoot.querySelector('button').click();
    });
    await eventually(() => notice(browser), (text) => text.startsWith('Propuesta aplicada en'), { message: 'the offer to undo it' });
    const id = conversationId(space);
    await deleteForSure(browser, id);
    await eventually(() => notice(browser), (text) => text.startsWith('Conversación eliminada'), { message: 'only the deletion is offered back' });
  }));
