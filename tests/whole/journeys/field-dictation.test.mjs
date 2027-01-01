// gdd:field-dictation-1, field-dictation-2, field-dictation-3, field-dictation-5
// Owner decision of 2026-12-11: every control the design canvas draws belongs to the first version, so each text
// field the canvas draws with a microphone has one (scenario E34: the transcription goes to the field, to be reviewed).
// The field is the one where she began: the words never go to another one because hers has gone or she writes elsewhere by then.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { makeChatSpace } from '../support/chat.mjs';
import { clickWhole, conversation, CONVERSATIONS, pressWhole, rowAction, seenWhole } from '../support/chat-window.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { enterFocus } from '../support/focus.mjs';
import { click, treeDetails } from '../support/new-tree.mjs';
import { MISSING, PILL, PILL_OF_A_FIELD, STOP_BUTTON, WORDS, dictationApp, dictationTrace, modelFolder, pressShortcut, serveModel } from '../support/dictation.mjs';
import { answer, askToClose, KEEP_WRITING, stillOpen, waitForQuestion } from '../support/forms.mjs';
import { openNotebook } from '../support/notebook.mjs';
import { NOTES, noteText, openRowOf } from '../support/notes.mjs';
import { PART_3 } from '../support/outside-files.mjs';
import { FIXTURES, PART_2 } from '../support/paths.mjs';
import { story, KEY, press as pressOn } from '../support/discoveries.mjs';
import { showText } from '../support/document-views.mjs';
import { openComments } from '../support/review-comments.mjs';
import { NORA, openProperty, openRoot, unfoldRootTypes } from '../support/roots.mjs';
import { bytes, git, makeSpace, removeSpace, splitBranch } from '../support/space.mjs';
import { press } from '../support/text-menu.mjs';
import { chooseFromSpaceMenu, eventually, openBranch, openView, openWork, page } from '../support/ui.mjs';
import { CURRENT, IDEAL, pressIn, TRAITS, writeVoice } from '../support/voice.mjs';
import { late } from '../support/waits.mjs';

async function withChatDictation(t, { ready = true, empty = false, more = [], chat = null, prepare = () => undefined } = {}, run) {
  const server = await serveModel();
  const model = modelFolder(server.manifest(), { ready });
  const space = makeChatSpace(more);
  if (chat) {
    mkdirSync(path.join(space, CONVERSATIONS), { recursive: true });
    writeFileSync(path.join(space, CONVERSATIONS, `${chat.id}.json`), JSON.stringify(chat));
  }
  prepare(space);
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
  await waitForText(app.browser, chat?.title ?? 'Nueva conversación', 'panel');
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

const listening = (browser) => eventually(() => page(browser, 'find', PILL), (hits) => hits.length > 0, { message: 'the notice that it listens' });
const ended = (browser) => eventually(() => page(browser, 'find', 'Dictar', 'statusBar'), (hits) => hits.length > 0, { message: 'the end of the dictation' });
const prose = async (browser) => (await page(browser, 'editor')).text;
/** The words that could not be written where she began, as the notice over the text keeps them, or null. */
const unplaced = (browser) => browser.execute(() => [...document.querySelectorAll('vv-dictation-pill .said')]
  .find((said) => said.checkVisibility())?.textContent.trim() ?? null);

/** Dictates in the chat, and goes to the comments before the words come. */
async function chatGoneMeanwhile(browser) {
  await page(browser, 'caret', -1, 'end');
  await page(browser, 'click', 'Dictar', 'panel');
  await eventually(() => composerText(browser), (shown) => /Escuchando · \d:\d\d/.test(shown), { message: 'the listening state of the chat' });
  await page(browser, 'click', 'Comentarios', 'panel');
  const told = await page(browser, 'find', PILL_OF_A_FIELD);
  await page(browser, 'click', STOP_BUTTON, 'statusBar');
  await ended(browser);
  return told;
}

test('field-dictation-7 · words dictated in the chat are not written in the part when the chat has gone: they are kept to be copied', (t) =>
  withChatDictation(t, {}, async ({ browser, space }) => {
    const [before, original] = [await prose(browser), bytes(space, PART_2)];
    const told = await chatGoneMeanwhile(browser);
    assert.equal(await prose(browser), before, 'the text of the part');
    assert.equal(await unplaced(browser), WORDS, 'what she said is in sight');
    assert.equal(told.length, 1, 'with the button of the chat gone, the notice over the text says that it listens');
    // The clipboard of this Mac is left alone.
    await browser.execute(() => Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: async (text) => { window.copied = text; } } }));
    await page(browser, 'click', 'Copiar');
    await eventually(() => unplaced(browser), (words) => words === null, { message: 'the notice gone once copied' });
    assert.equal(await browser.execute(() => window.copied), WORDS);
    assert.deepEqual(bytes(space, PART_2), original);
  }));

test('field-dictation-8 · words dictated in a part are not written in the one she opens before they come', (t) =>
  withChatDictation(t, { more: [[`story-timeline/${PART_3}`, PART_3]] }, async ({ browser, space }) => {
    const originals = [PART_2, PART_3].map((part) => bytes(space, part));
    await page(browser, 'caret', -1, 'end');
    await pressShortcut(browser);
    await listening(browser);
    await openBranch(browser, 'Parte (III)');
    const before = await prose(browser);
    await page(browser, 'caret', -1, 'end');
    const told = await page(browser, 'find', 'Dictando en la parte (III)');
    await pressShortcut(browser);
    await ended(browser);
    assert.equal(await prose(browser), before, 'the text of the other part');
    assert.equal(await unplaced(browser), WORDS);
    assert.equal(told.length, 0, 'the notice does not promise them to the other part');
    await page(browser, 'click', 'Descartar');
    await eventually(() => unplaced(browser), (words) => words === null, { message: 'the words let go' });
    assert.deepEqual([PART_2, PART_3].map((part) => bytes(space, part)), originals);
  }));

test('field-dictation-9 · the words go where she began though she writes in another field by then, and that one keeps the keyboard', (t) =>
  withChatDictation(t, {}, async ({ browser }) => {
    const before = await prose(browser);
    await browser.execute(() => document.querySelector('vv-chat-composer ki-prompt-input').shadowRoot.querySelector('textarea').focus());
    await pressShortcut(browser);
    await eventually(() => page(browser, 'find', PILL_OF_A_FIELD), (hits) => hits.length > 0, { message: 'the notice that it listens, which does not say that they go to the part' });
    await page(browser, 'caret', -1, 'end');
    await pressShortcut(browser);
    await ended(browser);
    assert.equal(await prose(browser), before, 'the text she has the caret in now');
    assert.equal(await composerValue(browser), WORDS, 'the field where she began');
    assert.equal((await page(browser, 'editor')).focused, true, 'the keys still go to the text');
  }));

test('field-dictation-10 · a part that takes no text says so before she speaks, not after', (t) =>
  withChatDictation(t, {}, async ({ browser, ...app }) => {
    await openBranch(browser, 'Parte (I)');
    await pressShortcut(browser);
    await eventually(() => page(browser, 'shownText', 'statusBar'), (shown) => shown.includes('Haz clic en el campo donde quieres dictar.'), { message: 'the notice' });
    assert.deepEqual(dictationTrace(app), [], 'the microphone was never opened');
  }));

test('field-dictation-11 · closing the app asks about words that could not be written', (t) =>
  withChatDictation(t, {}, async ({ browser, ...app }) => {
    await chatGoneMeanwhile(browser);
    await askToClose(browser);
    const question = await waitForQuestion(browser);
    assert.equal(question.body, 'Lo que has escrito en un dictado que no has copiado se perderá si cierras Vivarium ahora.');
    await answer(browser, KEEP_WRITING);
    assert.ok(stillOpen(app));
    assert.equal(await unplaced(browser), WORDS);
  }));

test('field-dictation-12 · the microphone of an empty branch dictates into the branch, though she was writing in the chat', (t) =>
  withChatDictation(t, { empty: true }, async ({ browser }) => {
    await eventually(() => page(browser, 'find', 'Pedir borrador', 'editor'), (hits) => hits.length > 0, { message: 'the empty branch card' });
    await browser.execute(() => document.querySelector('vv-chat-composer ki-prompt-input').shadowRoot.querySelector('textarea').focus());
    await page(browser, 'click', 'Dictar', 'editor');
    await eventually(() => page(browser, 'shownText', 'editor'), (shown) => /Escuchando · \d:\d\d/.test(shown), { message: 'the listening state in the card' });
    await page(browser, 'click', 'Detener', 'editor');
    await ended(browser);
    assert.equal(await composerValue(browser), '', 'the chat');
    assert.ok((await prose(browser)).includes(WORDS), 'the branch');
  }));

test('field-dictation-13 · the microphone of the chat at the whole window dictates into the chat, though the last field she used has gone', (t) => {
  const name = 'La noche del faro';
  const chat = conversation('aaaaaaaa-0000-4000-8000-000000000002', name, 3, [['¿Quién enciende la luz?', 'La enciende Theo.']]);
  return withChatDictation(t, { chat }, async ({ browser, space }) => {
    const original = bytes(space, PART_2);
    await pressWhole(browser);
    await seenWhole(browser, ({ list }) => list?.includes(name), 'the list of conversations');
    await rowAction(browser, name, 'Cambiar el nombre');
    await seenWhole(browser, ({ list }) => list.includes(`[${name}]`), 'the name as a field');
    await press(browser, { key: 'Escape' });
    await seenWhole(browser, ({ list }) => list.includes(name), 'the name as it was');
    await clickWhole(browser, 'Dictar');
    await clickWhole(browser, 'Detener');
    await seenWhole(browser, ({ draft }) => draft === WORDS, 'the words in the chat');
    assert.deepEqual(bytes(space, PART_2), original, 'the text of the part, behind it');
  });
});

test('field-dictation-6 · pressing again while the microphone is still opening stops the dictation, instead of being ignored', (t) =>
  withChatDictation(t, {}, async ({ browser }) => {
    // The news that it listens comes late, as with a microphone that takes its time to open.
    await late(browser, 'dictation', 3000);
    await page(browser, 'click', 'Dictar', 'panel');
    await pressShortcut(browser);
    // Past the moment the news arrives: a press that was ignored leaves it listening from then on.
    await sleep(5000);
    await eventually(() => composerText(browser), (shown) => !/Detener|Escuchando/.test(shown), { message: 'the dictation over', timeout: 6000 });
  }));

test('field-dictation-14 · words dictated in the box of one conversation are not written in that of another: the box is one for all', (t) => {
  const chat = conversation('aaaaaaaa-0000-4000-8000-000000000003', 'La noche del faro', 3, [['¿Quién enciende la luz?', 'La enciende Theo.']]);
  return withChatDictation(t, { chat }, async ({ browser }) => {
    await page(browser, 'click', 'Dictar', 'panel');
    await eventually(() => composerText(browser), (shown) => /Escuchando · \d:\d\d/.test(shown), { message: 'the listening state of the chat' });
    await browser.execute(() => document.querySelector('vv-panel #chat-conversations').click());
    await eventually(() => browser.execute(() => {
      const menu = document.querySelector('vv-panel vv-conversation-pick ki-menu');
      const fresh = menu?.open ? menu.querySelector('ki-menu-item[value="new"]')?.shadowRoot.querySelector('[part~=item]') : null;
      fresh?.click();
      return Boolean(fresh);
    }), Boolean, { message: 'a new conversation under the name' });
    await eventually(() => composerText(browser), (shown) => !shown.includes('La enciende Theo.'), { message: 'a new conversation' });
    await page(browser, 'click', 'Detener', 'panel');
    await ended(browser);
    assert.equal(await composerValue(browser), '', 'the box of the new conversation');
    assert.equal(await unplaced(browser), WORDS, 'what she said is in sight');
  });
});

test('field-dictation-15 · in focus mode, which has no status bar, what the dictation has to say is told all the same', (t) =>
  withChatDictation(t, { ready: false }, async ({ browser }) => {
    await enterFocus(browser);
    await pressShortcut(browser);
    await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-notices ki-toast')]
      .filter((toast) => toast.checkVisibility() && toast.getBoundingClientRect().height > 0).map((toast) => toast.textContent).join()),
    (said) => said.includes(MISSING), { message: 'the notice drawn in focus mode' });
  }));

test('field-dictation-16 · pressed while the dictation of another window is going, it says it cannot, instead of waiting for ever', (t) =>
  withChatDictation(t, {}, async ({ browser }) => {
    const tell = (command) => browser.execute((command) => window.__TAURI_INTERNALS__.invoke(command), command);
    // What another window asks for: this one knows nothing of that dictation.
    await tell('dictation_start');
    await page(browser, 'caret', -1, 'end');
    await pressShortcut(browser);
    await eventually(() => page(browser, 'shownText', 'statusBar'), (shown) => shown.includes('No se ha podido dictar.'), { message: 'the notice' });
    await tell('dictation_stop');
  }));

const fileIn = (space, name, content) => {
  mkdirSync(path.dirname(path.join(space, name)), { recursive: true });
  writeFileSync(path.join(space, name), content);
};

/** Puts the caret at the end of a paragraph of the prose field `selector` finds, as a click there does. */
async function caretAtEndOf(browser, selector, paragraph = 0) {
  await eventually(() => browser.execute((selector, at) => {
    const field = document.querySelector(selector);
    const line = field?.querySelectorAll('p')[at];
    if (!line) return false;
    field.focus();
    const range = document.createRange();
    range.selectNodeContents(line);
    range.collapse(false);
    getSelection().removeAllRanges();
    getSelection().addRange(range);
    return true;
  }, selector, paragraph), Boolean, { message: `the caret in ${selector}` });
  // ProseMirror puts its own selection back a moment after a focus: a click comes after that.
  await sleep(200);
}

const paragraphs = (browser, selector) => browser.execute((selector) => [...document.querySelectorAll(`${selector} p`)].map((line) => line.textContent), selector);
/** Goes to the chat box, opening the panel when the page she is on keeps it folded. */
async function toTheChat(browser) {
  await browser.execute(() => document.querySelector('vv-title-bar .panel-toggle')?.click());
  await eventually(() => browser.execute(() => {
    const box = document.querySelector('vv-chat-composer ki-prompt-input')?.shadowRoot?.querySelector('textarea');
    box?.focus();
    return Boolean(box?.checkVisibility());
  }), Boolean, { message: 'the chat box' });
}

const NOTE_FIELD = 'vv-note-view vv-note-text .ProseMirror';

test('field-dictation-17 · words dictated in a note go where her caret was in it, though she writes in the chat by then', (t) =>
  withChatDictation(t, { prepare: (space) => fileIn(space, `${NOTES}/nota.md`, '---\ntype: Note\nx-vivarium-date: 2026-12-01\n---\n\nNora escribe: «\n\nEl faro sigue apagado.\n') }, async ({ browser, space }) => {
    await openNotebook(browser, 'Notas');
    await openRowOf(browser, 'Nora escribe: «');
    await caretAtEndOf(browser, NOTE_FIELD);
    await pressShortcut(browser);
    await eventually(() => page(browser, 'find', PILL_OF_A_FIELD), (hits) => hits.length > 0, { message: 'the notice that it listens' });
    await toTheChat(browser);
    await pressShortcut(browser);
    const written = [`Nora escribe: «${WORDS}`, 'El faro sigue apagado.'];
    await eventually(() => paragraphs(browser, NOTE_FIELD), (lines) => lines.join('|') === written.join('|'), { message: 'the words at the caret' });
    await eventually(() => noteText(space, 'nota.md'), (text) => text.endsWith(`\n\n${written.join('\n\n')}\n`), { message: 'and in the file' });
    assert.equal(await composerValue(browser), '', 'the chat');
  }));

test('field-dictation-18 · words dictated after leaving the text of a root go where her caret was in it', (t) =>
  withChatDictation(t, {}, async ({ browser, space }) => {
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'the roots' });
    await unfoldRootTypes(browser);
    await openRoot(browser, 'Nora Vance');
    await caretAtEndOf(browser, '.root-prose .ProseMirror');
    // A press on words that take no text, before the shortcut: the selection leaves the text of the root.
    await browser.execute(() => {
      document.activeElement.blur();
      getSelection().selectAllChildren(document.querySelector('vv-status-bar'));
    });
    await sleep(200);
    await pressShortcut(browser);
    await eventually(() => page(browser, 'find', PILL_OF_A_FIELD), (hits) => hits.length > 0, { message: 'the notice that it listens' });
    await toTheChat(browser);
    await pressShortcut(browser);
    await eventually(() => paragraphs(browser, '.root-prose .ProseMirror'),
      (lines) => lines[0] === `No. Nora guardó la llave. ${WORDS}` && lines.at(-1) === 'Miró el agua.', { message: 'the words at the caret' });
    await eventually(() => bytes(space, NORA).toString(), (text) => text.includes(`No. Nora guardó la llave. ${WORDS}\n\n* * *\n\nMiró el agua.`), { message: 'and in the file' });
  }));

/** Starts to dictate where the caret is. */
async function dictating(browser) {
  await pressShortcut(browser);
  await eventually(() => page(browser, 'find', PILL_OF_A_FIELD), (hits) => hits.length > 0, { message: 'the notice that it listens' });
}

/** Ends the dictation, and the words are in the notice, to be copied: they were for something that is no longer in the field. */
async function keptAside(browser) {
  await pressShortcut(browser);
  await eventually(() => unplaced(browser), (words) => words === WORDS, { message: 'what she said, kept in sight' });
}

test('field-dictation-19 · words dictated in a trait of her voice are not written in the trait she chooses before they come', (t) =>
  withChatDictation(t, { prepare: (space) => writeVoice(space) }, async ({ browser, space }) => {
    const before = bytes(space, CURRENT);
    await chooseFromSpaceMenu(browser, 'Tu voz');
    await pressIn(browser, 'Editar la voz actual');
    await caretAtEndOf(browser, 'vv-voice-trait vv-voice-field [aria-label="Cómo es"]');
    await dictating(browser);
    await browser.execute(() => document.querySelectorAll('vv-voice .vz-li.trait')[1].click());
    await eventually(() => browser.execute(() => document.querySelector('vv-voice-trait .name')?.value), (name) => name === TRAITS[1], { message: 'the second trait' });
    await keptAside(browser);
    // Past the pause that saves a field of the voice.
    await sleep(1500);
    assert.deepEqual(bytes(space, CURRENT), before);
  }));

test('field-dictation-20 · words dictated in the practice guide are not written in its log, which stands in the same place', (t) => {
  const files = { 'practice/narrative-guide.md': '# Guía de práctica\n\nEscribir cada día.\n', 'practice/practice-log.md': '# Registro de práctica\n\nEl lunes, nada.\n' };
  const written = (space) => Object.keys(files).map((name) => bytes(space, name).toString());
  return withChatDictation(t, { prepare: (space) => Object.entries(files).forEach(([name, content]) => fileIn(space, name, content)) }, async ({ browser, space }) => {
    await chooseFromSpaceMenu(browser, 'Guía de práctica');
    await showText(browser);
    await caretAtEndOf(browser, 'vv-practice .ProseMirror');
    await dictating(browser);
    await page(browser, 'click', 'Abrir la bitácora de práctica');
    await eventually(() => paragraphs(browser, 'vv-practice .ProseMirror'), (lines) => lines.includes('El lunes, nada.'), { message: 'the log' });
    await keptAside(browser);
    await sleep(1500);
    assert.deepEqual(written(space), Object.values(files));
  });
});

test('field-dictation-21 · words dictated in the line of a root are not written in the root she opens before they come', (t) =>
  withChatDictation(t, {}, async ({ browser, space }) => {
    const iris = 'tidewater/roots/characters/iris-calloway.md';
    const originals = [NORA, iris].map((name) => bytes(space, name));
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'the roots' });
    await unfoldRootTypes(browser);
    await openRoot(browser, 'Nora Vance');
    await eventually(() => browser.execute(() => {
      const box = document.querySelector('vv-root-line ki-textarea')?.shadowRoot?.querySelector('textarea');
      box?.focus();
      return Boolean(box);
    }), Boolean, { message: 'the line of the root' });
    await dictating(browser);
    await openRoot(browser, 'Iris Calloway');
    await keptAside(browser);
    await sleep(1500);
    assert.deepEqual([NORA, iris].map((name) => bytes(space, name)), originals);
  }));

test('field-dictation-22 · words dictated in a comment being drafted are not written in one she begins on other words', (t) =>
  withChatDictation(t, {}, async ({ browser }) => {
    const draft = 'textarea[aria-label="Comentario tuyo"]';
    const commentOn = async (words) => {
      await page(browser, 'selectBetween', words, 0, words, words.length);
      await eventually(() => page(browser, 'find', 'Comentar', 'editor'), (hits) => hits.length > 0, { message: 'Comentar on the selection' });
      await page(browser, 'click', 'Comentar', 'editor');
      await eventually(() => browser.execute((selector) => Boolean(document.querySelector(selector)), draft), Boolean, { message: 'the box of the comment' });
    };
    await commentOn('Durante un rato');
    await browser.execute((selector) => document.querySelector(selector).focus(), draft);
    await dictating(browser);
    await commentOn('El muelle olía');
    await keptAside(browser);
    assert.equal(await browser.execute((selector) => document.querySelector(selector).value, draft), '');
  }));

/** Puts the caret at the end of the box `selector` names, the one a Kimen field keeps inside included. */
const caretInBox = (browser, selector) => eventually(() => browser.execute((selector) => {
  const host = document.querySelector(selector);
  const box = host?.shadowRoot?.querySelector('textarea, input') ?? host;
  box?.focus();
  box?.setSelectionRange(box.value.length, box.value.length);
  return Boolean(box);
}, selector), Boolean, { message: `the caret in ${selector}` });

const boxWords = (browser, selector) => browser.execute((selector) => document.querySelector(selector)?.value ?? null, selector);

test('field-dictation-23 · words dictated in a property of a root are not written in the property she chooses before they come', (t) => {
  const property = (name, value) => `  - name: ${name}\n    holds: text\n    values:\n      - value: ${value}\n`;
  const theo = 'tidewater/roots/characters/theo.md';
  const source = `---\ntype: Character\ntitle: Theo Marlow\nx-vivarium-properties:\n${property('Barca', 'Una chalupa azul')}${property('Oficio', 'Farero')}---\n`;
  return withChatDictation(t, { prepare: (space) => fileIn(space, theo, source) }, async ({ browser, space }) => {
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'the roots' });
    await unfoldRootTypes(browser);
    await openRoot(browser, 'Theo Marlow');
    await openProperty(browser, 'Barca');
    await caretInBox(browser, 'vv-property-panel vv-value-card ki-textarea');
    await dictating(browser);
    await openProperty(browser, 'Oficio');
    await keptAside(browser);
    await sleep(1500);
    assert.equal(bytes(space, theo).toString(), source);
  });
});

test('field-dictation-24 · words dictated about one scene are not written in the one whose card she opens before they come', (t) => {
  const scenes = readFileSync(path.join(FIXTURES, 'scene-story/part-2-scenes.md'));
  const part = (space) => Buffer.concat([splitBranch(bytes(space, PART_2)).bom, Buffer.from(splitBranch(bytes(space, PART_2)).frontMatter), scenes]);
  return withChatDictation(t, { prepare: (space) => writeFileSync(path.join(space, PART_2), part(space)) }, async ({ browser, space }) => {
    const before = bytes(space, PART_2);
    const tab = (nth) => eventually(() => browser.execute((nth) => {
      const found = document.querySelectorAll('.vv-scene-break .vv-scene-tab')[nth];
      found?.click();
      return Boolean(found);
    }, nth), Boolean, { message: `the tab of the scene ${nth + 1}` });
    const when = 'vv-scene-popover ki-input';
    await tab(0);
    await caretInBox(browser, when);
    await dictating(browser);
    await tab(1);
    await eventually(() => boxWords(browser, when), (value) => value === '2026-11-16 08:00', { message: 'the card of the other scene' });
    await keptAside(browser);
    assert.equal(await boxWords(browser, when), '2026-11-16 08:00');
    assert.deepEqual(bytes(space, PART_2), before);
  });
});

test('field-dictation-25 · words dictated in one of her rules are not written in the rule she edits before they come', (t) => {
  const rules = '---\ntype: Preferences\n---\n\n# Preferencias\n\n## Frases cortas\n- Id: p1\n\n## Sin adjetivos\n- Id: p2\n';
  return withChatDictation(t, { prepare: (space) => fileIn(space, 'voice/preferences.md', rules) }, async ({ browser, space }) => {
    await chooseFromSpaceMenu(browser, 'Tu voz');
    await page(browser, 'click', 'Preferencias', null);
    const edit = (nth) => eventually(() => browser.execute((nth) => {
      const found = document.querySelectorAll('vv-preferences vv-rule-card')[nth]?.querySelector('ki-button');
      found?.click();
      return Boolean(found);
    }, nth), Boolean, { message: `the rule ${nth + 1} to edit` });
    const rule = 'vv-preferences .form textarea';
    await edit(0);
    await caretInBox(browser, rule);
    await dictating(browser);
    await edit(1);
    await eventually(() => boxWords(browser, rule), (value) => value === 'Sin adjetivos', { message: 'the second rule in the form' });
    await keptAside(browser);
    assert.equal(await boxWords(browser, rule), 'Sin adjetivos');
    assert.equal(bytes(space, 'voice/preferences.md').toString(), rules);
  });
});

test('field-dictation-26 · words dictated in the new tree, saved before they come, are on the screen to be copied with no work open', async (t) => {
  const server = await serveModel();
  const model = modelFolder(server.manifest(), { ready: true });
  const space = makeSpace();
  const fake = fakeClaude({ review: 'new-tree' });
  const app = await dictationApp(space, model, { env: fake.env });
  t.after(async () => {
    await app.close();
    fake.close();
    await server.close();
    model.remove();
    removeSpace(space);
  });
  const { browser } = app;
  await treeDetails(browser, 'Pan de casa');
  await click(browser, 'Continuar a la conversación');
  await click(browser, 'Dictar');
  await eventually(() => page(browser, 'shownText', null), (shown) => /Escuchando · \d:\d\d/.test(shown), { message: 'the listening state of the new tree' });
  await click(browser, 'Guardar y seguir luego');
  await eventually(() => browser.execute(() => !document.querySelector('.wizard')), Boolean, { message: 'the library' });
  // The microphone is still open in the library, where it can be closed.
  await click(browser, 'Detener');
  await eventually(() => unplaced(browser), (words) => words === WORDS, { message: 'what she said, in sight' });
  assert.equal((await page(browser, 'find', 'Copiar')).length, 1);
});

const NOTE_OF_A_PASSAGE = 'vv-voice-ideal input.note';

/** Puts the keys in a field of a form, as a click in it does, and counts the `change` it tells from then on. */
const intoField = (browser, selector, at = 0) => eventually(() => browser.execute((selector, at) => {
  const found = document.querySelectorAll(selector)[at];
  const field = found?.shadowRoot?.querySelector('textarea, input') ?? found;
  if (!field) return false;
  found.told ??= 0;
  found.addEventListener('change', () => { found.told += 1; });
  field.focus();
  return true;
}, selector, at), Boolean, { message: `the keys in ${selector}` });

/** What a press on words that take no text does to the field that has the keys. */
const leave = (browser) => browser.execute(() => {
  let field = document.activeElement;
  while (field.shadowRoot?.activeElement) field = field.shadowRoot.activeElement;
  field.blur();
});

const toldBy = (browser, selector) => browser.execute((selector) => document.querySelector(selector).told, selector);
const fieldValue = (browser, selector) => browser.execute((selector) => document.querySelector(selector).value, selector);

async function openIdealVoice(browser) {
  await chooseFromSpaceMenu(browser, 'Tu voz');
  await pressIn(browser, 'Editar la voz actual');
  await pressIn(browser, 'Voz ideal', 'vv-voice nav');
}

test('field-dictation-27 · words dictated in a field that saves when it is left are saved when she leaves it, and only then', (t) =>
  withChatDictation(t, { prepare: (space) => writeVoice(space) }, async ({ browser, space }) => {
    await openIdealVoice(browser);
    await intoField(browser, NOTE_OF_A_PASSAGE);
    await dictating(browser);
    await pressShortcut(browser);
    await eventually(() => fieldValue(browser, NOTE_OF_A_PASSAGE), (value) => value === WORDS, { message: 'the words in the note' });
    assert.equal(await toldBy(browser, NOTE_OF_A_PASSAGE), 0, 'nothing is told while she is in the field');
    await leave(browser);
    await eventually(() => bytes(space, IDEAL).toString(), (text) => text.includes(WORDS), { message: 'the note in its file' });
    await intoField(browser, NOTE_OF_A_PASSAGE);
    await leave(browser);
    assert.equal(await toldBy(browser, NOTE_OF_A_PASSAGE), 1, 'told once, and not again when it is left with nothing changed');
  }));

test('field-dictation-28 · words dictated in a field she is no longer writing in are saved as they arrive, and the other keeps the keys', (t) =>
  withChatDictation(t, { prepare: (space) => writeVoice(space) }, async ({ browser, space }) => {
    await openIdealVoice(browser);
    await intoField(browser, NOTE_OF_A_PASSAGE);
    await dictating(browser);
    await intoField(browser, NOTE_OF_A_PASSAGE, 1);
    await pressShortcut(browser);
    await eventually(() => bytes(space, IDEAL).toString(), (text) => text.includes(WORDS), { message: 'the note in its file' });
    assert.equal(await browser.execute((selector) => document.activeElement === document.querySelectorAll(selector)[1], NOTE_OF_A_PASSAGE), true);
  }));

test('field-dictation-29 · words dictated in a Kimen text box are saved when she leaves it: what a character believes meanwhile', (t) =>
  withChatDictation(t, {
    prepare: (space) => {
      story(space);
      git(space, 'add', '-A');
      git(space, 'commit', '-q', '-m', 'Story');
    },
  }, async ({ browser, space }) => {
    const believes = 'vv-who-knows aside ki-textarea';
    await openView(browser, 'Descubrimientos');
    await pressOn(browser, 'vv-who-knows [data-group="undecided"] button.row', 'La llave');
    await intoField(browser, believes);
    await dictating(browser);
    await pressShortcut(browser);
    await eventually(() => fieldValue(browser, believes), (value) => value === WORDS, { message: 'the words in the box' });
    await leave(browser);
    await eventually(() => bytes(space, KEY).toString(), (text) => text.includes(WORDS), { message: 'kept in the root' });
  }));
