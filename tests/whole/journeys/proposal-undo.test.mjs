// gdd:undo-1 undo-2 undo-3 undo-4 voicepending-3
import assert from 'node:assert/strict';
import { existsSync, writeFileSync } from 'node:fs';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { accept, action, later, pending, publish, reopen, ROOT_FILE, waitForExit, withClose } from '../support/cycle-close.mjs';
import { decisionLines } from '../support/publish.mjs';
import { text } from '../support/space.mjs';
import { PART_2 } from '../support/paths.mjs';
import { DECISIONS, reviewComment, seedComments } from '../support/review-comments.mjs';
import { bytes, splitBranch } from '../support/space.mjs';
import { closeWork, openWork, page } from '../support/ui.mjs';
import { chooseFromRootMenu } from '../support/root-actions.mjs';
import { openVoice, writeVoice, pressIn } from '../support/voice.mjs';
import { eventually } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const FACT = 'Se fija en el cordel del abrigo; lo deja estar.';
const kinds = (space) => decisionLines(space).map(JSON.parse).map(({ kind }) => kind);

/** Presses «Aceptar» until it is taken: the screen lets a press go while it still reads again what «Deshacer» put back. */
const acceptOnceFree = (browser) => eventually(async () => {
  await browser.execute((card) => {
    const proposal = [...document.querySelectorAll('vv-cycle-close .vv-prop')].find((item) => item.textContent.includes(card));
    [...(proposal?.querySelectorAll('ki-button') ?? [])].find((button) => button.textContent.trim() === 'Aceptar')?.shadowRoot.querySelector('button').click();
  }, FACT);
  return page(browser, 'shownWords');
}, (shown) => shown.some((words) => words.includes('1 de 2 aceptadas')), { message: 'the second acceptance' });

test('undo-1, undo-2, undo-4 · Deshacer restores the root, logs its own entry, and a second acceptance is logged', () =>
  withClose({ review: 'close' }, async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, '0 de 2 aceptadas');
    const original = text(space, ROOT_FILE.replace(`tidewater/`, 'tidewater/'));
    await accept(browser, FACT);
    await waitForText(browser, '1 de 2 aceptadas');
    assert.notEqual(text(space, ROOT_FILE), original);
    // The screen is still busy for a while after the file is back: what it reads again is made slow, as on a loaded computer.
    await slow(browser, 'open_branch', 1_500);
    await action(browser, 'Deshacer', FACT);
    await eventually(() => text(space, ROOT_FILE), (now) => now === original, { message: 'the root put back' });
    await waitForText(browser, '0 de 2 aceptadas');
    assert.deepEqual(kinds(space).filter((kind) => /Close|undo/.test(kind)), ['acceptClose', 'undoProposal']);
    const [first] = pending(space).filter(({ target }) => target.endsWith('iris.md'));
    assert.match(first.id, /~2$/, 'the card is open again under the next revision of its id');
    await acceptOnceFree(browser);
    assert.deepEqual(kinds(space).filter((kind) => /Close|undo/.test(kind)), ['acceptClose', 'undoProposal', 'acceptClose']);
  }));

test('undo-edges · Deshacer reads the part again even while the resume offer shows, so the editor holds what the engine wrote', () =>
  withClose({ review: 'close' }, async ({ browser, restart }) => {
    await publish(browser);
    await waitForText(browser, '0 de 2 aceptadas');
    const resumed = await restart({ resume: true });
    await openWork(resumed);
    await eventually(() => resumed.execute(() => Boolean(document.querySelector('.vv-resuming'))), Boolean, { message: 'the resume offer' });
    await reopen(resumed);
    await waitForText(resumed, '0 de 2 aceptadas');
    await accept(resumed, FACT);
    await waitForText(resumed, '1 de 2 aceptadas');
    // The part keeps its place on screen while it is read again, so what is watched is that it is asked for.
    await slow(resumed, 'open_branch', 1_000);
    await action(resumed, 'Deshacer', FACT);
    await eventually(() => answersHeld(resumed), (held) => held > 0, { message: 'the part asked for again after Deshacer' });
  }));

test('undo-3 · a file that changed since is left alone, and the message is calm', () =>
  withClose({ review: 'close' }, async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, '0 de 2 aceptadas');
    await accept(browser, FACT);
    await waitForText(browser, '1 de 2 aceptadas');
    const accepted = text(space, ROOT_FILE);
    writeFileSync(`${space}/${ROOT_FILE}`, `${accepted}\nUna nota hecha fuera de Vivarium.\n`);
    const edited = text(space, ROOT_FILE);
    await action(browser, 'Deshacer', FACT);
    await waitForText(browser, 'El texto cambió desde que aceptaste la propuesta; no se ha deshecho nada.');
    assert.equal(text(space, ROOT_FILE), edited);
    assert.ok(!kinds(space).includes('undoProposal'));
  }));

test('voicepending-3 · the alert counts the author\'s decisions on voice comments of the chapter', () => withClose({
  review: 'close-voice',
  prepare: (space) => {
    writeVoice(space, { polish: false });
    const { body } = splitBranch(bytes(space, PART_2));
    const quote = 'las manos hundidas';
    const comments = ['accepted', 'accepted', 'rejected'].map((status) => reviewComment(body, quote, { label: 'voz', status, proposal: null }));
    seedComments(space, comments);
    const branch = PART_2.slice('tidewater/'.length);
    const lines = comments.map(({ id, status }) => JSON.stringify({
      date: '2026-12-08', branch, kind: status === 'accepted' ? 'acceptComment' : 'rejectComment', commentId: id, quote,
    }));
    writeFileSync(`${space}/${DECISIONS}`, `${lines.join('\n')}\n`);
  },
}, async ({ browser }) => {
  await publish(browser);
  await waitForText(browser, 'Cortas la explicación después del gesto.');
  await later(browser);
  await waitForExit(browser);
  await closeWork(browser);
  await openVoice(browser);
  // P14, board VozPropuesta: why it is proposed is said on the proposal's own page.
  await pressIn(browser, 'Ver la propuesta');
  await waitForText(browser, '2 de 3 veces en el capítulo 5');
}));

test('a root the close wrote is deleted from the list without being refused', () =>
  withClose({ review: 'close' }, async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, '0 de 2 aceptadas');
    await accept(browser, FACT);
    await waitForText(browser, '1 de 2 aceptadas');
    await later(browser);
    await waitForExit(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await chooseFromRootMenu(browser, 'Iris', 'Eliminar…');
    await eventually(() => page(browser, 'find', 'Eliminar', 'dialog'), (hits) => hits.length > 0, { message: 'the question' });
    await page(browser, 'click', 'Eliminar', 'dialog');
    await eventually(() => existsSync(`${space}/${ROOT_FILE}`), (there) => !there, { message: 'the root deleted at the first try', timeout: 10_000 });
  }));
