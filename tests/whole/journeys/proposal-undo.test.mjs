// gdd:undo-1 undo-2 undo-3 undo-4 voicepending-3
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { accept, action, later, pending, publish, reopen, ROOT_FILE, waitForExit, withClose } from '../support/cycle-close.mjs';
import { decisionLines } from '../support/publish.mjs';
import { text } from '../support/space.mjs';
import { PART_2 } from '../support/paths.mjs';
import { DECISIONS, reviewComment, seedComments } from '../support/review-comments.mjs';
import { bytes, splitBranch } from '../support/space.mjs';
import { closeWork, openWork } from '../support/ui.mjs';
import { openVoice, writeVoice, pressIn } from '../support/voice.mjs';
import { eventually } from '../support/ui.mjs';
import { setTimeout as sleep } from 'node:timers/promises';

const FACT = 'Se fija en el cordel del abrigo; lo deja estar.';
const kinds = (space) => decisionLines(space).map(JSON.parse).map(({ kind }) => kind);

test('undo-1, undo-2, undo-4 · Deshacer restores the root, logs its own entry, and a second acceptance is logged', () =>
  withClose({ review: 'close' }, async ({ browser, space }) => {
    await publish(browser);
    await waitForText(browser, '0 de 2 aceptadas');
    const original = text(space, ROOT_FILE.replace(`tidewater/`, 'tidewater/'));
    await accept(browser, FACT);
    await waitForText(browser, '1 de 2 aceptadas');
    assert.notEqual(text(space, ROOT_FILE), original);
    await action(browser, 'Deshacer', FACT);
    await eventually(() => text(space, ROOT_FILE), (now) => now === original, { message: 'the root put back' });
    await waitForText(browser, '0 de 2 aceptadas');
    assert.deepEqual(kinds(space).filter((kind) => /Close|undo/.test(kind)), ['acceptClose', 'undoProposal']);
    const [first] = pending(space).filter(({ target }) => target.endsWith('iris.md'));
    assert.match(first.id, /~2$/, 'the card is open again under the next revision of its id');
    await accept(browser, FACT);
    await waitForText(browser, '1 de 2 aceptadas');
    assert.deepEqual(kinds(space).filter((kind) => /Close|undo/.test(kind)), ['acceptClose', 'undoProposal', 'acceptClose']);
  }));

test('undo-edges · Deshacer reads the part again even while the resume offer shows, so the editor holds what the engine wrote', () =>
  withClose({ review: 'close' }, async ({ browser, space, restart }) => {
    await publish(browser);
    await waitForText(browser, '0 de 2 aceptadas');
    const resumed = await restart({ resume: true });
    await openWork(resumed);
    await eventually(() => resumed.execute(() => Boolean(document.querySelector('.vv-resuming'))), Boolean, { message: 'the resume offer' });
    // Reading the part again takes the editor off the screen for a moment and puts it back: that is what is watched.
    await resumed.execute(() => {
      window.hiddenChanges = 0;
      new MutationObserver((records) => { window.hiddenChanges += records.length; }).observe(document.querySelector('.vv-prose').parentElement, { attributes: true, attributeFilter: ['hidden'] });
    });
    await reopen(resumed);
    await waitForText(resumed, '0 de 2 aceptadas');
    await accept(resumed, FACT);
    await waitForText(resumed, '1 de 2 aceptadas');
    await action(resumed, 'Deshacer', FACT);
    await waitForText(resumed, '0 de 2 aceptadas');
    await sleep(500);
    assert.ok(await resumed.execute(() => window.hiddenChanges) > 0, 'the part was not read again after Deshacer');
    assert.ok(space);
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
