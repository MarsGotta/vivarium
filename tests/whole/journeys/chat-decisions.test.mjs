// The owner decision of 19 December 2026 (chat-proposes-decisions): the chat proposes a plot decision as a card that
// shows the exact entry; nothing is written to the notebook until she accepts it, and a decision she rejects is
// remembered and not offered again.
import assert from 'node:assert/strict';
import { existsSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { conversationId, lines, read, withTeam } from '../support/agent-memory.mjs';
import { sendChat } from '../support/chat.mjs';
import { iso } from '../support/resume.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { eventually } from '../support/ui.mjs';

const DECIDED = 'tidewater/notebook/decisions';
const ANSWER = 'Te dejo la decisión para que la decidas.';

/** The card as the author reads it: its heading, the exact entry it shows and its buttons. */
const shownCard = (browser) => browser.execute(() => {
  const card = document.querySelector('vv-chat-proposal');
  return card && {
    heading: card.querySelector('.vv-eyebrow')?.textContent.trim() ?? '',
    entry: card.querySelector('.entry')?.textContent ?? '',
    focusable: card.querySelector('.entry')?.getAttribute('tabindex') === '0',
    buttons: [...card.querySelectorAll('ki-button')].map((button) => button.textContent.trim()),
  };
});

/** Presses a button of the card once it can be pressed: it is off while the last answer to the card is still being kept. */
const pressInChatCard = (browser, label) => eventually(() => browser.execute((text) => {
  const button = [...document.querySelectorAll('vv-chat-proposal ki-button')].find((item) => item.textContent.trim() === text);
  if (!button) throw new Error(`no button ${text} on the card`);
  const inner = button.shadowRoot.querySelector('button');
  if (button.disabled || inner.disabled) return false;
  inner.click();
  return true;
}, label), Boolean, { message: `«${label}» ready on the card` });

/** The card the conversation keeps, as the engine wrote it. */
function keptCard(space) {
  const id = conversationId(space);
  return JSON.parse(read(space, `tidewater/.vivarium/conversations/${id}.json`)).turns.at(-1).proposals[0];
}

const decisionsWritten = (space) => (existsSync(path.join(space, DECIDED)) ? readdirSync(path.join(space, DECIDED)) : []);

test('chat-decisions-1 · the chat offers a plot decision as a card with its exact entry, written only when she accepts it', () =>
  withTeam({ review: 'chat-decision' }, async (browser, space) => {
    const before = decisionsWritten(space);
    await sendChat(browser, '¿Y si la campana del muelle ya no suena?');
    await waitForText(browser, ANSWER, 'panel');
    const shown = await eventually(() => shownCard(browser), (card) => Boolean(card?.entry), { message: 'the decision card' });
    const card = keptCard(space);
    assert.equal(card.kind, 'decision');
    assert.equal(shown.heading, 'Decisión de la trama · La campana no suena');
    assert.match(card.replacement, /^---\n[^]*la campana dio las diez[^]*\n---\n/);
    assert.ok(shown.focusable, 'a long entry can be scrolled with the keyboard');
    assert.deepEqual(shown.buttons, ['Aceptar', 'Editar', 'Rechazar']);
    assert.deepEqual(decisionsWritten(space), before, 'nothing is written while the card waits');
    await pressInChatCard(browser, 'Aceptar');
    await waitForText(browser, 'Aceptada · la decisión está en el Cuaderno', 'panel');
    const file = path.join(space, 'tidewater', card.target);
    await eventually(() => existsSync(file), Boolean, { message: 'the decision in the notebook' });
    const made = read(space, path.join('tidewater', card.target));
    // The entry is the card's text, with her acceptance marked the way a close marks it.
    assert.match(made, /\nverified: \{ by: "human:author", at: "\d{4}-\d{2}-\d{2}" \}\n/);
    assert.equal(made.replace(/\nverified: [^\n]*/, ''), card.replacement);
    assert.equal(shown.entry, made, 'the card showed the exact bytes that were written, her acceptance included');
    assert.match(read(space, 'tidewater/.vivarium/decisions.jsonl'), /"kind":"acceptChatProposal"/);
  }));

test('chat-decisions-2 · a decision she rejects with a reason is written nowhere, is remembered and is not offered again', () =>
  withTeam({ review: 'chat-decision' }, async (browser, space, claude) => {
    const before = decisionsWritten(space);
    await sendChat(browser, '¿Y si la campana del muelle ya no suena?');
    await waitForText(browser, ANSWER, 'panel');
    await eventually(() => shownCard(browser), (card) => Boolean(card?.entry), { message: 'the decision card' });
    await pressInChatCard(browser, 'Rechazar');
    const reason = 'Prefiero decidirlo en el cierre';
    await browser.execute((text) => {
      const field = document.querySelector('vv-chat-proposal ki-textarea').shadowRoot.querySelector('textarea');
      field.focus();
      field.value = text;
      field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
    }, reason);
    assert.deepEqual((await shownCard(browser)).buttons, ['Rechazar', 'Cancelar']);
    await pressInChatCard(browser, 'Rechazar');
    await waitForText(browser, 'Rechazada · ningún archivo cambió', 'panel');
    assert.deepEqual(decisionsWritten(space), before);
    const rejected = lines(space, 'tidewater/.vivarium/decisions.jsonl').find(({ kind }) => kind === 'rejectChatProposal');
    assert.equal(rejected.reason, reason);
    const [correction] = lines(space, 'tidewater/.vivarium/agent/corrections.jsonl');
    assert.deepEqual([correction.kind, correction.reason], ['chat', reason], 'her correction is kept for a later preference');
    await sendChat(browser, '¿Y si la campana del muelle ya no suena?');
    await eventually(() => (claude.saw('decisions-said') ? claude.read('decisions-said').trim().split('\n') : []),
      (said) => said.length === 2, { message: 'the second question asked for the decision again' });
    const said = claude.read('decisions-said').trim().split('\n');
    assert.match(said[0], /^staged:/);
    assert.match(said[1], /^refused: .*the author already set this decision aside/);
  }));

test('chat-decisions-3 · the reason field takes the keyboard, and what she wrote stays when the card cannot be set aside', () =>
  withTeam({ review: 'chat-decision' }, async (browser, space) => {
    await sendChat(browser, '¿Y si la campana del muelle ya no suena?');
    await waitForText(browser, ANSWER, 'panel');
    await eventually(() => shownCard(browser), (card) => Boolean(card?.entry), { message: 'the decision card' });
    await pressInChatCard(browser, 'Rechazar');
    const focused = await eventually(() => browser.execute(() => document.activeElement?.closest?.('vv-chat-proposal ki-textarea') !== null
      && document.activeElement?.tagName === 'KI-TEXTAREA'), Boolean, { message: 'the keyboard in the reason field' });
    assert.ok(focused);
    const reason = 'Prefiero decidirlo en el cierre';
    await browser.execute((text) => {
      const field = document.querySelector('vv-chat-proposal ki-textarea').shadowRoot.querySelector('textarea');
      field.value = text;
      field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
    }, reason);
    // The conversation's file is away for a moment: setting the card aside cannot be saved.
    const file = path.join(space, `tidewater/.vivarium/conversations/${conversationId(space)}.json`);
    const kept = read(space, `tidewater/.vivarium/conversations/${conversationId(space)}.json`);
    rmSync(file);
    await pressInChatCard(browser, 'Rechazar');
    await waitForText(browser, 'No se pudo guardar la decisión.', 'panel');
    const typed = await browser.execute(() => document.querySelector('vv-chat-proposal ki-textarea')?.shadowRoot.querySelector('textarea')?.value ?? null);
    assert.equal(typed, reason, 'her reason is still there');
    writeFileSync(file, kept);
    await pressInChatCard(browser, 'Rechazar');
    await waitForText(browser, 'Rechazada · ningún archivo cambió', 'panel');
    const rejected = lines(space, 'tidewater/.vivarium/decisions.jsonl').find(({ kind }) => kind === 'rejectChatProposal');
    assert.equal(rejected.reason, reason);
  }));

test('chat-decisions-4 · a decision accepted half an hour after midnight carries the day on her calendar, in the entry, the records and the log', () =>
  withTeam({ review: 'chat-decision', env: { VIVARIUM_DEBUG_NOW: iso(new Date(2026, 11, 12, 0, 30, 0)) } }, async (browser, space) => {
    await sendChat(browser, '¿Y si la campana del muelle ya no suena?');
    await waitForText(browser, ANSWER, 'panel');
    const shown = await eventually(() => shownCard(browser), (card) => Boolean(card?.entry), { message: 'the decision card' });
    const day = '2026-12-12';
    assert.match(shown.entry, new RegExp(`generated: \\{ by: ai:claude, at: ${day} \\}`));
    assert.match(shown.entry, new RegExp(`verified: \\{ by: "human:author", at: "${day}" \\}`));
    await pressInChatCard(browser, 'Aceptar');
    await waitForText(browser, 'Aceptada · la decisión está en el Cuaderno', 'panel');
    const target = path.join('tidewater', keptCard(space).target);
    await eventually(() => existsSync(path.join(space, target)), Boolean, { message: 'the decision in the notebook' });
    assert.equal(read(space, target), shown.entry, 'the card showed the exact bytes that were written');
    const accepted = lines(space, 'tidewater/.vivarium/decisions.jsonl').find(({ kind }) => kind === 'acceptChatProposal');
    assert.equal(accepted.date.slice(0, 10), day);
    assert.deepEqual(readdirSync(path.join(space, 'tidewater/.vivarium/agent/journal')), [`${day}.md`]);
  }));
