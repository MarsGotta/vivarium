// gdd:field-dictation-1, field-dictation-2, field-dictation-3, field-dictation-5
// Owner decision of 2026-12-11: every control the design canvas draws belongs to the first version, so each text
// field the canvas draws with a microphone has one (scenario E34: the transcription goes to the field, to be reviewed).
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { makeChatSpace } from '../support/chat.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { MISSING, PILL, WORDS, dictationApp, dictationTrace, modelFolder, pressShortcut, serveModel } from '../support/dictation.mjs';
import { PART_2 } from '../support/paths.mjs';
import { openComments } from '../support/review-comments.mjs';
import { bytes, removeSpace, splitBranch } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

async function withChatDictation(t, { ready = true, empty = false } = {}, run) {
  const server = await serveModel();
  const model = modelFolder(server.manifest(), { ready });
  const space = makeChatSpace();
  if (empty) {
    const { bom, frontMatter } = splitBranch(bytes(space, PART_2));
    writeFileSync(path.join(space, PART_2), Buffer.concat([bom, Buffer.from(frontMatter)]));
  }
  const fake = fakeClaude({ review: 'success' });
  const app = await dictationApp(space, model, { env: fake.env });
  t.after(async () => {
    await app.close();
    fake.close();
    await server.close();
    model.remove();
    removeSpace(space);
  });
  await openComments(app.browser);
  await page(app.browser, 'click', 'Chat', 'panel');
  await waitForText(app.browser, 'Nueva conversación', 'panel');
  await run({ ...app, space });
}

const composerValue = (browser) => browser.execute(() => document.querySelector('vv-chat-composer ki-prompt-input')?.value ?? '');
const composerText = (browser) => page(browser, 'shownText', 'panel');

test('field-dictation-1 · the chat composer\'s microphone shows its own listening state and dictates into the composer', (t) =>
  withChatDictation(t, {}, async ({ browser, space }) => {
    const original = bytes(space, PART_2);
    // The caret is in the text: the composer's microphone still dictates into the composer.
    await page(browser, 'caret', -1, 'end');
    await page(browser, 'click', 'Dictar', 'panel');
    await eventually(() => composerText(browser), (shown) => /Escuchando · \d:\d\d/.test(shown) && shown.includes('Detener'), { message: 'the listening state' });
    assert.equal((await page(browser, 'find', PILL)).length, 0, 'the notice over the text is for the other fields');
    // The bars move with the level the app reports.
    const heights = async () => browser.execute(() => [...document.querySelectorAll('vv-dictate-button .bars span')].map((bar) => bar.style.height));
    await eventually(heights, (list) => list.length === 5 && new Set(list).size > 1, { message: 'bars that follow the level' });
    await page(browser, 'click', 'Detener', 'panel');
    await eventually(() => composerValue(browser), (value) => value === WORDS, { message: 'the words in the composer' });
    await eventually(() => composerText(browser), (shown) => !shown.includes('Escuchando'));
    assert.equal(await browser.execute(() => document.querySelector('vv-chat vv-chat-composer .quote, vv-chat .thread ki-message[messagerole="user"]')?.textContent ?? null), null, 'nothing was sent');
    assert.deepEqual(bytes(space, PART_2), original, 'the text of the part did not change');
  }));

test('field-dictation-2 · the microphone cannot be pressed while another dictation is going', (t) =>
  withChatDictation(t, {}, async ({ browser }) => {
    await page(browser, 'caret', -1, 'end');
    await pressShortcut(browser);
    await eventually(() => page(browser, 'find', PILL), (hits) => hits.length > 0);
    const disabled = await browser.execute(() => document.querySelector('vv-chat-composer vv-dictate-button ki-icon-button').hasAttribute('disabled'));
    assert.equal(disabled, true);
    await pressShortcut(browser);
    await eventually(() => page(browser, 'find', PILL), (hits) => hits.length === 0);
  }));

test('field-dictation-3 · the empty branch has a microphone beside «Pedir borrador» that dictates into the branch', (t) =>
  withChatDictation(t, { empty: true }, async ({ browser }) => {
    await eventually(() => page(browser, 'find', 'Pedir borrador', 'editor'), (hits) => hits.length > 0, { message: 'the empty branch card' });
    await page(browser, 'click', 'Dictar', 'editor');
    await eventually(() => page(browser, 'shownText', 'editor'), (shown) => /Escuchando · \d:\d\d/.test(shown), { message: 'the listening state in the card' });
    await page(browser, 'click', 'Detener', 'editor');
    await waitForText(browser, WORDS, 'editor');
    assert.equal(await composerValue(browser), '', 'the composer got nothing');
  }));

test('field-dictation-5 · without the model the composer\'s microphone explains it and records nothing', (t) =>
  withChatDictation(t, { ready: false }, async ({ browser, ...app }) => {
    await page(browser, 'click', 'Dictar', 'panel');
    await eventually(() => page(browser, 'shownText', 'statusBar'), (shown) => shown.includes(MISSING), { message: 'the notice' });
    assert.equal((await page(browser, 'find', 'Escuchando')).length, 0);
    assert.deepEqual(dictationTrace(app), [], 'the microphone was never opened');
  }));
