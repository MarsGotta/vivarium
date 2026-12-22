// A form she has half filled in keeps its words: going back and forth, opening another place or another work, or a page that is read
// again never drops them, and closing the app with one half filled asks first. The guide has no «Guardar»: closing saves it.
import assert from 'node:assert/strict';
import { existsSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { clickIn, openMemory, withTeam } from '../support/agent-memory.mjs';
import { inView, seededSpace } from '../support/document-views.mjs';
import { launchApp } from '../support/app.mjs';
import { makeChatSpace } from '../support/chat.mjs';
import { answer, askToClose, CLOSE_ANYWAY, KEEP_WRITING, NOT_SAVED, pressCommand, questionShown, stillOpen, waitForQuestion, waitForWords, wordsIn, writeIn } from '../support/forms.mjs';
import { languageApp, languageSpace } from '../support/language.mjs';
import { DECISION, inNotebook, openEntry, openNotebook, pageTitle, pressWhenReady, startEntry } from '../support/notebook.mjs';
import { LEAVES } from '../support/review-comments.mjs';
import { launchAt } from '../support/resume.mjs';
import { openSection } from '../support/settings.mjs';
import { removeSpace, text } from '../support/space.mjs';
import { chooseFromSpaceMenu, closeWork, eventually, openBranch, openWork, page, waitForLibrary } from '../support/ui.mjs';
import { IDEAL, launchVoice, makeVoiceSpace, openVoice, press } from '../support/voice.mjs';
import { branchDialog, chooseFromBranchMenu, openBranchMenu, PART_1_ID, typeInDialog } from '../support/workspace-shell.mjs';

const ENTRY = 'Nora ya no cuenta barcas';
const ENTRY_TEXT = 'vv-notebook-entry .entry-form textarea[rows="3"]';
const ENTRY_NOW = 'vv-notebook-entry textarea[aria-label="Lo que vale ahora"]';
const WORDS = 'Párrafo que aún no he guardado.';
const GUIDE = 'practice/narrative-guide.md';

async function guideInText(browser) {
  await openWork(browser);
  await chooseFromSpaceMenu(browser, 'Guía de práctica');
  await page(browser, 'click', 'Crear la guía', null);
  await eventually(() => inView(browser, 'read'), (view) => view.view === 'vv-doc-guide-view', { message: 'the guide' });
  await page(browser, 'click', 'Texto', null);
  await eventually(() => inView(browser, 'read'), (view) => view.proseShown, { message: 'the text of the guide' });
  await sleep(500);
  await browser.execute(() => {
    const editor = [...document.querySelectorAll('[contenteditable="true"]')].find((el) => el.getClientRects().length && getComputedStyle(el).visibility !== 'hidden');
    editor.focus();
    const range = document.createRange();
    range.selectNodeContents(editor.lastElementChild);
    range.collapse(false);
    getSelection().removeAllRanges();
    getSelection().addRange(range);
  });
}

test('quitting right after typing in the practice guide saves the words', async () => {
  const space = seededSpace();
  const app = await launchAt(space, new Date(2026, 11, 19, 10, 0, 0));
  let quit = false;
  try {
    await guideInText(app.browser);
    for (const letter of ' Frase recién escrita.') await page(app.browser, 'insert', letter);
    await app.quit();
    quit = true;
    assert.ok(text(space, GUIDE).includes('Frase recién escrita.'), 'the guide holds what she typed before quitting');
  } finally {
    if (!quit) await app.close();
    removeSpace(space);
  }
});

test('the app stays open when the practice guide cannot be saved on quitting', async () => {
  const space = seededSpace();
  const app = await launchAt(space, new Date(2026, 11, 19, 10, 0, 0));
  try {
    const { browser } = app;
    await guideInText(browser);
    await page(browser, 'insert', ' Frase recién escrita.');
    const outside = `${text(space, GUIDE)}\nOtra línea, escrita en otro programa.\n`;
    writeFileSync(path.join(space, GUIDE), outside);
    await askToClose(browser);
    await sleep(3000);
    assert.ok(stillOpen(app), 'the app is still open');
    assert.ok(await browser.execute(() => document.body.innerText.includes('Frase recién escrita.')), 'with her words on the screen');
    assert.equal(text(space, GUIDE), outside, 'and nothing was written over the other program');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('a half-written entry of the Cuaderno is there after ⌘[ and ⌘], after another part and after the library', () => inNotebook(async ({ browser, space }) => {
  const before = text(space, DECISION);
  await openNotebook(browser);
  await openEntry(browser, ENTRY);
  await writeIn(browser, ENTRY_TEXT, WORDS);
  await pressCommand(browser, '[');
  await eventually(() => pageTitle(browser), (title) => title !== 'Decisiones', { message: 'the place before' });
  await pressCommand(browser, ']');
  await waitForWords(browser, ENTRY_TEXT, WORDS);
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranch(browser, 'Parte (II)');
  await openNotebook(browser);
  await waitForWords(browser, ENTRY_TEXT, WORDS);
  await closeWork(browser);
  await openWork(browser);
  await openNotebook(browser);
  await waitForWords(browser, ENTRY_TEXT, WORDS);
  assert.equal(text(space, DECISION), before, 'nothing was written without «Guardar»');
  await pressWhenReady(browser, 'Descartar cambios');
  await openNotebook(browser, 'Revisiones');
  await openNotebook(browser);
  await eventually(() => wordsIn(browser, ENTRY_TEXT), (value) => value !== null && !value.includes(WORDS), { message: 'the entry as its file says it, once she let her words go' });
}));

test('the Cuaderno read again after another entry leaves the fields she is writing, and saving them keeps what the file gained', () => inNotebook(async ({ browser, space }) => {
  await openNotebook(browser);
  await openEntry(browser, ENTRY);
  await writeIn(browser, ENTRY_TEXT, WORDS);
  // Another program changes a field she has not touched, and a new entry has the whole notebook read again.
  writeFileSync(path.join(space, DECISION), text(space, DECISION).replace('Nora mira el mar.', 'Nora mira el faro.'));
  await startEntry(browser);
  await eventually(() => page(browser, 'find', 'Título de la entrada', 'editor'), (hits) => hits.length > 0, { message: 'the new entry form' });
  await writeIn(browser, 'vv-notebook-new-entry input', 'El faro guarda la llave');
  await pressWhenReady(browser, 'Crear');
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-notebook-entry input')].map((field) => field.value)), (values) => values.includes('El faro guarda la llave'), { message: 'the new entry' });
  await openEntry(browser, ENTRY);
  await waitForWords(browser, ENTRY_TEXT, WORDS);
  assert.equal(await wordsIn(browser, ENTRY_NOW), 'Nora mira el faro.', 'a field she did not touch follows the file');
  await pressWhenReady(browser, 'Guardar');
  const saved = await eventually(() => text(space, DECISION), (file) => file.includes(WORDS), { message: 'the entry saved' });
  assert.ok(saved.includes('Nora mira el faro.'), 'and what the other program wrote is kept');
}));

test('a new entry half written is there when she comes back to it', () => inNotebook(async ({ browser }) => {
  await openNotebook(browser);
  await startEntry(browser);
  await eventually(() => page(browser, 'find', 'Título de la entrada', 'editor'), (hits) => hits.length > 0, { message: 'the new entry form' });
  await writeIn(browser, 'vv-notebook-new-entry input', 'El faro guarda la llave');
  await pressCommand(browser, '[');
  await eventually(() => pageTitle(browser), (title) => title !== 'Decisiones', { message: 'the place before' });
  await pressCommand(browser, ']');
  await waitForWords(browser, 'vv-notebook-new-entry input', 'El faro guarda la llave');
}));

test('closing the app with a half-written entry keeps it open on the entry and asks; it closes when she says so', () => inNotebook(async ({ app, browser, space }) => {
  const before = text(space, DECISION);
  await openNotebook(browser);
  await openEntry(browser, ENTRY);
  await writeIn(browser, ENTRY_TEXT, WORDS);
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranch(browser, 'Parte (II)');
  await askToClose(browser);
  const question = await waitForQuestion(browser);
  assert.equal(question.heading, NOT_SAVED);
  assert.equal(question.body, `Lo que has escrito en la entrada «${ENTRY}» del Cuaderno se perderá si cierras Vivarium ahora.`);
  await waitForWords(browser, ENTRY_TEXT, WORDS);
  await answer(browser, KEEP_WRITING);
  await eventually(() => questionShown(browser), (shown) => shown === null, { message: 'the question gone' });
  assert.ok(stillOpen(app), 'the app stays open');
  await waitForWords(browser, ENTRY_TEXT, WORDS);
  await askToClose(browser);
  await waitForQuestion(browser);
  await answer(browser, CLOSE_ANYWAY).catch(() => undefined);
  await eventually(() => stillOpen(app), (open) => !open, { message: 'the app closed', timeout: 15_000 });
  assert.equal(text(space, DECISION), before, 'and nothing was saved for her');
}));

test('what she writes about her voice is there when she comes back to Tu voz', async () => {
  const space = makeVoiceSpace();
  const app = await launchVoice(space);
  try {
    const { browser } = app;
    const before = text(space, IDEAL);
    await openVoice(browser);
    await press(browser, 'Editar', 1);
    await eventually(() => wordsIn(browser, 'vv-voice-ideal textarea'), (value) => value !== null, { message: 'the box of the ideal voice' });
    await writeIn(browser, 'vv-voice-ideal textarea', WORDS);
    await browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    await openVoice(browser);
    await waitForWords(browser, 'vv-voice-ideal textarea', WORDS);
    await openVoiceInWork(browser);
    await waitForWords(browser, 'vv-voice-ideal textarea', WORDS);
    assert.equal(text(space, IDEAL), before);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

/** Leaves Tu voz for a work and opens it there, in the centre, from the menu of the space. */
async function openVoiceInWork(browser) {
  await browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  await openWork(browser);
  await chooseFromSpaceMenu(browser, 'Tu voz');
}

test('what she writes about her voice is not saved over what the file has come to say, until she has read it', async () => {
  const space = makeVoiceSpace();
  const app = await launchVoice(space);
  try {
    const { browser } = app;
    await openVoice(browser);
    await press(browser, 'Editar', 1);
    await eventually(() => wordsIn(browser, 'vv-voice-ideal textarea'), (value) => value !== null, { message: 'the box of the ideal voice' });
    await writeIn(browser, 'vv-voice-ideal textarea', WORDS);
    await browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
    writeFileSync(path.join(space, IDEAL), text(space, IDEAL).replace('Quiero que los objetos digan', 'Quiero que los silencios digan'));
    await openVoice(browser);
    await waitForWords(browser, 'vv-voice-ideal textarea', WORDS);
    await press(browser, 'Guardar');
    await eventually(() => browser.execute(() => document.querySelector('vv-voice-ideal')?.innerText ?? ''), (shown) => shown.includes('Quiero que los silencios digan'), { message: 'what the file says now, before anything is written over it' });
    assert.ok(text(space, IDEAL).includes('Quiero que los silencios digan'), 'the first «Guardar» wrote nothing');
    await waitForWords(browser, 'vv-voice-ideal textarea', WORDS);
    await press(browser, 'Guardar');
    await eventually(() => text(space, IDEAL), (file) => file.includes(WORDS), { message: 'her words, once she has seen the others' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('a rule half written in Preferencias is there when she comes back', async (t) => {
  const space = languageSpace(t, 'Nora calló.\n', { extra: [['voice/index.md', '---\nokf_version: "0.3"\ntitle: Voz\ntype: Voice\n---\n']] });
  const { browser } = await languageApp(t, space);
  const open = async () => {
    await waitForLibrary(browser);
    await page(browser, 'click', 'Tu voz', 'library');
    await eventually(() => page(browser, 'shownWords', null), (words) => words.includes('Voz actual'), { message: 'Tu voz' });
    await page(browser, 'click', 'Preferencias', null);
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-preferences'))), Boolean, { message: 'Preferencias' });
  };
  await open();
  await page(browser, 'click', 'Añadir una regla', null);
  await eventually(() => wordsIn(browser, 'vv-preferences textarea'), (value) => value !== null, { message: 'the form of a rule' });
  await writeIn(browser, 'vv-preferences textarea', 'Nada de reproches fuera de lugar');
  for (const screen of ['vv-preferences', 'vv-voice']) {
    await eventually(() => browser.execute((name) => {
      const shown = document.querySelector(name);
      shown?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
      return Boolean(shown);
    }, screen), Boolean, { message: screen });
    await sleep(300);
  }
  await open();
  await waitForWords(browser, 'vv-preferences textarea', 'Nada de reproches fuera de lugar');
});

const AUTHOR_BOX = 'vv-memory-document ki-textarea';

test('a document of the team half written in the panel is there after the chat, another part and the library', () => withTeam({}, async (browser) => {
  const openPanel = async () => {
    await eventually(() => browser.execute(() => {
      const button = document.querySelector('#chat-memory');
      button?.click();
      return Boolean(button);
    }), Boolean, { message: 'the way into the memory of the team' });
  };
  await openMemory(browser);
  await browser.execute(() => [...document.querySelectorAll('vv-memory-pieces ki-button, vv-memory-overview ki-button')].find((button) => ['Editar', 'Escribir'].includes(button.textContent.trim())).click());
  await eventually(() => wordsIn(browser, AUTHOR_BOX), (value) => value !== null, { message: 'the document she writes' });
  await writeIn(browser, AUTHOR_BOX, WORDS);
  await page(browser, 'click', 'Comentarios', 'panel');
  await page(browser, 'click', 'Chat', 'panel');
  await waitForWords(browser, AUTHOR_BOX, WORDS);
  await closeWork(browser);
  await openWork(browser);
  await openBranch(browser, 'Parte (II)');
  await openPanel();
  await waitForWords(browser, AUTHOR_BOX, WORDS);
}));

const NOTE = 'vv-comment-box textarea';

test('a comment half written is there when she comes back to its part, on its fragment, and can be kept', () => withTeam({}, async (browser, space) => {
  await page(browser, 'selectBetween', 'El muelle', 0, 'a sal', 5);
  await eventually(() => page(browser, 'find', 'Comentar', 'editor'), (hits) => hits.length > 0, { message: 'Comentar on the selection' });
  await page(browser, 'click', 'Comentar', 'editor');
  await eventually(() => wordsIn(browser, NOTE), (value) => value !== null, { message: 'the box of the comment' });
  await writeIn(browser, NOTE, WORDS);
  await openBranch(browser, 'Parte (I)');
  assert.equal(await wordsIn(browser, NOTE), null, 'the box is not on another part');
  await openBranch(browser, 'Parte (II)');
  await waitForWords(browser, NOTE, WORDS);
  await clickIn(browser, 'vv-comment-box ki-button', 'Solo para mí');
  const kept = await eventually(() => (existsSync(path.join(space, LEAVES)) ? JSON.parse(text(space, LEAVES)).comments : []), (comments) => comments.length > 0, { message: 'the comment kept', timeout: 8000 });
  assert.deepEqual([kept.at(-1).rationale, kept.at(-1).quote], [WORDS, 'El muelle olía a sal']);
}));

const CHAT = 'vv-chat-composer ki-prompt-input';

test('a question half written in the chat is there when she comes back to that work', () => withTeam({}, async (browser) => {
  await writeIn(browser, CHAT, WORDS);
  await closeWork(browser);
  await openWork(browser);
  await openBranch(browser, 'Parte (II)');
  await waitForWords(browser, CHAT, WORDS);
}));

test('going back does nothing while a question stands over the window', () => withTeam({}, async (browser) => {
  await openBranch(browser, 'Parte (I)');
  await openBranchMenu(browser, PART_1_ID);
  await chooseFromBranchMenu(browser, 'rename');
  await eventually(() => branchDialog(browser), (dialog) => dialog?.kind === 'rename', { message: 'the question for the name' });
  await typeInDialog(browser, 'El faro');
  await pressCommand(browser, '[');
  await sleep(800);
  assert.equal(await wordsIn(browser, 'dialog[data-branch-dialog] ki-input'), 'El faro');
  assert.equal((await page(browser, 'editor')).title, 'Parte (I)');
}));

test('a document of the team half written in Ajustes is there when that window opens again, and closing the app asks about it', async () => {
  const space = makeChatSpace([['skills', 'skills']]);
  const app = await launchApp(space);
  const { browser } = app;
  const openIdentity = async () => {
    await openSection(browser, 'Memoria del equipo', 'Memoria del equipo');
  };
  try {
    await waitForLibrary(browser);
    await openIdentity();
    await eventually(() => browser.execute(() => {
      const row = [...document.querySelectorAll('vv-memory-pieces .piece')].find((piece) => piece.querySelector('.name').textContent.trim() === 'Identidad del equipo');
      row?.querySelector('ki-button').click();
      return Boolean(row);
    }), Boolean, { message: 'the identity of the team' });
    await eventually(() => wordsIn(browser, AUTHOR_BOX), (value) => value !== null, { message: 'the document she writes' });
    await writeIn(browser, AUTHOR_BOX, WORDS);
    await sleep(300);
    await browser.closeWindow();
    await browser.switchToWindow('main');
    await eventually(() => browser.getWindowHandles(), (handles) => !handles.includes('settings'), { message: 'Ajustes closed' });
    await openIdentity();
    await waitForWords(browser, AUTHOR_BOX, WORDS);
    await browser.switchToWindow('main');
    await askToClose(browser);
    const { body } = await waitForQuestion(browser);
    assert.equal(body, 'Lo que has escrito en «Identidad del equipo», de la memoria del equipo, se perderá si cierras Vivarium ahora.');
    await answer(browser, KEEP_WRITING);
    assert.ok(stillOpen(app));
    assert.equal(existsSync(path.join(space, '.vivarium/agent/identity.md')), false, 'nothing was saved for her');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
