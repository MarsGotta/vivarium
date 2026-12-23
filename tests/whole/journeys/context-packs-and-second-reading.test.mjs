// gdd:packs-1, packs-2, packs-3, packs-5, packs-8, second-1 … second-9 — Every editorial run starts from the pack of its
// task, and a part is read again by another model before it is approved. (packs-4, packs-6 and packs-7 are asked of the
// engine on a real author space: crates/engine/src/engine/pack_tests.rs.)
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openPart, SETTINGS_FILE } from '../support/appearance.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { fakeClaude, PROPOSAL, QUOTE, RATIONALE, startReview, waitForText } from '../support/claude-review.mjs';
import { openDialogFromTitleBar, pressConfirm } from '../support/publish.mjs';
import { closeWords, withClose } from '../support/cycle-close.mjs';
import { PART_2 } from '../support/paths.mjs';
import { LEAVES, clickComments, makeReviewSpace, openComments } from '../support/review-comments.mjs';
import { decisions, fieldsOf, pressState } from '../support/publication.mjs';
import { installCodex, openSection, savedSettings } from '../support/settings.mjs';
import { bytes, removeSpace, text } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';
import { requestDraft } from '../support/ai-drafts.mjs';

/** An app on a space with the fake Claude (and the fake Codex when the test says so), and both cleaned up afterwards. */
async function withApp({ space = makeReviewSpace(), review = 'success', state, codex = null, settings = null }, run) {
  if (settings) {
    mkdirSync(path.dirname(path.join(space, SETTINGS_FILE)), { recursive: true });
    writeFileSync(path.join(space, SETTINGS_FILE), JSON.stringify(settings));
  }
  const claude = fakeClaude({ review, state });
  const fakeCodex = codex ? installCodex(claude, 'connected', codex) : null;
  let app;
  try {
    app = await launchApp(space, { env: claude.env });
    await run({ browser: app.browser, space, claude, codex: fakeCodex });
  } catch (error) {
    if (claude.saw('error')) throw new Error(claude.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

const readings = (space) => decisions(space).filter((line) => line.kind === 'secondReading');
const comments = (space) => JSON.parse(text(space, LEAVES)).comments;
const finding = { quote: QUOTE, label: 'oficio', rationale: RATIONALE, proposal: PROPOSAL };
const dialog = (browser, words) => waitForText(browser, words, 'dialog');

test('packs-1, packs-2, packs-3, packs-5, packs-8 · a review begins from the pack of its task, without what it may not read', () =>
  withApp({}, async ({ browser, claude }) => {
    await openComments(browser);
    await startReview(browser);
    await waitForText(browser, 'Revisión terminada');
    const { pack } = JSON.parse(claude.read('story-review'));
    assert.equal(pack.task, 'review');
    assert.equal(pack.part.id, 'branches/ep3-harvest-festival/ch-05-iris/part-2.md');
    assert.equal(pack.part.published, false);
    assert.ok(pack.decisions && pack.preferences && pack.whoKnowsWhat && pack.caps && pack.threads);
    assert.equal(pack.outline, undefined, 'a review does not plan');
    assert.equal(pack.previousPart.part.withheld, undefined, 'what is published is established fact, and a review is given it');
    assert.equal(pack.previousPart.part.draft, false);
    assert.ok(pack.previousPart.part.end.length > 0);
    for (const piece of Object.keys(pack).filter((key) => !['task', 'branch', 'scene', 'omitted', 'fullReads', 'note'].includes(key))) {
      assert.ok(pack.fullReads[piece], `${piece} names the read that gives it whole`);
    }
  }));

test('packs-8 · a conversation begins from its pack, and the part before is in it', () =>
  withApp({ space: makeChatSpace(), review: 'chat-documents' }, async ({ browser, claude }) => {
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Cómo podría Theo descubrir el plan?');
    await waitForText(browser, 'Leyendo:', 'panel');
    claude.finish();
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    const { pack } = JSON.parse(claude.read('story-chat'));
    assert.equal(pack.task, 'chat');
    assert.equal(pack.previousPart.part.withheld, undefined, 'a conversation may read the other parts');
    assert.equal(pack.previousPart.part.draft, false);
    assert.ok(pack.previousPart.part.end.length > 0);
    assert.ok(pack.episodePlan.exists && pack.whoKnowsWhat.roots);
  }));

test('packs-8 · a draft begins from the pack to write', () =>
  withApp({ space: makeChatSpace(), review: 'draft-first' }, async ({ browser, claude }) => {
    await openComments(browser);
    await requestDraft(browser);
    const { pack } = JSON.parse(claude.read('story-draft'));
    assert.equal(pack.task, 'write');
    assert.ok(pack.episodePlan.exists && pack.outline.exists && pack.previousPart.part.end.length > 0);
  }));

test('packs-8 · a cycle close begins from the pack to close, with «Dónde estamos»', () =>
  withClose({ review: 'close-hold' }, async ({ browser, claude }) => {
    await openDialogFromTitleBar(browser);
    await pressConfirm(browser);
    await closeWords(browser);
    claude.resume();
    await eventually(() => claude.saw('first-proposal'), Boolean, { message: 'the first MCP receipt' });
    const { pack } = JSON.parse(claude.read('story-close'));
    assert.equal(pack.task, 'close');
    assert.equal(pack.part.published, true);
    assert.equal(pack.whereWeAre.exists, true);
    assert.equal(pack.outline, undefined);
    claude.finish();
  }));

test('second-3, second-4 · pressing «Aprobar…» runs the reading by default, shows that it ran and leaves the text alone', () =>
  withApp({ review: 'second' }, async ({ browser, space, claude }) => {
    const original = bytes(space, PART_2);
    await openPart(browser);
    await pressState(browser, 'Aprobar…');
    await dialog(browser, 'Segunda lectura hecha con Claude: 1 comentario.');
    assert.match(claude.read('second-reading'), /^This is an independent second reading[^]*Review Vivarium branch id "[^]*\n--- BEGIN THE WORK'S MATERIAL ---\n/);
    assert.equal(comments(space).length, 1);
    assert.equal(comments(space)[0].status, 'open');
    assert.deepEqual(bytes(space, PART_2), original, 'the reading wrote nothing into the part');
    await page(browser, 'click', 'Aprobar', 'dialog');
    await eventually(() => fieldsOf(space).status, (status) => status === 'approved', { message: 'the part is approved' });
    const [reading] = readings(space);
    assert.equal(readings(space).length, 1);
    assert.deepEqual([reading.outcome, reading.reader, reading.writer, reading.comments, reading.trigger], ['ran', 'claude', null, 1, 'approve']);
  }));

test('second-1 · the other model reads what an AI wrote by itself, and the panel and the history say so', () =>
  withApp({ space: makeChatSpace(), review: 'draft-first', codex: [finding] }, async ({ browser, space, claude, codex }) => {
    await openComments(browser);
    await requestDraft(browser);
    await page(browser, 'click', 'Aceptar', 'editor');
    await eventually(() => readings(space).length, (count) => count === 1, { message: 'the history of the reading', timeout: 30_000 });
    await clickComments(browser);
    await waitForText(browser, 'Segunda lectura · Codex · 1 comentario', 'panel');
    assert.match(codex.prompt(), /^This is an independent second reading[^]*Review Vivarium branch id "[^]*\n--- BEGIN THE WORK'S MATERIAL ---\n/);
    const { pack } = JSON.parse(claude.read('codex-story-review'));
    assert.equal(pack.task, 'review');
    assert.equal(comments(space).length, 1);
    const [reading] = readings(space);
    assert.deepEqual([reading.outcome, reading.reader, reading.writer, reading.sameModel, reading.trigger], ['ran', 'codex', 'claude', false, 'draftAccepted']);
    await pressState(browser, 'Aprobar…');
    await dialog(browser, 'Segunda lectura hecha con Codex: 1 comentario.');
  }));

test('second-2 · with no other model connected, the same one reads in a new run and says it shares nothing', () =>
  withApp({ space: makeChatSpace(), review: 'draft-first' }, async ({ browser, space }) => {
    await openComments(browser);
    await requestDraft(browser);
    await page(browser, 'click', 'Aceptar', 'editor');
    await eventually(() => readings(space).length, (count) => count === 1, { message: 'the history of the reading', timeout: 30_000 });
    await clickComments(browser);
    await waitForText(browser, 'Segunda lectura · Claude · 1 comentario', 'panel');
    const [reading] = readings(space);
    assert.deepEqual([reading.reader, reading.writer, reading.sameModel], ['claude', 'claude', true]);
    await pressState(browser, 'Aprobar…');
    await dialog(browser, 'Con Claude otra vez, en una lectura nueva que no comparte nada con la escritura.');
  }));

test('second-5, second-8 · with the setting off the app only offers the reading, approving records why, and the switch is in Ajustes', () =>
  withApp({ review: 'second', settings: { secondReading: false } }, async ({ browser, space, claude }) => {
    await openPart(browser);
    await pressState(browser, 'Aprobar…');
    await dialog(browser, 'Hacer segunda lectura');
    assert.equal(claude.saw('second-reading'), false, 'nothing ran by itself');
    await page(browser, 'click', 'Aprobar', 'dialog');
    await eventually(() => fieldsOf(space).status, (status) => status === 'approved', { message: 'the part is approved' });
    const [reading] = readings(space);
    assert.deepEqual([reading.outcome, reading.reason, reading.reader], ['skipped', 'off', null]);
    assert.equal(comments_exist(space), false);
  }));

const comments_exist = (space) => {
  try {
    return comments(space).length > 0;
  } catch {
    return false;
  }
};

test('second-5 · the author can ask for the reading when the setting is off', () =>
  withApp({ review: 'second', settings: { secondReading: false } }, async ({ browser, space }) => {
    await openPart(browser);
    await pressState(browser, 'Aprobar…');
    await page(browser, 'click', 'Hacer segunda lectura', 'dialog');
    await dialog(browser, 'Segunda lectura hecha con Claude: 1 comentario.');
    assert.equal(comments(space).length, 1);
  }));

test('second-8 · the setting is a switch in «Modelos y salud» and is kept in the author space', () =>
  withApp({}, async ({ browser, space }) => {
    await waitForLibrary(browser);
    await openSection(browser, 'Modelos y salud', 'Segunda lectura antes de aprobar');
    const state = () => browser.execute(() => [...document.querySelectorAll('vv-models-settings ki-switch')]
      .find((item) => item.textContent.includes('Segunda lectura antes de aprobar')).checked);
    assert.equal(await state(), true, 'on by default');
    await browser.execute(() => [...document.querySelectorAll('vv-models-settings ki-switch')]
      .find((item) => item.textContent.includes('Segunda lectura antes de aprobar')).click());
    await eventually(() => savedSettings(space).secondReading, (value) => value === false, { message: 'the setting is kept' });
    assert.equal(await state(), false);
  }));

test('second-6 · with no model connected the popover says so, and approving goes on and records why', () =>
  withApp({ state: 'missing' }, async ({ browser, space }) => {
    await openPart(browser);
    await pressState(browser, 'Aprobar…');
    await dialog(browser, 'No hay ningún modelo conectado para la segunda lectura.');
    await page(browser, 'click', 'Aprobar', 'dialog');
    await eventually(() => fieldsOf(space).status, (status) => status === 'approved', { message: 'the part is approved' });
    const [reading] = readings(space);
    assert.deepEqual([reading.outcome, reading.reason], ['skipped', 'noModel']);
  }));

test('second-7 · the author can go on without waiting: the reading stops, the part is approved and the history says so', () =>
  withApp({ review: 'hold' }, async ({ browser, space, claude }) => {
    await openPart(browser);
    await pressState(browser, 'Aprobar…');
    await dialog(browser, 'Segunda lectura con Claude en curso…');
    await page(browser, 'click', 'Aprobar sin esperar', 'dialog');
    await eventually(() => fieldsOf(space).status, (status) => status === 'approved', { message: 'the part is approved', timeout: 30_000 });
    const [reading] = readings(space);
    assert.deepEqual([reading.outcome, reading.reason], ['skipped', 'declined']);
    assert.equal(claude.saw('finish'), false);
  }));
