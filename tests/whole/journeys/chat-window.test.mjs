// E82 (P7): the chat at the whole window is the same conversation as the panel's, at the words she was at and with what she was
// writing; its list folds, searches and keeps each conversation's name. The states are those of ChatVentanaEstados.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { sendChat, typeInChat } from '../support/chat.mjs';
import {
  CONVERSATIONS, SEVERAL, clickWhole, enlarge, openRow, pressWhole, readUp, readingAt, rowAction, searchFor, seenWhole, waitForPanelChat, whole, withConversations,
} from '../support/chat-window.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { openNotebook } from '../support/notebook.mjs';
import { press } from '../support/text-menu.mjs';
import { closeWork, eventually, openBranch, openWork, page } from '../support/ui.mjs';

const escape = (browser) => press(browser, { key: 'Escape' });
const saved = (space, id) => JSON.parse(readFileSync(path.join(space, CONVERSATIONS, `${id}.json`), 'utf8'));
const crumbs = (browser) => browser.execute(() => document.querySelector('vv-title-bar vv-title-trail')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
const panelDraft = (browser) => browser.execute(() => {
  const host = document.querySelector('vv-panel ki-prompt-input');
  const field = host?.shadowRoot.querySelector('textarea');
  return field ? { draft: field.value, caret: [field.selectionStart, field.selectionEnd], writing: document.activeElement === host } : null;
});
const caretAt = (browser, start) => browser.execute((start) => {
  const host = document.querySelector('ki-prompt-input');
  const field = host.shadowRoot.querySelector('textarea');
  field.focus();
  field.setSelectionRange(start, start);
  field.dispatchEvent(new KeyboardEvent('keyup', { bubbles: true, composed: true, key: 'ArrowLeft' }));
}, start);

test('chat-window-1 · E82 · the chat goes to the whole window with the words half written, and back in the panel she is in the same part, where she was', () =>
  withConversations({}, async (browser) => {
    await typeInChat(browser, '¿Y si la campana');
    await caretAt(browser, 5);
    await readUp(browser, 8);
    const before = await eventually(() => readingAt(browser), ({ piece }) => piece === 8, { message: 'the fifth question at the top' });
    const place = await crumbs(browser);
    const open = await enlarge(browser);
    assert.equal(open.title, 'Plan de la despedida');
    assert.equal(open.draft, '¿Y si la campana');
    await seenWhole(browser, ({ caret, writing }) => writing && caret[0] === 5 && caret[1] === 5, 'the caret where it was');
    assert.match(await crumbs(browser), /Tidewater \/ Chat/);
    const there = await eventually(() => readingAt(browser), ({ piece }) => piece === before.piece, { message: 'the same words at the top' });
    assert.equal(there.words, before.words);
    await typeInChat(browser, '¿Y si la campana suena');
    await clickWhole(browser, 'Volver al panel');
    await waitForPanelChat(browser);
    assert.equal(await crumbs(browser), place, 'the part she had open');
    await eventually(() => panelDraft(browser), (now) => now?.draft === '¿Y si la campana suena' && now.writing, { message: 'the words in the panel, ready to go on' });
    const back = await eventually(() => readingAt(browser), ({ piece }) => piece === before.piece, { message: 'where she was reading' });
    assert.equal(back.words, before.words);
  }));

test('chat-window-2 · ⇧⌘J opens it and closes it, and so does Escape, which first closes what is open over it', () =>
  withConversations({}, async (browser) => {
    await pressWhole(browser);
    await seenWhole(browser, () => true, 'open with the keys');
    await pressWhole(browser);
    await waitForPanelChat(browser);
    await pressWhole(browser);
    await seenWhole(browser, () => true, 'open again');
    await searchFor(browser, 'faro');
    await seenWhole(browser, ({ list }) => list.length === 2, 'the search');
    await escape(browser);
    await seenWhole(browser, ({ list }) => list.length === 7, 'Escape empties the search and stays');
    await rowAction(browser, 'La noche del faro', 'Cambiar el nombre');
    await seenWhole(browser, ({ list }) => list.includes('[La noche del faro]'), 'the name as a field');
    await escape(browser);
    await seenWhole(browser, ({ list }) => list.includes('La noche del faro'), 'Escape leaves the name and stays');
    await escape(browser);
    await waitForPanelChat(browser);
  }));

test('chat-window-3 · the list is grouped by day, folds and stays folded the next time, with the conversations under the name', async () => {
  await withConversations({}, async (browser) => {
    const open = await enlarge(browser);
    assert.deepEqual(open.list, ['# Hoy', 'Plan de la despedida', '# Esta semana', 'La noche del faro', 'Nombres para la barca', '# Antes', 'El tono del prólogo']);
    assert.equal(open.current, 'Plan de la despedida');
    await clickWhole(browser, 'Plegar la lista');
    await seenWhole(browser, ({ list }) => list === null, 'the list folded');
    await eventually(() => browser.execute(() => document.activeElement?.classList.contains('unfold')), Boolean, { message: 'the keys on what brings the list back' });
    await browser.execute(() => document.querySelector('vv-chat-window #chat-conversations').shadowRoot.querySelector('button').click());
    const rows = await eventually(() => browser.execute(() => {
      const menu = document.querySelector('vv-chat-window vv-conversation-pick ki-menu');
      return menu.open ? [...menu.querySelectorAll('ki-menu-item[type="radio"]')].map((item) => item.textContent.trim()) : null;
    }), Boolean, { message: 'the conversations under the name' });
    assert.deepEqual(rows, SEVERAL.map(({ title }) => title));
    await browser.execute(() => [...document.querySelectorAll('vv-chat-window vv-conversation-pick ki-menu-item')].find((item) => item.textContent.includes('faro')).shadowRoot.querySelector('[part~=item]').click());
    await seenWhole(browser, ({ title }) => title === 'La noche del faro', 'the other conversation');
    await clickWhole(browser, 'Volver al panel');
    await waitForPanelChat(browser);
    assert.equal((await enlarge(browser)).list, null, 'it is as she left it');
    await clickWhole(browser, 'Volver al panel');
    await waitForPanelChat(browser);
    await closeWork(browser);
    await openWork(browser);
    await openBranch(browser, 'Parte (II)');
    await pressWhole(browser);
    await seenWhole(browser, ({ list }) => list === null, 'folded in the work opened again');
    await clickWhole(browser, 'Ver las conversaciones');
    await seenWhole(browser, ({ list }) => list !== null, 'the list back');
  });
});

test('chat-window-4 · a conversation takes another name and stays on top, and nothing said in it changes', () =>
  withConversations({}, async (browser, { space }) => {
    const { id } = SEVERAL[1];
    await enlarge(browser);
    assert.deepEqual(await rowAction(browser, 'La noche del faro'), ['Cambiar el nombre', 'Fijar arriba', 'Guardar como nota en el Cuaderno', 'Eliminar…']);
    await rowAction(browser, 'La noche del faro', 'Cambiar el nombre');
    await seenWhole(browser, ({ list }) => list.includes('[La noche del faro]'), 'the name as a field');
    const name = (value) => browser.execute((value) => {
      const field = document.querySelector('vv-conversation-row input');
      field.value = value;
      field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    }, value);
    await name('   ');
    assert.match(await browser.execute(() => document.querySelector('vv-conversation-row small[role=status]')?.textContent ?? ''), /\S/, 'an empty name is not kept, and that is said');
    await name('El farero');
    await seenWhole(browser, ({ list }) => list.includes('El farero'), 'the new name');
    await rowAction(browser, 'El farero', 'Fijar arriba');
    await seenWhole(browser, ({ list }) => list[0] === '^ El farero' && list[1] === '# Hoy', 'on top of every day');
    const now = await eventually(() => saved(space, id), (row) => row.pinned === true, { message: 'kept in its file' });
    assert.equal(now.title, 'El farero');
    assert.deepEqual(now.turns, SEVERAL[1].turns);
    assert.equal(now.updatedAt, SEVERAL[1].updatedAt, 'its day is that of its last words');
    assert.deepEqual(await rowAction(browser, 'El farero'), ['Cambiar el nombre', 'Dejar de fijar', 'Guardar como nota en el Cuaderno', 'Eliminar…']);
    await rowAction(browser, 'El farero', 'Dejar de fijar');
    await seenWhole(browser, ({ list }) => list[0] === '# Hoy', 'back among the others');
  }));

test('chat-window-5 · a conversation goes only after she says so, and can come back', () =>
  withConversations({}, async (browser, { space }) => {
    const file = path.join(space, CONVERSATIONS, `${SEVERAL[1].id}.json`);
    const dialog = () => browser.execute(() => {
      const shown = document.querySelector('vv-conversation-removal ki-dialog');
      return shown ? `${shown.heading ?? shown.getAttribute('heading')} ${shown.textContent.replace(/\s+/g, ' ').trim()}` : null;
    });
    await enlarge(browser);
    await rowAction(browser, 'La noche del faro', 'Eliminar…');
    assert.equal(await eventually(dialog, Boolean, { message: 'the question' }),
      '¿Eliminar «La noche del faro»? Se borra la conversación. Lo que aceptaste de ella se queda en tus raíces y en tu texto.CancelarEliminar');
    await clickWhole(browser, 'Cancelar');
    await eventually(dialog, (shown) => shown === null, { message: 'the question gone' });
    assert.ok(existsSync(file));
    await rowAction(browser, 'La noche del faro', 'Eliminar…');
    await clickWhole(browser, 'Eliminar');
    await eventually(() => existsSync(file), (there) => !there, { message: 'the file gone' });
    await seenWhole(browser, ({ list }) => !list.includes('La noche del faro'), 'out of the list');
    await eventually(() => browser.execute(() => {
      const action = document.querySelector('vv-applied-notice ki-toast ki-button');
      action?.shadowRoot.querySelector('button').click();
      return Boolean(action);
    }), Boolean, { message: '«Deshacer»' });
    await eventually(() => existsSync(file), Boolean, { message: 'the file back' });
    await seenWhole(browser, ({ list }) => list.includes('La noche del faro'), 'back in the list');
  }));

test('chat-window-6 · the search looks in the names and inside the messages, without minding accents, and says when nothing is found', () =>
  withConversations({}, async (browser) => {
    await enlarge(browser);
    await searchFor(browser, 'PROLOGO');
    await seenWhole(browser, ({ list }) => list.join() === '# Antes,El tono del prólogo', 'by its name');
    await searchFor(browser, 'bicicleta');
    await seenWhole(browser, ({ list }) => list.join() === '# Esta semana,La noche del faro', 'by what was answered');
    await searchFor(browser, 'paraguas');
    const none = await seenWhole(browser, ({ list }) => list.length === 0, 'nothing found');
    assert.equal(none.nothing, 'Ninguna conversación habla de «paraguas».');
    await searchFor(browser, '');
    await seenWhole(browser, ({ list, nothing }) => list.length === 7 && nothing === null, 'all of them again');
  }));

test('chat-window-7 · a new conversation offers where to begin, in the words of the kit, and takes its name from the first question', () =>
  withConversations({}, async (browser, { space, claude }) => {
    await enlarge(browser);
    await clickWhole(browser, 'Nueva conversación');
    const fresh = await seenWhole(browser, ({ welcome }) => welcome !== null, 'a new conversation');
    assert.equal(fresh.welcome, '¿En qué pensamos?');
    assert.deepEqual(fresh.starters, ['¿Cómo sigo desde Capítulo 5 (II)?', 'Repasa el plan del episodio 3', '¿Qué hilos he dejado abiertos?']);
    await clickWhole(browser, '¿Qué hilos he dejado abiertos?');
    await seenWhole(browser, ({ draft, writing }) => draft === '¿Qué hilos he dejado abiertos?' && writing, 'the question in the field, not sent');
    assert.equal(readdirSync(path.join(space, CONVERSATIONS)).length, 4);
    await sendChat(browser, '¿Qué hilos he dejado abiertos?');
    claude.finish();
    const asked = await seenWhole(browser, ({ answers }) => answers.length === 1, 'the answer');
    assert.equal(asked.title, '¿Qué hilos he dejado abiertos?');
    assert.equal(asked.list[1], '¿Qué hilos he dejado abiertos?');
  }));

test('chat-window-8 · taking the part off makes the question about the whole work, until another part is opened', () =>
  withConversations({ rows: [] }, async (browser, { space, claude }) => {
    const first = await enlarge(browser);
    assert.match(first.tag, /^En: Capítulo 5 \(II\)/);
    await clickWhole(browser, 'Preguntar sobre toda la obra');
    await seenWhole(browser, ({ tag, writing }) => tag === null && writing, 'no part');
    claude.write('whole-work', '');
    await sendChat(browser, '¿De qué va la obra?');
    claude.finish();
    await seenWhole(browser, ({ answers }) => answers.length === 1, 'the answer');
    assert.equal((await whole(browser)).tag, null, 'the conversation goes on without a part');
    const [file] = readdirSync(path.join(space, CONVERSATIONS));
    assert.equal(JSON.parse(readFileSync(path.join(space, CONVERSATIONS, file), 'utf8')).turns[0].branch, null);
    await clickWhole(browser, 'Volver al panel');
    await waitForPanelChat(browser);
    await openBranch(browser, 'Parte (I)');
    await waitForText(browser, 'En: Parte (I)', 'panel');
  }));

test('chat-window-9 · reading above, a reply does not move the page, and «Ir a lo último» goes down', () =>
  withConversations({ review: 'chat-thinking' }, async (browser, { claude }) => {
    await enlarge(browser);
    assert.equal((await whole(browser)).toEnd, false, 'at the end there is nowhere to go');
    await sendChat(browser, '¿Qué falla en esta escena?');
    await eventually(() => readingAt(browser), ({ below }) => below < 24, { message: 'the question in sight' });
    await new Promise((resolve) => setTimeout(resolve, 500));
    await readUp(browser, 4);
    const before = await eventually(() => readingAt(browser), ({ piece }) => piece === 4, { message: 'the fourth piece' });
    claude.finish();
    await seenWhole(browser, ({ answers, toEnd }) => answers.length === 15 && toEnd, 'the answer, below');
    assert.equal((await readingAt(browser)).words, before.words);
    await clickWhole(browser, 'Ir a lo último');
    await eventually(() => readingAt(browser), ({ below }) => below < 24, { message: 'the end' });
    await seenWhole(browser, ({ toEnd }) => !toEnd, 'the button goes');
  }));

test('chat-window-10 · without AI the conversations are read and searched, and the way to connect is where the field was', () =>
  withConversations({ state: 'signedOut' }, async (browser) => {
    await pressWhole(browser);
    const open = await seenWhole(browser, ({ answers }) => answers.length === 14, 'the conversation');
    assert.equal(open.saved, 'Las conversaciones se pueden leer y buscar.');
    assert.equal(open.without, 'Escribes sin IA. Conectar');
    assert.equal(open.draft, null, 'there is no field');
    await searchFor(browser, 'faro');
    await seenWhole(browser, ({ list }) => list.length === 2, 'searched');
    await openRow(browser, 'La noche del faro');
    await seenWhole(browser, ({ title }) => title === 'La noche del faro', 'read');
  }));

test('chat-window-11 · below 900 points the list starts folded and opens over the conversation', () =>
  withConversations({}, async (browser) => {
    await sizeViewport(browser, 860, 800);
    await enlarge(browser);
    await seenWhole(browser, ({ list }) => list === null, 'folded');
    await clickWhole(browser, 'Ver las conversaciones');
    await seenWhole(browser, ({ list, over }) => list !== null && over, 'over the conversation');
    await escape(browser);
    await seenWhole(browser, ({ list }) => list === null, 'Escape folds it, and the chat stays');
    await clickWhole(browser, 'Ver las conversaciones');
    await openRow(browser, 'La noche del faro');
    await seenWhole(browser, ({ list, title }) => list === null && title === 'La noche del faro', 'choosing folds it');
    await sizeViewport(browser, 1200, 800);
    await seenWhole(browser, ({ list, over }) => list !== null && !over, 'beside it again in a wide window');
  }));

test('chat-window-12 · a change to the part is accepted there or seen in the part', () =>
  withConversations({ rows: [], review: 'chat-prose' }, async (browser) => {
    await sendChat(browser, 'Arréglalo');
    await enlarge(browser);
    const open = await seenWhole(browser, ({ thread }) => thread?.includes('Propuesta para'), 'the proposal');
    assert.match(open.thread, /Propuesta para Capítulo 5 \(II\), párrafo 1/);
    await clickWhole(browser, 'Ver en la parte');
    await waitForPanelChat(browser);
    await waitForText(browser, 'Propuesta · Parte (II), párrafo 1', 'panel');
    await waitForText(browser, 'El muelle olía', 'editor');
  }));

test('chat-window-13 · opened over another page of the work, going back leads to that page', () =>
  withConversations({}, async (browser) => {
    await page(browser, 'click', 'Escaleta', 'navigator');
    const there = await eventually(() => crumbs(browser), (words) => words.includes('Escaleta'), { message: 'the outline open' });
    await pressWhole(browser);
    await seenWhole(browser, ({ tag }) => tag === null || !tag.includes('Capítulo'), 'open over the outline');
    await escape(browser);
    await waitForPanelChat(browser);
    assert.equal(await crumbs(browser), there);
  }));

test('chat-window-14 · E82 · a conversation is kept as a note of the Cuaderno with what was asked and answered, and that can be taken back', () =>
  withConversations({}, async (browser, { space }) => {
    const folder = path.join(space, 'tidewater', 'notebook', 'notes');
    const notes = () => (existsSync(folder) ? readdirSync(folder).filter((name) => name.endsWith('.md')) : []);
    const before = saved(space, SEVERAL[1].id);
    const notice = () => browser.execute(() => document.querySelector('vv-applied-notice ki-toast')?.textContent.replace(/\s+/g, ' ').trim() ?? '');
    await enlarge(browser);
    await rowAction(browser, 'La noche del faro', 'Guardar como nota en el Cuaderno');
    await eventually(notice, (words) => words.startsWith('Conversación guardada en Notas') && words.endsWith('Deshacer'), { message: 'the notice' });
    assert.equal(notes().length, 1);
    const source = readFileSync(path.join(folder, notes()[0]), 'utf8');
    assert.match(source, /^---\ntype: Note\ntitle: "?La noche del faro"?\n/);
    for (const turn of SEVERAL[1].turns) {
      // E102: who speaks is named above each message, and no line starts with «>».
      assert.ok(source.includes(`**Tú**\n\n${turn.question.split('\n')[0]}`), turn.question);
      assert.ok(source.includes(turn.answer.trim()), turn.answer);
    }
    assert.deepEqual(saved(space, SEVERAL[1].id), before, 'the conversation stays as it was');
    await browser.execute(() => document.querySelector('vv-applied-notice ki-toast ki-button').shadowRoot.querySelector('button').click());
    await eventually(notes, (names) => names.length === 0, { message: 'the note taken back' });
    await rowAction(browser, 'La noche del faro', 'Guardar como nota en el Cuaderno');
    await eventually(notes, (names) => names.length === 1, { message: 'kept again' });
    await clickWhole(browser, 'Volver al panel');
    await waitForPanelChat(browser);
    const page = await openNotebook(browser, 'Notas');
    assert.ok(page.includes('La noche del faro'), page);
  }));
