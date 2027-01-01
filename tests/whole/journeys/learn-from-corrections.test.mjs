// The owner decision of 19 December 2026 (learn-from-every-correction): a card she rejects with a reason is kept as a
// correction; when the conversation ends, a small run reads it and the rule it proposes waits in «Por revisar», with
// its exact words, until she accepts it. Nothing interrupts her and no rule is written without her.
import assert from 'node:assert/strict';
import { existsSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import {
  AGENT, WORK_AGENT, lines, openTrayFromChat, pressInCard, read, trayCards, waitForCards, withTeam,
} from '../support/agent-memory.mjs';
import { sendChat } from '../support/chat.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { eventually } from '../support/ui.mjs';

const REASON = 'Prefiero decidirlo en el cierre';
const RULE = 'Las decisiones de la trama se toman en el cierre, no a mitad de conversación.';

async function rejectWithReason(browser, reason) {
  const press = (label) => browser.execute((text) => {
    const button = [...document.querySelectorAll('vv-chat-proposal ki-button')].find((item) => item.textContent.trim() === text);
    if (!button) throw new Error(`no button ${text} on the card`);
    button.shadowRoot.querySelector('button').click();
  }, label);
  await press('Rechazar');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-chat-proposal ki-textarea'))), Boolean, { message: 'the reason field' });
  await browser.execute((text) => {
    const field = document.querySelector('vv-chat-proposal ki-textarea').shadowRoot.querySelector('textarea');
    field.focus();
    field.value = text;
    field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  }, reason);
  await press('Rechazar');
}

/** «Nueva»: she leaves the conversation, which ends it. The button rests for an instant after the card says what she decided. */
const leaveConversation = (browser) => eventually(() => browser.execute(() => {
  const button = document.querySelector('vv-chat nav ki-button.new').shadowRoot.querySelector('button');
  if (button.disabled) return false;
  button.click();
  return true;
}), Boolean, { message: '«Nueva» at hand' });

/** Whether a run has read the correction `id` to its end. */
const usedOnce = (space, id) => lines(space, `${WORK_AGENT}/corrections.jsonl`).some(({ considered }) => considered?.includes(id));

/** How many conversations the journal says ended. */
function sessionEnds(space) {
  const folder = path.join(space, WORK_AGENT, 'journal');
  if (!existsSync(folder)) return 0;
  return readdirSync(folder).map((day) => read(space, `${WORK_AGENT}/journal/${day}`).split('· session end').length - 1)
    .reduce((sum, count) => sum + count, 0);
}

const waitingRules = (space) => {
  const file = path.join(space, AGENT, 'tray.json');
  return existsSync(file) ? JSON.parse(read(space, `${AGENT}/tray.json`)).items.filter(({ kind }) => kind === 'preference') : [];
};

test('learn-1 · a card rejected with a reason yields, once the conversation ends, a rule in the tray written only when she accepts it', () =>
  withTeam({ review: 'chat-learn' }, async (browser, space, claude) => {
    await sendChat(browser, '¿Y si la campana del muelle ya no suena?');
    await waitForText(browser, 'Te dejo la decisión para que la decidas.', 'panel');
    await rejectWithReason(browser, REASON);
    await waitForText(browser, 'Rechazada · ningún archivo cambió', 'panel');
    const [correction] = lines(space, `${WORK_AGENT}/corrections.jsonl`);
    assert.equal(correction.reason, REASON);
    assert.equal(claude.saw('rejections'), false, 'nothing runs while the conversation goes on');
    assert.deepEqual(waitingRules(space), []);
    await leaveConversation(browser);
    const [rule] = await eventually(() => waitingRules(space), (rules) => rules.length === 1, { message: 'the rule in the tray', timeout: 30000 });
    assert.equal(rule.text, RULE);
    assert.match(claude.read('rejections'), new RegExp(REASON));
    await eventually(() => usedOnce(space, correction.id), Boolean, { message: 'the correction marked as read', timeout: 30000 });
    assert.equal(existsSync(path.join(space, 'voice/preferences.md')), false, 'no rule without her');
    await openTrayFromChat(browser);
    const [card] = await waitForCards(browser, 1);
    assert.deepEqual(card.chips, ['Preferencia', 'Nuevo']);
    assert.equal(card.title, 'Una regla para tus preferencias');
    assert.deepEqual(card.blocks, [RULE, 'Registrar «La campana no suena» a mitad de conversación', REASON]);
    // While she edits the rule's words, the before and after it is written with stay in view.
    await pressInCard(browser, 0, 'Editar y aceptar');
    const [editing] = await eventually(() => trayCards(browser), (cards) => cards[0]?.buttons.includes('Aceptar con mis cambios'), { message: 'the card being edited' });
    assert.deepEqual(editing.blocks, ['Registrar «La campana no suena» a mitad de conversación', REASON]);
    await pressInCard(browser, 0, 'Cancelar');
    await pressInCard(browser, 0, 'Aceptar');
    await waitForCards(browser, 0);
    const rules = read(space, 'voice/preferences.md');
    assert.match(rules, new RegExp(`## ${RULE}\\n`));
    assert.match(rules, new RegExp(`- Después: «${REASON}»`));
    assert.deepEqual((await trayCards(browser)).length, 0);
  }));

test('learn-2 · a correction is read once: a later end of a conversation sends it to no run again', () =>
  withTeam({ review: 'chat-learn' }, async (browser, space, claude) => {
    await sendChat(browser, '¿Y si la campana del muelle ya no suena?');
    await waitForText(browser, 'Te dejo la decisión para que la decidas.', 'panel');
    await rejectWithReason(browser, REASON);
    await waitForText(browser, 'Rechazada · ningún archivo cambió', 'panel');
    // Read before she leaves: the run notes in the same file what it has read, and the file is aside while it does.
    const [correction] = lines(space, `${WORK_AGENT}/corrections.jsonl`);
    await leaveConversation(browser);
    await eventually(() => waitingRules(space), (rules) => rules.length === 1, { message: 'the rule in the tray', timeout: 30000 });
    await eventually(() => usedOnce(space, correction.id), Boolean, { message: 'the correction marked as read', timeout: 30000 });
    await sendChat(browser, '¿Qué falla en esta escena? Dame otra decisión.');
    await waitForText(browser, 'Te dejo la decisión para que la decidas.', 'panel');
    await leaveConversation(browser);
    // Its end is in the journal once the engine has decided what follows it: the second conversation taught nothing
    // new, so no run reads the first correction again.
    await eventually(() => sessionEnds(space), (count) => count === 2, { message: 'the second conversation ended' });
    assert.equal(claude.read('rejections').trim().split('\n').length, 1);
    // The engine may be saving the tray, to note she has been told of the rule: the file is aside while it does.
    const rules = await eventually(() => waitingRules(space), ({ length }) => length > 0, { message: 'the tray read' });
    assert.equal(rules.length, 1);
  }));
