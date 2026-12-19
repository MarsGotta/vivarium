// gdd:pending-1 pending-2 pending-3 pending-4 pending-5 history-1 history-2
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { confirmed, FACT, later, publish, ready, ROOT_FILE, SECTION, waitForExit, withClose } from '../support/cycle-close.mjs';
import { openRoot } from '../support/roots.mjs';
import { NORA, inRootActions } from '../support/root-actions.mjs';
import { conversation, seedProposals } from '../support/root-proposals.mjs';
import { decisionLines } from '../support/publish.mjs';
import { bytes, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const strips = (browser) => browser.execute(() => [...document.querySelectorAll('vv-root-pane .strip')].map((strip) => strip.innerText.replace(/\s+/g, ' ').trim()));
const press = (browser, label, nth) => browser.execute((label, nth) => [...document.querySelectorAll('vv-root-pane .strip')][nth]
  .querySelector('ki-button:is([variant="primary"], [variant="quaternary"])').parentElement.querySelectorAll('ki-button')[label === 'Aceptar' ? 0 : 1].click(), label, nth);

test('pending-1 and pending-4 · the root shows what the AI proposed, and the one from a part not published says it will be a draft', () => {
  let seeded;
  return inRootActions(async ({ browser }) => {
    await openRoot(browser, 'Nora Vance');
    const found = await eventually(() => strips(browser), (items) => items.length === 2, { message: 'two proposals on the card' });
    assert.match(found[0], /^Custodia el puerto Propuesta de Claude Aceptar Rechazar$/);
    assert.match(found[1], /^Guarda el puerto Propuesta de Claude · quedará como borrador Aceptar Rechazar$/);
    assert.ok(seeded.id);
  }, { prepare: (space) => { seeded = seedProposals(space); } });
});

test('pending-2, history-1 · accepting on the root is accepting in the chat: the field changes, one decision is logged, and the root says who confirmed it', () => {
  let seeded;
  return inRootActions(async ({ browser, space }) => {
    await openRoot(browser, 'Nora Vance');
    await eventually(() => strips(browser), (items) => items.length === 2);
    assert.doesNotMatch(await page(browser, 'shownText', 'editor'), /Verificada por ti/);
    await press(browser, 'Aceptar', 0);
    const source = await eventually(() => text(space, NORA), (found) => found.includes('Custodia el puerto'), { message: 'the field with the proposal' });
    assert.match(source, /^x-vivarium-role: 'Custodia el puerto' # keep this comment$/m);
    assert.match(source, /^verified: \{ by: "human:author", at: "\d{4}-\d{2}-\d{2}" \}$/m);
    await eventually(async () => {
      await browser.execute(() => document.querySelectorAll('*').forEach((el) => { if (el.scrollHeight > el.clientHeight + 4) el.scrollTop = el.scrollHeight; }));
      return page(browser, 'shownText', 'editor');
    // Fix pass S51: Historial says its days in short («Verificada por ti el 14 dic»).
    }, (shown) => /Verificada por ti el \d+ \p{L}+/u.test(shown), { message: 'the history line' });
    const saved = conversation(seeded.file);
    assert.deepEqual(saved.turns.map((turn) => turn.proposals[0].status), ['accepted', 'open']);
    const logged = decisionLines(space).map(JSON.parse);
    assert.equal(logged.filter((line) => line.proposal_id === seeded.first || line.proposalId === seeded.first).length, 1);
    await eventually(() => strips(browser), (items) => items.length === 1 && items[0].includes('Guarda el puerto'), { message: 'only the undecided one is left' });
  }, { prepare: (space) => { seeded = seedProposals(space); } });
});

test('pending-3 · rejecting on the root changes no file of the author', () => {
  let seeded;
  return inRootActions(async ({ browser, space }) => {
    await openRoot(browser, 'Nora Vance');
    await eventually(() => strips(browser), (items) => items.length === 2);
    const before = bytes(space, NORA);
    await press(browser, 'Rechazar', 0);
    await eventually(() => conversation(seeded.file).turns[0].proposals[0].status, (status) => status === 'rejected', { message: 'the card rejected' });
    assert.deepEqual(bytes(space, NORA), before);
    await eventually(() => strips(browser), (items) => items.length === 1);
  }, { prepare: (space) => { seeded = seedProposals(space); } });
});

test('history-2 · writing a field by hand does not confirm the root', () => inRootActions(async ({ browser, space }) => {
  await openRoot(browser, 'Nora Vance');
  await browser.execute(() => {
    const area = document.querySelector('vv-root-pane textarea[aria-label="Papel"]');
    area.value = 'Guardiana del puerto';
    area.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await eventually(() => text(space, NORA), (source) => source.includes('Guardiana del puerto'), { message: 'the hand edit saved' });
  assert.doesNotMatch(text(space, NORA), /verified/);
  assert.doesNotMatch(await page(browser, 'shownText', 'editor'), /Verificada por ti/);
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
  assert.match(found[0], /Aceptar Rechazar$/);
  assert.ok(found[0].includes('Iris guardó el farol.'), found[0]);
  assert.equal(text(space, ROOT_FILE), source, 'showing it writes nothing');
  await press(browser, 'Aceptar', 0);
  await eventually(() => text(space, ROOT_FILE), (now) => now.includes(FACT), { message: 'the root with the accepted text' });
  assert.equal(text(space, ROOT_FILE), confirmed(source.replace(SECTION, `${SECTION}\n\n${FACT}`), text(space, ROOT_FILE)));
  await eventually(() => strips(browser), (items) => items.length === 0, { message: 'the strip gone once decided' });
}));
