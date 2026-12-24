// gdd:codexai-1 codexai-3 codexai-4 codexai-6 codexai-7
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
import { openGroup, openTheFolder, press, screenText, withBringIn } from '../support/bring-in.mjs';
import { accept, authorFiles, FACT, giveToCodex, pending, publish, ROOT, SECTION, withClose } from '../support/cycle-close.mjs';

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

// codexai-6, codexai-7: she can give the close and the bring-in to Codex too (owner decision of 24 December 2026).
test('codexai-6 · a cycle is closed with Codex when she gave it the close, and nothing is written until she accepts', () => {
  let codex;
  const calls = [
    ['read_root', { root: ROOT }],
    ['propose_change', { path: ROOT, quote: SECTION, replacement: `${SECTION}\n\n${FACT}` }],
  ];
  return withClose({
    review: 'close',
    prepare: (space, claude) => {
      giveToCodex(space, 'close');
      codex = installCodex(claude, 'connected', [], { calls });
    },
  }, async ({ browser, space, claude }) => {
    await publish(browser);
    await waitForText(browser, '0 de 1 aceptadas');
    await waitForText(browser, 'Codex · listo');
    assert.ok(codex.prompt().startsWith('Close the editorial cycle'), 'Codex was asked');
    assert.equal(claude.saw('endpoint'), false, 'Claude was not');
    assert.ok(!authorFiles(space)[`tidewater/${ROOT}`].includes(FACT) && pending(space).length === 1);
    await accept(browser, 'Iris · Personaje');
    await waitForText(browser, '1 de 1 aceptadas');
    assert.ok(readFileSync(`${space}/tidewater/${ROOT}`, 'utf8').includes(FACT));
  });
});

test('codexai-7 · a folder is brought in with Codex when she gave it that, and the screen says it was the AI', () => {
  let codex;
  const quote = 'Comparten un barco desde los quince y nunca han hablado de quién lo paga.';
  const source = 'bible/09-relationships.md';
  const calls = [
    ['read_legacy_file', { path: source }],
    ['propose_group', { group: 'relationships', source, items: [{ name: 'Nora e Iris', between: ['Nora Vance', 'Iris Calloway'], label: 'la marea entre ellas', quote }] }],
  ];
  return withBringIn({
    prepare: (space, claude) => {
      giveToCodex(space, 'migration');
      codex = installCodex(claude, 'connected', [], { calls });
    },
  }, async ({ browser, claude }) => {
    await openTheFolder(browser);
    await press(browser, 'Ver el plan');
    await press(browser, 'Pedir la propuesta a la IA');
    await waitForText(browser, 'Aplicar la migración');
    assert.ok(codex.prompt().startsWith('Bring the author\'s existing folder'), 'Codex was asked');
    assert.equal(claude.saw('proposed'), false, 'Claude was not');
    await openGroup(browser, 'Relaciones');
    const shown = await screenText(browser);
    assert.match(shown, /Nora e Iris/);
    assert.match(shown, /Extraído de .*09-relationships\.md por la IA/);
  });
});
