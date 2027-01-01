// What she types over something the app offers her (a proposal, a comment to answer, a draft to ask for, a scene, a new root or a new tree)
// waits for her as any form does: it is there when she comes back to that place of that work, and it never goes to another one.
import assert from 'node:assert/strict';
import { existsSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { clickIn, openMemory, openTrayFromChat, pressInCard, put, read, trayCards, typeInCard, waitForCards, withTeam } from '../support/agent-memory.mjs';
import { openDraftRequest, withDrafts } from '../support/ai-drafts.mjs';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { sendChat } from '../support/chat.mjs';
import { fakeClaude, QUOTE, waitForText } from '../support/claude-review.mjs';
import { action, later, publish, ready, reopen, waitForExit, withClose } from '../support/cycle-close.mjs';
import { answer, askToClose, KEEP_WRITING, questionShown, stillOpen, waitForQuestion, waitForWords, wordsIn, writeIn } from '../support/forms.mjs';
import { authorSession, click, existingSpace, treeDetails, typeIn, welcome } from '../support/new-tree.mjs';
import { openNotebook } from '../support/notebook.mjs';
import { PART_2 } from '../support/paths.mjs';
import { askForChanges, changeCount, inDecisions, openDecision, pressChange } from '../support/plot-decisions.mjs';
import { makeReviewSpace, openComments, reviewComment, seedComments } from '../support/review-comments.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { choosePlace, openRoot } from '../support/roots.mjs';
import { bytes, makeSpace, removeSpace, splitBranch, text } from '../support/space.mjs';
import { closeWork, eventually, openBranch, openWork, page } from '../support/ui.mjs';

const WORDS = 'Palabras que aún no he guardado.';

test('an answer to a comment half written is there when she comes back to its part', async () => {
  const space = makeReviewSpace();
  const fake = fakeClaude({ review: 'discuss' });
  seedComments(space, [reviewComment(splitBranch(bytes(space, PART_2)).body, QUOTE, { proposal: 'El muelle olía a salitre' })]);
  const app = await launchApp(space, { env: fake.env });
  const reply = 'textarea[aria-label="Responder"]';
  try {
    const { browser } = app;
    await openComments(browser);
    await waitForText(browser, 'Responder', 'panel');
    await page(browser, 'click', 'Responder', 'panel');
    await eventually(() => wordsIn(browser, reply), (value) => value !== null, { message: 'the box of the answer' });
    await writeIn(browser, reply, WORDS);
    await openBranch(browser, 'Parte (I)');
    await eventually(() => wordsIn(browser, reply), (value) => value === null, { message: 'the box gone with its part' });
    await openBranch(browser, 'Parte (II)');
    await waitForWords(browser, reply, WORDS);
    await page(browser, 'click', 'Cancelar', 'panel');
    await openBranch(browser, 'Parte (I)');
    await openBranch(browser, 'Parte (II)');
    await waitForText(browser, 'Responder', 'panel');
    assert.equal(await wordsIn(browser, reply), null, 'cancelled, it is not kept');
  } finally {
    await app.close();
    fake.close();
    removeSpace(space);
  }
});

test('a proposal of «Por revisar» she is editing keeps her words when she decides another one and when she goes to the chat', () =>
  withTeam({ review: 'chat-prepare', seed: (space) => put(space, 'AGENTS.md', '# Cómo trabajo\n\nPregunta antes de corregir.\n') }, async (browser) => {
    const box = 'vv-tray-card ki-textarea';
    await openMemory(browser);
    await clickIn(browser, 'vv-memory-team ki-button', 'Preparar el equipo');
    await eventually(() => browser.execute(() => document.querySelector('vv-memory-team')?.textContent ?? ''), (shown) => shown.includes('Nada cambia hasta que las aceptes.'), { message: 'the finished line' });
    await browser.execute(() => document.querySelector('#memory-tray-open').click());
    await waitForCards(browser, 2);
    await pressInCard(browser, 1, 'Editar y aceptar');
    await typeInCard(browser, 1, WORDS);
    await pressInCard(browser, 0, 'Rechazar');
    await waitForCards(browser, 1);
    await waitForWords(browser, box, WORDS);
    await clickIn(browser, 'vv-memory-panel ki-button', 'Volver a la memoria');
    await clickIn(browser, 'vv-memory-panel ki-button', 'Volver al chat');
    await openTrayFromChat(browser);
    await waitForWords(browser, box, WORDS);
    await pressInCard(browser, 0, 'Cancelar');
    await eventually(() => trayCards(browser), ([card]) => card.buttons.includes('Editar y aceptar'), { message: 'the card as it was proposed' });
  }));

test('the reason to turn down a card of the chat is there after another panel and another work', () =>
  withTeam({ review: 'chat-decision' }, async (browser) => {
    const reason = 'vv-chat-proposal ki-textarea';
    await sendChat(browser, '¿Y si la campana del muelle ya no suena?');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-chat-proposal ki-button'))), Boolean, { message: 'the card' });
    await clickIn(browser, 'vv-chat-proposal ki-button', 'Rechazar');
    await eventually(() => wordsIn(browser, reason), (value) => value !== null, { message: 'the reason' });
    await writeIn(browser, reason, WORDS);
    await page(browser, 'click', 'Comentarios', 'panel');
    await page(browser, 'click', 'Chat', 'panel');
    await waitForWords(browser, reason, WORDS);
    await closeWork(browser);
    await openWork(browser);
    await openBranch(browser, 'Parte (II)');
    await waitForWords(browser, reason, WORDS);
  }));

test('a card of changes of the chat she is editing keeps her words after another panel', () =>
  withTeam({ review: 'chat-changes' }, async (browser) => {
    const field = 'vv-chat-changes textarea';
    await sendChat(browser, 'Apunta lo de Nora.');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-chat-changes ki-button'))), Boolean, { message: 'the card' });
    await clickIn(browser, 'vv-chat-changes ki-button', 'Editar');
    await eventually(() => wordsIn(browser, field), (value) => value !== null, { message: 'the field' });
    await writeIn(browser, field, WORDS);
    await page(browser, 'click', 'Comentarios', 'panel');
    await page(browser, 'click', 'Chat', 'panel');
    await waitForWords(browser, field, WORDS);
  }));

test('a proposal of the close she is editing is there when she opens the close again, and closing the app takes her back to it', () =>
  withClose({}, async ({ app, browser }) => {
    const box = 'vv-cycle-close ki-textarea';
    await publish(browser);
    await ready(browser);
    await action(browser, 'Editar', 'Iris · Personaje');
    await eventually(() => wordsIn(browser, box), (value) => value !== null, { message: 'the text of the proposal' });
    await writeIn(browser, box, WORDS);
    await later(browser);
    await waitForExit(browser);
    await reopen(browser);
    await waitForWords(browser, box, WORDS);
    await later(browser);
    await waitForExit(browser);
    await askToClose(browser);
    const { body } = await waitForQuestion(browser);
    assert.equal(body, 'Lo que has escrito en el cierre del ciclo se perderá si cierras Vivarium ahora.');
    await waitForWords(browser, box, WORDS);
    await answer(browser, KEEP_WRITING);
    assert.ok(stillOpen(app));
  }));

test('a change a decision asks for, half edited, is there when she comes back to the decision', () => inDecisions(async ({ browser }) => {
  const box = 'vv-decision-change ki-textarea';
  await openDecision(browser);
  await askForChanges(browser);
  await eventually(() => changeCount(browser), (count) => count === 4, { message: 'four proposed changes', timeout: 30_000 });
  await pressChange(browser, 'Editar', 'Nora esperaba sola, sin decir nada.');
  await eventually(() => wordsIn(browser, box), (value) => value !== null, { message: 'the text of the change' });
  await writeIn(browser, box, WORDS);
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranch(browser, 'Parte (II)');
  await openNotebook(browser);
  await waitForWords(browser, box, WORDS);
}));

test('what she asks of a draft is there when the request closes under her, and «Cancelar» lets it go', () => withDrafts(async (browser, space) => {
  const box = 'ki-dialog ki-textarea';
  await openDraftRequest(browser);
  const before = await wordsIn(browser, box);
  await writeIn(browser, box, WORDS);
  writeFileSync(path.join(space, PART_2), `${text(space, PART_2).trimEnd()}\n\nUna línea de otro programa.\n`);
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('Una línea de otro programa.'), { message: 'the part as the other program left it' });
  await sleep(300);
  await openDraftRequest(browser);
  await waitForWords(browser, box, WORDS);
  await page(browser, 'click', 'Cancelar', 'dialog');
  await openDraftRequest(browser);
  assert.equal(await wordsIn(browser, box), before);
}));

test('what she says about a scene is there when she opens it again, and Escape lets it go', async () => {
  const space = makeSpace();
  const file = path.join(space, PART_2);
  const original = text(space, PART_2);
  const front = original.slice(0, original.indexOf('\n---', 4) + 5);
  writeFileSync(file, `${front}\nEl muelle olía a sal.\n\n* * *\n<!-- scene: bbb222\nplace: El muelle\n-->\n\nCuando la campana dio las diez, Iris se volvió por fin.\n`);
  const written = text(space, PART_2);
  const app = await launchApp(space);
  const when = 'vv-scene-popover ki-input';
  const openScene = async (browser) => {
    await eventually(() => browser.execute(() => {
      document.querySelector('.vv-scene-break .vv-scene-tab')?.click();
      return Boolean(document.querySelector('vv-scene-popover form'));
    }), Boolean, { message: 'the data of the scene' });
  };
  try {
    const { browser } = app;
    await openPart(browser);
    await openScene(browser);
    await writeIn(browser, when, WORDS);
    await browser.execute(() => document.querySelector('.vv-prose p').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true })));
    await eventually(() => browser.execute(() => document.querySelector('vv-scene-popover form') === null), Boolean, { message: 'the popover closed' });
    await openBranch(browser, 'Parte (I)');
    await openBranch(browser, 'Parte (II)');
    await openScene(browser);
    await waitForWords(browser, when, WORDS);
    await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    await openScene(browser);
    assert.equal(await wordsIn(browser, when), '');
    assert.equal(text(space, PART_2), written);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('a new root half filled in is there after another root and another work, and Escape lets it go', () => inRootActions(async ({ browser }) => {
  const name = 'input[aria-label="Nombre de la raíz"]';
  const where = 'vv-root-pane textarea[aria-label="Dónde está"]';
  await choosePlace(browser);
  await writeIn(browser, name, 'Casa de Iris');
  await eventually(() => page(browser, 'isDisabled', 'Pedir a la IA que la rellene', 'editor'), (disabled) => disabled === false, { message: 'the button once a name is typed' });
  await page(browser, 'click', 'Pedir a la IA que la rellene', 'editor');
  await eventually(() => wordsIn(browser, where), Boolean, { message: 'the proposal' });
  await writeIn(browser, where, WORDS);
  await openRoot(browser, 'Theo');
  await choosePlace(browser);
  await waitForWords(browser, name, 'Casa de Iris');
  await waitForWords(browser, where, WORDS);
  await browser.execute((css) => document.querySelector(css).dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })), name);
  await page(browser, 'click', 'Raíces', 'navigator');
  await choosePlace(browser);
  assert.equal(await wordsIn(browser, name), '');
}, { claude: { review: 'fill-root' } }));

test('closing the app leaves the conversation of a new tree for later, and asks about a message she has not sent', async () => {
  const folder = makeSpace({ from: 'plain-notes', gitRepo: false });
  const session = authorSession('connected');
  const message = 'vv-new-tree .conversation ki-prompt-input';
  let app;
  try {
    app = await session.launch(folder);
    await welcome(app.browser, true);
    await existingSpace(app.browser);
    await waitForText(app.browser, 'Aún no hay árboles');
    await treeDetails(app.browser);
    await click(app.browser, 'Continuar a la conversación');
    await typeIn(app.browser, message, WORDS);
    await askToClose(app.browser);
    const { body } = await waitForQuestion(app.browser);
    assert.equal(body, 'Lo que has escrito en un árbol nuevo se perderá si cierras Vivarium ahora.');
    await answer(app.browser, KEEP_WRITING);
    await eventually(() => questionShown(app.browser), (shown) => shown === null, { message: 'the question gone' });
    await waitForWords(app.browser, message, WORDS);
    await typeIn(app.browser, message, '');
    await app.quit();
    app = await session.launch(folder);
    await waitForText(app.browser, 'Retomar la conversación');
  } finally {
    await app?.close();
    session.close();
    removeSpace(folder);
  }
});

test('a document of the team half written in a work is not shown in another one, nor saved there', () => withTeam({ additions: [['space-additions/orillas', 'orillas']] }, async (browser, space) => {
  const box = 'vv-memory-document ki-textarea';
  await openMemory(browser);
  await browser.execute(() => [...document.querySelectorAll('vv-memory-pieces .piece')]
    .find((row) => row.querySelector('.name').textContent.trim() === 'Sobre esta obra').querySelector('ki-button').click());
  await eventually(() => wordsIn(browser, box), (value) => value !== null, { message: 'the document she writes' });
  await writeIn(browser, box, WORDS);
  await closeWork(browser);
  await openWork(browser, 'Orillas');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-memory-panel, vv-chat-composer'))), Boolean, { message: 'the panel of the other work' });
  await sleep(500);
  assert.equal(await wordsIn(browser, box), null, 'the other work does not show it');
  await closeWork(browser);
  await openWork(browser);
  await openBranch(browser, 'Parte (II)');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('#chat-memory'))), Boolean, { message: 'the chat of its work' });
  await browser.execute(() => document.querySelector('#chat-memory').click());
  await waitForWords(browser, box, WORDS);
  await clickIn(browser, 'vv-memory-document ki-button', 'Guardar');
  await eventually(() => existsSync(path.join(space, 'tidewater/.vivarium/agent/work.md')), Boolean, { message: 'the document of its work' });
  assert.ok(read(space, 'tidewater/.vivarium/agent/work.md').includes(WORDS));
  assert.equal(existsSync(path.join(space, 'orillas/.vivarium/agent/work.md')), false);
}));
