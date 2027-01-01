// E99 to E104: the notes of the notebook are written where they are read, a conversation is kept as one of them with who
// speaks, and nothing she writes is lost when it cannot be saved.
import assert from 'node:assert/strict';
import { chmodSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { SEVERAL, clickWhole, enlarge, rowAction, waitForPanelChat, withConversations } from '../support/chat-window.mjs';
import { inNotebook } from '../support/notebook.mjs';
import { answer, askToClose, KEEP_WRITING, waitForQuestion } from '../support/forms.mjs';
import { NOTES, caretInNote, noteFiles, noteMarkup, noteText, notesNow, openNotes, openRowOf, press, seen, writeNote } from '../support/notes.mjs';
import { git } from '../support/space.mjs';
import { closeWork, eventually, openWork, page } from '../support/ui.mjs';
import { card } from '../support/add-to-root.mjs';

const note = (space, name, body, front = 'x-vivarium-date: 2026-12-01\n') => {
  mkdirSync(path.join(space, NOTES), { recursive: true });
  writeFileSync(path.join(space, NOTES, name), `---\ntype: Note\n${front}---\n\n${body}`);
};

test('notes-1 · E99 · a note written with no title is saved by itself and listed by its first sentence, and one left empty leaves no file', () =>
  inNotebook(async ({ browser, space }) => {
    await openNotes(browser);
    await seen(browser, ({ text }) => text.includes('Todavía no hay notas.') || text.includes('Ideas sueltas. Aquí no se decide nada.'), 'the empty page');
    await press(browser, 'Escribe una nota…');
    await seen(browser, ({ head, title }) => head === 'Nota nueva' && title === '', 'the note with nothing in it');
    assert.deepEqual(noteFiles(space), []);
    await caretInNote(browser);
    await writeNote(browser, 'La campana suena dos veces. Nadie la oye.');
    const files = await eventually(() => noteFiles(space), (names) => names.length === 1, { message: 'the file of the note' });
    await eventually(() => noteText(space, files[0]), (text) => text.endsWith('La campana suena dos veces. Nadie la oye.\n'), { message: 'its words' });
    assert.doesNotMatch(noteText(space, files[0]), /^title:/m);
    const shown = await seen(browser, ({ head, rows }) => head === 'Hoy · Guardado' && rows.length === 1, 'saved and listed');
    assert.equal(shown.open, 'La campana suena dos veces');
    assert.equal(shown.title, '');
    // Another one, left with nothing: it is not written.
    await press(browser, 'Escribe una nota…');
    await seen(browser, ({ head }) => head === 'Nota nueva', 'a second new note');
    await openRowOf(browser, 'La campana suena dos veces');
    assert.equal(noteFiles(space).length, 1);
  }));

test('notes-2 · E100 · ## and a space make a heading and «Negrita» makes bold, with no sign on screen, and so it is when the note is opened again', () =>
  inNotebook(async ({ browser, space }) => {
    note(space, 'faro.md', 'El faro de la barca.\n');
    note(space, 'otra.md', 'Otra cosa.\n', 'x-vivarium-date: 2026-11-01\n');
    await openNotes(browser);
    await openRowOf(browser, 'El faro de la barca');
    assert.equal(noteText(space, 'faro.md'), '---\ntype: Note\nx-vivarium-date: 2026-12-01\n---\n\nEl faro de la barca.\n', 'opening writes nothing');
    await caretInNote(browser);
    await browser.keys(['Enter']);
    await writeNote(browser, '## La marea');
    await eventually(() => noteMarkup(browser), (html) => /<h2[^>]*>La marea<\/h2>/.test(html), { message: 'the heading' });
    await page(browser, 'selectWord', 0, 'faro');
    await eventually(() => browser.execute(() => document.querySelector('vv-selection-bar')?.innerText.replace(/\s+/g, ' ').trim() ?? ''), (words) => words.includes('Añadir a una raíz'), { message: 'the bar of the selection' });
    await browser.execute(() => document.querySelector('vv-selection-bar ki-icon-button, vv-selection-bar [aria-label="Negrita"]').click());
    await eventually(() => noteText(space, 'faro.md'), (text) => text.includes('**faro**') && text.includes('## La marea'), { message: 'both in the file' });
    await openRowOf(browser, 'Otra cosa');
    await openRowOf(browser, 'El faro de la barca');
    const markup = await eventually(() => noteMarkup(browser), (html) => html.includes('<strong>faro</strong>'), { message: 'bold on opening again' });
    assert.match(markup, /<h2[^>]*>La marea<\/h2>/);
    const shown = await notesNow(browser);
    assert.doesNotMatch(shown.body, /[#*]/);
  }));

const TALK = 'La noche del faro';
const conversationNote = async (browser, space) => {
  await enlarge(browser);
  await rowAction(browser, TALK, 'Guardar como nota en el Cuaderno');
  await eventually(() => noteFiles(space), (names) => names.length === 1, { message: 'the note of the conversation' });
  await clickWhole(browser, 'Volver al panel');
  await waitForPanelChat(browser);
};
const toast = (browser) => browser.execute(() => document.querySelector('vv-notices ki-toast')?.textContent.replace(/\s+/g, ' ').trim() ?? '');
const pressToast = (browser) => browser.execute(() => document.querySelector('vv-notices ki-toast ki-button').shadowRoot.querySelector('button').click());

test('notes-3 · E101 · a conversation is kept without leaving the chat and undone without a question; when it cannot be, it says so and tries again', () =>
  withConversations({}, async (browser, { space }) => {
    await enlarge(browser);
    await rowAction(browser, TALK, 'Guardar como nota en el Cuaderno');
    await eventually(() => toast(browser), (words) => words.startsWith('Conversación guardada en Notas') && words.endsWith('Deshacer'), { message: 'the notice' });
    assert.equal(await browser.execute(() => Boolean(document.querySelector('vv-chat-window'))), true, 'she stays in the chat');
    await pressToast(browser);
    await eventually(() => noteFiles(space), (names) => names.length === 0, { message: 'the note gone' });
    assert.equal(await browser.execute(() => Boolean(document.querySelector('ki-dialog[open]'))), false);
    mkdirSync(path.join(space, NOTES), { recursive: true });
    chmodSync(path.join(space, NOTES), 0o500);
    try {
      await rowAction(browser, TALK, 'Guardar como nota en el Cuaderno');
      await eventually(() => toast(browser), (words) => words.includes('No se ha podido guardar en Notas') && words.endsWith('Volver a intentarlo'), { message: 'the failure' });
    } finally {
      chmodSync(path.join(space, NOTES), 0o700);
    }
    await pressToast(browser);
    await eventually(() => noteFiles(space), (names) => names.length === 1, { message: 'kept at the second try' });
  }));

const layout = (browser) => browser.execute(() => [...document.querySelectorAll('vv-note-view .message')].map((message) => {
  const box = message.getBoundingClientRect();
  const column = message.parentElement.getBoundingClientRect();
  return {
    who: message.querySelector('small').textContent.trim(),
    right: Math.round(column.right - box.right) === 0 && box.width < column.width,
    ground: getComputedStyle(message.querySelector('vv-note-text')).backgroundColor !== 'rgba(0, 0, 0, 0)',
    first: message.querySelector('.ProseMirror').textContent.trim(),
  };
}));

test('notes-4 · E102 · a saved conversation reads with her questions at the right and the answers at the left, retouched without touching the chat', () =>
  withConversations({}, async (browser, { space }) => {
    await conversationNote(browser, space);
    const [file] = noteFiles(space);
    await openNotes(browser);
    await openRowOf(browser, TALK);
    const messages = await eventually(() => layout(browser), (now) => now.length >= 2 && now.every((one) => one.first), { message: 'the messages' });
    assert.deepEqual([messages[0].who, messages[0].right, messages[0].ground], ['Tú', true, true]);
    assert.deepEqual([messages[1].right, messages[1].ground], [false, false]);
    assert.ok(['Claude', 'Codex', 'La IA'].includes(messages[1].who), messages[1].who);
    assert.ok(messages.every((one) => !one.first.startsWith('>')));
    const shown = await notesNow(browser);
    assert.match(shown.head, /^Conversación guardada el .* · Guardado$/);
    assert.deepEqual(shown.actions, ['Abrir la conversación', 'Quitar']);
    const chat = path.join(space, 'tidewater/.vivarium/conversations', `${SEVERAL[1].id}.json`);
    const before = noteText(space, file);
    const said = readFileSync(chat, 'utf8');
    await caretInNote(browser, 0);
    await writeNote(browser, ' Retocado.');
    await eventually(() => noteText(space, file), (text) => text.includes('Retocado.'), { message: 'the message retouched' });
    assert.equal(noteText(space, file).replace(' Retocado.', '').replace(/x-vivarium-edited: .*\n/, ''), before, 'only that message changed');
    assert.equal(readFileSync(chat, 'utf8'), said);
    await press(browser, 'Abrir la conversación', 'vv-note-view');
    await eventually(() => browser.execute(() => document.querySelector('vv-panel')?.textContent.includes('La noche del faro') ?? false), Boolean, { message: 'the conversation in the panel' });
  }));

test('notes-5 · E102 · a conversation the chat no longer has offers no way to open it', () =>
  inNotebook(async ({ browser, space }) => {
    note(space, 'guardada.md', '**Tú**\n\n¿Suena la campana?\n\n**Claude**\n\nDos veces.\n', 'x-vivarium-date: 2026-12-01\nx-vivarium-conversation: gone\n');
    await openNotes(browser);
    const shown = await seen(browser, ({ head }) => head.startsWith('Conversación guardada el'), 'the conversation');
    assert.deepEqual(shown.actions, ['Quitar']);
  }));

const question = (browser) => browser.execute(() => {
  const dialog = document.querySelector('vv-note-question ki-dialog');
  return dialog ? { heading: dialog.heading ?? dialog.getAttribute('heading'), body: dialog.querySelector('p').textContent.trim(), focus: document.activeElement?.textContent.trim() } : null;
});

test('notes-6 · E103 · «Quitar» asks with the keyboard on «Cancelar», says what goes, then opens the next note', () =>
  inNotebook(async ({ browser, space }) => {
    note(space, 'primera.md', 'La primera.\n', 'x-vivarium-date: 2026-12-03\n');
    note(space, 'guardada.md', '**Tú**\n\nHola.\n', 'title: La charla\nx-vivarium-date: 2026-12-02\nx-vivarium-conversation: gone\n');
    await openNotes(browser);
    await openRowOf(browser, 'La charla');
    await press(browser, 'Quitar', 'vv-note-view');
    let asked = await eventually(() => question(browser), (now) => now?.focus === 'Cancelar', { message: 'the question' });
    assert.equal(asked.heading, '¿Quitar «La charla»?');
    assert.match(asked.body, /La conversación sigue en el chat\./);
    await press(browser, 'Cancelar', 'vv-note-question');
    await openRowOf(browser, 'La primera');
    await press(browser, 'Quitar', 'vv-note-view');
    asked = await eventually(() => question(browser), Boolean, { message: 'the question of a note' });
    assert.equal(asked.body, 'Se borra la nota y no se puede deshacer. Tu texto y tus raíces no cambian.');
    await press(browser, 'Quitar', 'vv-note-question');
    await eventually(() => noteFiles(space), (names) => names.length === 1, { message: 'the file gone' });
    await seen(browser, ({ open }) => open === 'La charla', 'the next one open');
    await eventually(() => browser.execute(() => document.querySelector('vv-notices ki-toast')?.textContent.trim() ?? ''), (words) => words === 'Nota quitada', { message: 'the notice' });
  }));

test('notes-7 · E104 · when the folder cannot be written her words stay, the list says «Sin guardar», and they are saved at a new try', () =>
  inNotebook(async ({ browser, space }) => {
    note(space, 'faro.md', 'El faro.\n', 'x-vivarium-date: 2026-12-03\n');
    note(space, 'otra.md', 'Otra.\n');
    await openNotes(browser);
    await openRowOf(browser, 'El faro');
    chmodSync(path.join(space, NOTES), 0o500);
    try {
      await caretInNote(browser);
      await writeNote(browser, ' Se apaga.');
      const shown = await seen(browser, ({ failed }) => failed.includes('No se ha podido guardar. Lo escrito sigue aquí.'), 'the failure');
      assert.match(shown.failed, /Volver a intentarlo/);
      assert.match(shown.head, /Sin guardar$/);
      assert.ok(shown.rows.some((row) => row.includes('Sin guardar')), shown.rows.join(' | '));
      await openRowOf(browser, 'Otra');
      await openRowOf(browser, 'El faro');
      await seen(browser, ({ body }) => body.includes('El faro. Se apaga.'), 'her words still there');
      assert.ok(!noteText(space, 'faro.md').includes('Se apaga.'));
    } finally {
      chmodSync(path.join(space, NOTES), 0o700);
    }
    await press(browser, 'Volver a intentarlo', 'vv-note-view').catch(() => undefined);
    await eventually(() => noteText(space, 'faro.md'), (text) => text.includes('Se apaga.'), { message: 'saved' });
    await seen(browser, ({ failed, rows }) => failed === '' && !rows.some((row) => row.includes('Sin guardar')), 'no longer unsaved');
  }));

test('notes-11 · closing the app from another work takes her back to the note she could not save, in its own work', () =>
  inNotebook(async ({ browser, space }) => {
    note(space, 'faro.md', 'El faro.\n');
    await openNotes(browser);
    await openRowOf(browser, 'El faro');
    chmodSync(path.join(space, NOTES), 0o500);
    try {
      await caretInNote(browser);
      await writeNote(browser, ' Se apaga.');
      await seen(browser, ({ failed }) => failed.includes('No se ha podido guardar.'), 'the failure');
      await closeWork(browser);
      await openWork(browser, 'Orillas');
      await askToClose(browser);
      await waitForQuestion(browser);
      await answer(browser, KEEP_WRITING);
      await seen(browser, ({ body }) => body.includes('El faro. Se apaga.'), 'the note, with her words');
      assert.match(await browser.execute(() => document.querySelector('header .trail')?.innerText ?? ''), /Tidewater[\s\S]*Cuaderno/);
    } finally {
      chmodSync(path.join(space, NOTES), 0o700);
    }
  }, { additions: [['space-additions/orillas', 'orillas']] }));

test('notes-8 · a note changed by another program while hers is not written asks which stays, and nothing is lost', () =>
  inNotebook(async ({ browser, space }) => {
    note(space, 'faro.md', 'El faro.\n');
    await openNotes(browser);
    await openRowOf(browser, 'El faro');
    await caretInNote(browser);
    await writeNote(browser, ' Mío.');
    note(space, 'faro.md', 'El faro de fuera.\n');
    const buttons = () => browser.execute(() => [...document.querySelectorAll('vv-note-conflict ki-button')].map((button) => button.textContent.trim()));
    await eventually(buttons, (labels) => labels.length === 3, { message: 'the question' });
    await press(browser, 'Mantener la mía', 'vv-note-conflict');
    await eventually(() => noteText(space, 'faro.md'), (text) => text.includes('El faro. Mío.'), { message: 'hers written' });
    const history = () => git(space, 'log', '-p', '--all', '--', `${NOTES}/faro.md`);
    assert.match(history(), /El faro de fuera/, 'the one she did not keep is in a version');
    await caretInNote(browser);
    await writeNote(browser, ' Suelto.');
    note(space, 'faro.md', 'Otra vez de fuera.\n');
    await eventually(buttons, (labels) => labels.length === 3, { message: 'the question again' });
    await press(browser, 'Seguir con la de fuera', 'vv-note-conflict');
    await seen(browser, ({ body }) => body === 'Otra vez de fuera.', 'the other program’s');
    assert.match(history(), /Mío\. Suelto\./, 'what she had typed is in a version');
  }));

test('notes-8 · when the two texts cannot be put in versions nothing is chosen: hers stays, the file stays, and she is told', () =>
  inNotebook(async ({ browser, space }) => {
    note(space, 'faro.md', 'El faro.\n');
    await openNotes(browser);
    await openRowOf(browser, 'El faro');
    await caretInNote(browser);
    // Another program holds the history: no version can be made.
    const held = path.join(space, '.git/index.lock');
    writeFileSync(held, '');
    await writeNote(browser, ' Mío.');
    note(space, 'faro.md', 'El faro de fuera.\n');
    const buttons = () => browser.execute(() => [...document.querySelectorAll('vv-note-conflict ki-button')].map((button) => button.textContent.trim()));
    await eventually(buttons, (labels) => labels.length === 3, { message: 'the question' });
    const said = () => browser.execute(() => document.querySelector('vv-note-conflict [role="status"]')?.textContent.trim() ?? '');
    await press(browser, 'Mantener la mía', 'vv-note-conflict');
    await eventually(said, (words) => words === 'No se ha podido. Lo que has escrito sigue aquí.', { timeout: 40_000, message: 'why nothing was chosen' });
    assert.match(noteText(space, 'faro.md'), /El faro de fuera\./, 'the other program’s text is not written over');
    assert.equal((await buttons()).length, 3, 'she is still asked');
    await seen(browser, ({ body }) => body.includes('El faro. Mío.'), 'her words still there');
    // The other program ends.
    rmSync(held);
    await press(browser, 'Seguir con la de fuera', 'vv-note-conflict');
    await seen(browser, ({ body }) => body === 'El faro de fuera.', 'the other program’s');
    assert.match(git(space, 'log', '-p', '--all', '--', `${NOTES}/faro.md`), /El faro\. Mío\./, 'what she had typed is in a version');
  }));

const focusOn = (browser, selector, words = null) => eventually(() => browser.execute((selector, words) => {
  const target = [...document.querySelectorAll(selector)].find((one) => words === null || one.textContent.trim().startsWith(words));
  target?.focus();
  return Boolean(target) && document.activeElement === target;
}, selector, words), Boolean, { message: `the keyboard on ${words ?? selector}` });

test('notes-9 · the page is used with the keyboard alone: write a note, move between the lines and take one out', () =>
  inNotebook(async ({ browser, space }) => {
    note(space, 'primera.md', 'La primera.\n', 'x-vivarium-date: 2026-12-01\n');
    await openNotes(browser);
    await focusOn(browser, 'vv-notes-page .write');
    await browser.keys(['Enter']);
    await focusOn(browser, 'vv-note-view .title');
    await browser.keys(['F', 'a', 'r', 'o']);
    await browser.keys(['Enter']);
    await eventually(() => browser.execute(() => document.activeElement?.classList.contains('ProseMirror') ?? false), Boolean, { message: 'Enter goes to the text' });
    await writeNote(browser, 'Se apaga.');
    await eventually(() => noteFiles(space), (names) => names.includes('faro.md') || names.length === 2, { message: 'the note written' });
    await focusOn(browser, 'vv-notes-page .row', 'Faro');
    await browser.keys(['ArrowDown']);
    await eventually(() => browser.execute(() => document.activeElement?.textContent.trim().startsWith('La primera') ?? false), Boolean, { message: 'the next line' });
    await browser.keys(['Enter']);
    await seen(browser, ({ open }) => open === 'La primera', 'the line opened');
    await focusOn(browser, 'vv-note-view ki-button', 'Quitar');
    await browser.keys(['Enter']);
    await eventually(() => question(browser), (now) => now?.focus === 'Cancelar', { message: 'the keyboard on «Cancelar»' });
    await browser.keys(['Enter']);
    await eventually(() => question(browser), (now) => now === null, { message: 'the question gone' });
    assert.equal(noteFiles(space).length, 2);
  }));

test('notes-10 · over the words of a note, «Añadir a una raíz» asks where and «Preguntar a la IA» takes them to the chat', () =>
  withConversations({}, async (browser, { space }) => {
    note(space, 'faro.md', 'El faro de la barca.\n');
    await openNotes(browser);
    await openRowOf(browser, 'El faro de la barca');
    const bar = (words) => eventually(() => browser.execute((words) => {
      const button = [...document.querySelectorAll('vv-selection-bar ki-button')].find((one) => one.textContent.trim() === words);
      if (!button || button.disabled) return false;
      button.click();
      return true;
    }, words), Boolean, { message: `«${words}» in the bar` });
    await page(browser, 'selectWord', 0, 'faro');
    await bar('Añadir a una raíz');
    await eventually(() => card(browser), (words) => words.includes('faro'), { message: 'the card of where it goes' });
    await page(browser, 'selectWord', 0, 'barca');
    await bar('Preguntar a la IA');
    await eventually(() => browser.execute(() => document.querySelector('vv-panel ki-prompt-input')?.shadowRoot.querySelector('textarea')?.value ?? ''), (value) => value.includes('«barca»'), { message: 'the words in the chat' });
    assert.equal(noteText(space, 'faro.md').includes('El faro de la barca.'), true);
  }));

test('notes · a line of dashes of a note is taken away with Delete over it', () =>
  inNotebook(async ({ browser, space }) => {
    note(space, 'raya.md', 'Uno.\n\n---\n\nDos.\n');
    await openNotes(browser);
    await openRowOf(browser, 'Uno');
    await eventually(() => browser.execute(() => {
      const field = document.querySelector('vv-note-view vv-note-text .ProseMirror');
      if (!field?.firstElementChild) return false;
      field.focus();
      const range = document.createRange();
      range.selectNodeContents(field.firstElementChild);
      range.collapse(false);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
      return document.activeElement === field;
    }), Boolean, { message: 'the caret at the end of the first line' });
    await sleep(100);
    await browser.keys('Delete');
    // The note says when it was edited too, on a line of its own above the text.
    await eventually(() => noteText(space, 'raya.md').split('\n---\n')[1], (body) => body === '\nUno.\n\nDos.\n', { message: 'the note without its line' });
  }));
