// gdd:chat-1 chat-2 chat-3 chat-4 chat-5 chat-6 chat-7
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { setTimeout as sleep } from 'node:timers/promises';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText, QUOTE, PROPOSAL } from '../support/claude-review.mjs';
import { openComments, DECISIONS } from '../support/review-comments.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { git, removeSpace } from '../support/space.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { closeWork, eventually, openWork, page } from '../support/ui.mjs';

const root = 'tidewater/roots/relationships/nora-iris.md';
const conversations = 'tidewater/.vivarium/conversations';
const rewrite = 'El recuerdo las une';

async function openChat(browser) {
  await openComments(browser);
  await page(browser, 'click', 'Chat', 'panel');
  await waitForText(browser, 'Nueva conversación', 'panel');
}

async function send(browser, text) {
  await sendChat(browser, text);
}

async function withChat(state, run) {
  const space = makeChatSpace();
  const fake = fakeClaude({ review: state });
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    await openChat(app.browser);
    await run(app.browser, space, fake);
  } catch (error) {
    if (fake.saw('error')) throw new Error(fake.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

test('chat-1, chat-2, chat-3, chat-6 · a conversation and its decisions belong to the work', async () => {
  await withChat('chat-documents', async (browser, space, fake) => {
    const original = readFileSync(`${space}/${root}`, 'utf8');
    await send(browser, '¿Cómo podría Theo descubrir el plan?');
    await waitForText(browser, 'Leyendo:', 'panel');
    await waitForText(browser, 'Claude', 'panel');
    fake.finish();
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    const story = JSON.parse(fake.read('story-chat'));
    assert.ok(story.state.tree.length > 0 && story.voice.kind && story.decisions.decisions && story.documents.outline);
    await waitForText(browser, 'Editar', 'panel');
    assert.equal(readFileSync(`${space}/${root}`, 'utf8'), original);
    const card = await browser.$('vv-chat-proposal');
    await (await card.$('ki-button[variant="secondary"]')).click();
    // The field is drawn after the click; clicking on it before it exists is the race of a busy machine.
    await eventually(() => browser.$('vv-chat-proposal textarea').isDisplayed(), Boolean, { message: 'the edit field of the proposal' });
    await (await browser.$('vv-chat-proposal textarea')).setValue(rewrite);
    await (await card.$('ki-button[variant="primary"]')).click();
    await eventually(() => readFileSync(`${space}/${root}`, 'utf8'),
      // Accepting a proposal confirms the root that day (owner decision of 2026-12-11, R6): its header says so.
      (source) => source === original.replace('La marea entre ellas', JSON.stringify(rewrite))
        .replace('\n---\n', `\nverified: { by: "human:author", at: "${/at: "(\d{4}-\d{2}-\d{2})" \}/.exec(source)?.[1]}" }\n---\n`));
    await waitForText(browser, 'Aceptada', 'panel');
    const outline = readFileSync(`${space}/tidewater/outline.md`, 'utf8');
    await eventually(async () => (await browser.$$('vv-chat-proposal')).length, (count) => count >= 2, { message: 'the second proposal card' });
    const second = (await browser.$$('vv-chat-proposal'))[1];
    await eventually(() => second.$('ki-button[variant="quaternary"]').isDisplayed(), Boolean, { message: 'the reject button of the second proposal' });
    await (await second.$('ki-button[variant="quaternary"]')).click();
    // «Rechazar» asks first for an optional reason, which a later run may learn a preference from (owner decision of
    // 19 December 2026, learn-from-every-correction); the second «Rechazar» sets the card aside.
    await eventually(() => second.$('ki-button[variant="secondary"]').isDisplayed(), Boolean, { message: 'the confirming reject button' });
    await (await second.$('ki-button[variant="secondary"]')).click();
    await waitForText(browser, 'Rechazada', 'panel');
    assert.equal(readFileSync(`${space}/tidewater/outline.md`, 'utf8'), outline);
    const decisions = readFileSync(`${space}/${DECISIONS}`, 'utf8');
    assert.match(decisions, /acceptChatProposal/);
    assert.match(decisions, /rejectChatProposal/);
    const [saved] = readdirSync(`${space}/${conversations}`);
    assert.ok(saved);
    await eventually(() => git(space, 'ls-tree', '-r', '--name-only', 'HEAD', conversations), (out) => out.includes(saved));
    fake.set('connected', 'chat-graph');
    await send(browser, '¿Qué cambió en la raíz?');
    await waitForText(browser, 'La relación ahora se llama El recuerdo las une.', 'panel');
    await closeWork(browser);
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'La relación ahora se llama El recuerdo las une.', 'panel');
  });
});

test('chat-4, chat-5, chat-7 · Ask works from the resume offer and the quoted edit survives another paragraph saving', async () => {
  await withChat('chat-prose-held', async (browser, space, fake) => {
    const file = `${space}/${PART_2}`;
    const original = readFileSync(file, 'utf8');
    await closeWork(browser);
    await openWork(browser);
    await waitForText(browser, 'Seguir en la parte (II)', 'editor');
    assert.equal(await page(browser, 'selectBetween', QUOTE, 0, QUOTE, QUOTE.length), QUOTE);
    await waitForText(browser, 'Preguntar a la IA', 'editor');
    await page(browser, 'click', 'Preguntar a la IA', 'editor');
    await waitForText(browser, QUOTE, 'panel');
    const highlight = () => browser.execute(() => document.querySelector('.ProseMirror .vv-select')?.textContent);
    await eventually(highlight, (quote) => quote === QUOTE);
    await waitForText(browser, 'En: Parte (II)', 'panel');
    await send(browser, 'Arréglalo');
    await waitForText(browser, 'Leyendo:', 'panel');
    assert.equal(await highlight(), QUOTE);
    await page(browser, 'caretInBlock', '—Me quedo.', 'end');
    await page(browser, 'insert', ' Aquí.');
    const saved = original.replace('—Me quedo.', '—Me quedo. Aquí.');
    await eventually(() => readFileSync(file, 'utf8'), (source) => source === saved);
    fake.finish();
    await waitForText(browser, 'Propuesta · Parte (II), párrafo 1', 'panel');
    const card = await browser.$('vv-chat-proposal');
    assert.equal(await (await card.$('ins')).getText(), PROPOSAL.slice(QUOTE.length));
    assert.equal(readFileSync(file, 'utf8'), saved);
    await (await card.$('ki-button[variant="secondary"]')).click();
    const rewrite = 'El muelle olía a sal y algas';
    await (await card.$('textarea')).setValue(rewrite);
    await (await card.$('ki-button[variant="primary"]')).click();
    await waitForText(browser, 'Aceptada', 'panel');
    await eventually(() => readFileSync(file, 'utf8'), (source) => source === saved.replace(QUOTE, rewrite));
  });
});

/** Asks for a change with the whole part, waits until the card is left, and writes `words` at the end of the paragraph that begins so. */
async function writesMeanwhile(browser, fake, file, paragraph, words) {
  await send(browser, 'Arréglalo');
  await eventually(() => fake.saw('left'), Boolean, { message: 'the card, before the answer ends' });
  await page(browser, 'caretInBlock', paragraph, 'end');
  await page(browser, 'insert', words);
  await eventually(() => readFileSync(file, 'utf8'), (source) => source.includes(words), { message: 'what she wrote, saved' });
  fake.finish();
  await waitForText(browser, 'La campana marca la salida.', 'panel');
}

test('chat-7 · a card reaches her though she wrote in the part while the answer was on its way', async () => {
  await withChat('chat-prose-first', async (browser, space, fake) => {
    const file = `${space}/${PART_2}`;
    await writesMeanwhile(browser, fake, file, '—Me quedo.', ' Aquí.');
    await waitForText(browser, 'Propuesta · Parte (II), párrafo 1', 'panel');
    assert.doesNotMatch(await page(browser, 'shownText', 'panel'), /No se pudo completar|El fragmento ha cambiado/);
    const card = await browser.$('vv-chat-proposal');
    await (await card.$('ki-button[variant="primary"]')).click();
    await waitForText(browser, 'Aceptada', 'panel');
    await eventually(() => readFileSync(file, 'utf8'), (source) => source.includes(PROPOSAL) && source.includes('—Me quedo. Aquí.'));
  });
});

test('chat-7 · a card on a sentence she changed meanwhile arrives and says so', async () => {
  await withChat('chat-prose-first', async (browser, space, fake) => {
    const file = `${space}/${PART_2}`;
    await send(browser, 'Arréglalo');
    await eventually(() => fake.saw('left'), Boolean, { message: 'the card, before the answer ends' });
    assert.equal(await page(browser, 'selectBetween', QUOTE, 0, QUOTE, QUOTE.length), QUOTE);
    await page(browser, 'insert', 'El puerto olía a brea');
    await eventually(() => readFileSync(file, 'utf8'), (source) => source.includes('El puerto olía a brea'));
    const hers = readFileSync(file, 'utf8');
    fake.finish();
    await waitForText(browser, 'El fragmento ha cambiado', 'panel');
    assert.doesNotMatch(await page(browser, 'shownText', 'panel'), /No se pudo completar/);
    const card = await browser.$('vv-chat-proposal');
    assert.equal(await (await card.$('ins')).getText(), PROPOSAL.slice(QUOTE.length));
    const accept = await card.$('ki-button[variant="primary"]');
    assert.equal(await browser.execute((button) => button.disabled, accept), true, 'there is nothing to accept it on');
    await (await card.$('ki-button[variant="quaternary"]')).click();
    await waitForText(browser, 'Rechazada', 'panel');
    assert.equal(readFileSync(file, 'utf8'), hers);
  });
});

/** Drags the row of a branch onto another's, as she moves it in the navigator. */
const moveRow = (browser, from, onto) => browser.execute((from, onto) => {
  const handle = document.querySelector(`[data-branch="${CSS.escape(from)}"] [draggable="true"]`);
  const row = document.querySelector(`[data-branch="${CSS.escape(onto)}"]`);
  const dataTransfer = new DataTransfer();
  const send = (el, type) => el.dispatchEvent(new DragEvent(type, {
    bubbles: true, cancelable: true, dataTransfer, clientY: row.getBoundingClientRect().top + row.offsetHeight / 2,
  }));
  send(handle, 'dragstart');
  send(row, 'dragover');
  send(row, 'drop');
  send(handle, 'dragend');
}, from, onto);

test('chat-7 · the card of a change stays under its answer when the part it is about moves', async () => {
  await withChat('chat-prose', async (browser, space) => {
    await send(browser, 'Arréglalo');
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    await waitForText(browser, 'Propuesta · Parte (II), párrafo 1', 'panel');
    const inWork = (file) => file.slice('tidewater/'.length);
    const episode = inWork(`${CHAPTER_5}/`).replace('ch-05-iris/', '');
    await moveRow(browser, inWork(PART_2), `${episode}branch.md`);
    const moved = `${space}/tidewater/${episode}part-2.md`;
    await eventually(() => existsSync(moved), Boolean, { message: 'the part moved up to the episode' });
    // Time for the window to show the part where it is now.
    await sleep(1_500);
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-chat-proposal ins'))), Boolean, { message: 'the card, after the move' });
    await (await (await browser.$('vv-chat-proposal')).$('ki-button[variant="primary"]')).click();
    await waitForText(browser, 'Aceptada', 'panel');
    await eventually(() => readFileSync(moved, 'utf8'), (source) => source.includes(PROPOSAL), { message: 'written in the part where it is' });
  });
});

test('chat-2 · accepting a card with an outside rewrite preserves the root', async () => {
  await withChat('chat-documents', async (browser, space, fake) => {
    const file = `${space}/${root}`;
    const original = readFileSync(file, 'utf8');
    await send(browser, '¿Cómo podría Theo descubrir el plan?');
    await waitForText(browser, 'Leyendo:', 'panel');
    fake.finish();
    await waitForText(browser, 'Etiqueta', 'panel');
    const [saved] = readdirSync(`${space}/${conversations}`);
    const path = `${space}/${conversations}/${saved}`;
    const conversation = JSON.parse(readFileSync(path, 'utf8'));
    conversation.turns[0].proposals[0].replacement = 'Un cambio exterior';
    writeFileSync(path, JSON.stringify(conversation));
    await (await (await browser.$('vv-chat-proposal')).$('ki-button[variant="primary"]')).click();
    await waitForText(browser, 'El documento cambió.', 'panel');
    assert.equal(readFileSync(file, 'utf8'), original);
    assert.equal(JSON.parse(readFileSync(path, 'utf8')).turns[0].proposals[0].status, 'open');
  });
});

test('chat-7 · interrupting a reply preserves the question edited outside Vivarium', async () => {
  await withChat('chat-thinking', async (browser, space, fake) => {
    await send(browser, '¿Qué vio Theo?');
    await waitForText(browser, 'Leyendo:', 'panel');
    const [saved] = readdirSync(`${space}/${conversations}`);
    const file = `${space}/${conversations}/${saved}`;
    const conversation = JSON.parse(readFileSync(file, 'utf8'));
    conversation.turns[0].question = '¿Qué vio Iris?';
    const edited = JSON.stringify(conversation);
    writeFileSync(file, edited);
    fake.finish();
    await waitForText(browser, 'Se detectaron cambios fuera de Vivarium.', 'panel');
    assert.equal(readFileSync(file, 'utf8'), edited);
  });
});

test('chat-7 · the failed turn keeps its partial text and can be retried', async () => {
  await withChat('chat-error', async (browser, _space, fake) => {
    await send(browser, '¿Qué vio Theo?');
    await waitForText(browser, 'La respuesta se cortó.', 'panel');
    await waitForText(browser, 'La campana', 'panel');
    fake.set('connected', 'chat-limit');
    await page(browser, 'click', 'Reintentar', 'panel');
    await waitForText(browser, 'Límite de uso de Claude', 'panel');
    fake.set('connected', 'chat-disconnected');
    await page(browser, 'click', 'Reintentar', 'panel');
    await waitForText(browser, 'Claude no está conectado', 'panel');
    fake.set('signedOut', 'chat-reply');
    await page(browser, 'click', 'Volver a conectar', 'panel');
    await waitForText(browser, 'Reintentar', 'panel');
    await page(browser, 'click', 'Reintentar', 'panel');
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    assert.equal(await browser.execute(() => document.querySelectorAll('vv-chat ki-message[message-role="user"]').length), 1);
  });
});
