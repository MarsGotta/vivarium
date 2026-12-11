// gdd:undo-1 undo-2
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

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
