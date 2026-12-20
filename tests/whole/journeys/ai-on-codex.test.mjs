// gdd:codexai-1 codexai-3 codexai-4
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { installCodex } from '../support/settings.mjs';
import { removeSpace, snapshot } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { openDraftRequest } from '../support/ai-drafts.mjs';

/** What the author wrote: every file outside Vivarium's own folder. */
const written = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium')));
const conversations = (space) => `${space}/tidewater/.vivarium/conversations`;

async function withCodexApp({ review, codex = true, run, settings }, body) {
  const space = makeChatSpace();
  const claude = fakeClaude({ review });
  const fakeCodex = codex ? installCodex(claude, 'connected', [], run) : null;
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await openComments(app.browser);
    await body(app.browser, space, claude, fakeCodex);
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

const hasButton = (browser, text) => browser.execute((label) => [...document.querySelectorAll('ki-button')]
  .some((button) => button.textContent.trim() === label), text);

test('codexai-1 · a chat turn stopped at Claude\'s limit goes on with Codex, read-only, and keeps the conversation there', () =>
  withCodexApp({ review: 'chat-limit', run: { answer: 'Codex ve la campana en la salida.' } }, async (browser, space, claude, codex) => {
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    const before = written(space);
    await sendChat(browser, '¿Qué ve Iris en la salida?');
    await waitForText(browser, 'Límite de uso de Claude', 'panel');
    await waitForText(browser, 'Puedes seguir esta conversación con Codex.', 'panel');
    assert.equal(await hasButton(browser, 'Seguir con Codex'), true);
    assert.equal(await hasButton(browser, 'Reintentar'), false, 'Codex replaces the retry');
    await page(browser, 'click', 'Seguir con Codex', 'panel');
    await waitForText(browser, 'Codex ve la campana en la salida.', 'panel');
    const saved = JSON.parse(readFileSync(`${conversations(space)}/${readdirSync(conversations(space))[0]}`, 'utf8'));
    assert.equal(saved.model, 'codex');
    assert.equal(saved.turns.length, 1, 'the same turn was answered again');
    assert.ok(codex.prompt().includes('¿Qué ve Iris en la salida?'), 'Codex was given the question');
    assert.deepEqual(written(space), before, 'nothing in the work changed');
    // The conversation stays on Codex: the next question never reaches Claude.
    claude.set('connected', 'chat-error');
    await sendChat(browser, '¿Y después?');
    await eventually(() => readFileSync(`${conversations(space)}/${readdirSync(conversations(space))[0]}`, 'utf8'),
      (text) => JSON.parse(text).turns.length === 2 && JSON.parse(text).turns[1].stage === 'done', { message: 'the second turn is answered by Codex' });
  }));

test('codexai-4 · without Codex the limit offers the retry and never Codex', () =>
  withCodexApp({ review: 'chat-limit', codex: false }, async (browser) => {
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Qué ve Iris?');
    await waitForText(browser, 'Límite de uso de Claude', 'panel');
    assert.equal(await hasButton(browser, 'Reintentar'), true);
    assert.equal(await hasButton(browser, 'Seguir con Codex'), false);
  }));

test('codexai-3 · a draft stopped at Claude\'s limit is written by Codex this time, and says so', () =>
  withCodexApp({ review: 'draft-limit', run: { draft: 'Iris dejó el farol, dijo Codex.' } }, async (browser, space, claude, codex) => {
    await openDraftRequest(browser);
    await page(browser, 'click', 'Pedir borrador', 'dialog');
    await waitForText(browser, 'Has llegado al límite de uso de Claude', 'editor');
    assert.equal(await hasButton(browser, 'Usar Codex esta vez'), true);
    assert.equal(await hasButton(browser, 'Esperar'), true);
    const before = written(space);
    await page(browser, 'click', 'Usar Codex esta vez', 'editor');
    await waitForText(browser, 'Iris dejó el farol, dijo Codex.', 'editor');
    await waitForText(browser, 'Borrador de Codex', 'editor');
    assert.ok(codex.prompt().startsWith('Draft a short passage'), 'Codex got the draft prompt');
    // agent-run-layer-4: the draft Codex writes gets the same fixed layer the chat gets, as its developer instructions.
    assert.match(codex.instructions(), /^These pages are put together by Vivarium for every turn\./);
    assert.deepEqual(written(space), before, 'the draft is not in the branch file until the author accepts it');
  }));
