// gdd:pending-1 pending-2 pending-3 pending-4 pending-5 history-1 history-2
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { confirmed, FACT, later, publish, ready, ROOT_FILE, SECTION, waitForExit, withClose } from '../support/cycle-close.mjs';
import { editInput, openProperty, openRoot } from '../support/roots.mjs';
import { NORA, inRootActions } from '../support/root-actions.mjs';
import { conversation, seedProposals } from '../support/root-proposals.mjs';
import { decisionLines } from '../support/publish.mjs';
import { bytes, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const strips = (browser) => browser.execute(() => [...document.querySelectorAll('vv-root-pane .strip')].map((strip) => strip.innerText.replace(/\s+/g, ' ').trim()));
const press = (browser, label, nth) => browser.execute((label, nth) => [...document.querySelectorAll('vv-root-pane .strip')][nth]
  .querySelectorAll('ki-button')[label === 'Aceptar' ? 0 : 1].click(), label, nth);

test('pending-1 and pending-4 · the root shows what the AI proposed, and the one from a part not published says it will be a draft', () => {
  let seeded;
  return inRootActions(async ({ browser }) => {
    await openRoot(browser, 'Nora Vance');
    const found = await eventually(() => strips(browser), (items) => items.length === 2, { message: 'two proposals on the card' });
    assert.match(found[0], /^Custodia el puerto de [^·]+ · Claude Aceptar Descartar$/);
    assert.match(found[1], /^Guarda el puerto de [^·]+ · Claude · quedará como borrador Aceptar Descartar$/);
    assert.ok(seeded.id);
  }, { prepare: (space) => { seeded = seedProposals(space); } });
});

test('pending-2, history-1 · accepting on the root is accepting in the chat: the field changes, one decision is logged, and the root\'s file says who confirmed it', () => {
  let seeded;
  return inRootActions(async ({ browser, space }) => {
    await openRoot(browser, 'Nora Vance');
    await eventually(() => strips(browser), (items) => items.length === 2);
    await press(browser, 'Aceptar', 0);
    const source = await eventually(() => text(space, NORA), (found) => found.includes('Custodia el puerto'), { message: 'the field with the proposal' });
    assert.match(source, /^x-vivarium-role: 'Custodia el puerto' # keep this comment$/m);
    assert.match(source, /^verified: \{ by: "human:author", at: "\d{4}-\d{2}-\d{2}" \}$/m);
    // The field is written first and the conversation after it.
    await eventually(() => conversation(seeded.file).turns.map((turn) => turn.proposals[0].status), (found) => found.join() === 'accepted,open', { message: 'the card accepted in the chat' });
    const logged = decisionLines(space).map(JSON.parse);
    assert.equal(logged.filter((line) => line.proposal_id === seeded.first || line.proposalId === seeded.first).length, 1);
    await eventually(() => strips(browser), (items) => items.length === 1 && items[0].includes('Guarda el puerto'), { message: 'only the undecided one is left' });
  }, { prepare: (space) => { seeded = seedProposals(space); } });
});

test('pending-2, E16 · a proposal accepted right after typing in the root leaves the words and the field, with no question', () => inRootActions(async ({ browser, space }) => {
  await openRoot(browser, 'Nora Vance');
  await eventually(() => strips(browser), (items) => items.length === 2);
  await page(browser, 'caret', 0, 'end');
  await browser.execute(() => {
    document.execCommand('insertText', false, ' Nadie miraba.');
    document.querySelector('vv-root-pane .strip ki-button').click();
  });
  await eventually(() => text(space, NORA), (source) => source.includes('Custodia el puerto') && source.includes('Nadie miraba.'), { message: 'the field and her words' });
  await eventually(() => strips(browser), (items) => items.length === 1, { message: 'only the undecided one is left' });
  assert.equal(await browser.execute(() => document.querySelector('vv-root-pane ki-alert')), null);
}, { prepare: seedProposals }));

test('pending-3 · rejecting on the root changes no file of the author', () => {
  let seeded;
  return inRootActions(async ({ browser, space }) => {
    await openRoot(browser, 'Nora Vance');
    await eventually(() => strips(browser), (items) => items.length === 2);
    const before = bytes(space, NORA);
    await press(browser, 'Descartar', 0);
    await eventually(() => conversation(seeded.file).turns[0].proposals[0].status, (status) => status === 'rejected', { message: 'the card rejected' });
    assert.deepEqual(bytes(space, NORA), before);
    await eventually(() => strips(browser), (items) => items.length === 1);
  }, { prepare: (space) => { seeded = seedProposals(space); } });
});

test('history-2 · writing a field by hand does not confirm the root', () => inRootActions(async ({ browser, space }) => {
  await openRoot(browser, 'Nora Vance');
  // A field is a property, written in its detail (P6, E134).
  await openProperty(browser, 'Papel');
  await editInput(browser, 'vv-property-panel ki-textarea', 'Guardiana del puerto');
  await eventually(() => text(space, NORA), (source) => source.includes('Guardiana del puerto'), { message: 'the hand edit saved' });
  assert.doesNotMatch(text(space, NORA), /verified/);
}));

// pending-5: what the close of a part proposed for a root's text and the author left for later shows on the root, and accepting it there
// splices the same text the close would have.
test('pending-5 · a close proposal left for later shows on the root and accepting it there changes the root once', () => withClose({}, async ({ browser, space }) => {
  const source = text(space, ROOT_FILE);
  await publish(browser);
  await ready(browser);
  await later(browser);
  await waitForExit(browser);
  await page(browser, 'click', 'Raíces', 'navigator');
  await openRoot(browser, 'Iris');
  const found = await eventually(() => strips(browser), (items) => items.length === 1, { message: 'the close proposal on the root' });
  assert.match(found[0], / de [^·]+ · Claude.* Aceptar Descartar$/);
  assert.ok(found[0].includes('Iris guardó el farol.'), found[0]);
  assert.equal(text(space, ROOT_FILE), source, 'showing it writes nothing');
  await press(browser, 'Aceptar', 0);
  await eventually(() => text(space, ROOT_FILE), (now) => now.includes(FACT), { message: 'the root with the accepted text' });
  assert.equal(text(space, ROOT_FILE), confirmed(source.replace(SECTION, `${SECTION}\n\n${FACT}`), text(space, ROOT_FILE)));
  await eventually(() => strips(browser), (items) => items.length === 0, { message: 'the strip gone once decided' });
}));
