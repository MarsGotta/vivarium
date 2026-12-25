// gdd:chat-8 — The chat looks as its boards draw it, light and dark: beside the part (Chat.dc.html, EstadosChat.dc.html), on the
// whole window (ChatVentana, ChatVentanaPlegado) and in its states (ChatVentanaEstados). Redrawn on 24 December 2026.
import assert from 'node:assert/strict';
import { conversation, clickWhole, enlarge, pressWhole, readUp, rowAction, searchFor, seenWhole, withConversations } from '../support/chat-window.mjs';
import { sendChat } from '../support/chat.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { boards } from '../support/same-words.mjs';
import { eventually, page } from '../support/ui.mjs';

const PANEL = 'vv-panel vv-chat';
const WHOLE = 'vv-chat-window';
const ASKED = '¿Y si Iris ve el fajo por primera vez aquí?';
const ANSWERED = 'Si lo ve, ya no puede no saberlo en el capítulo 9. Se puede hacer, pero cambia el plan: tendría que preguntar antes de Navidad.';

// The conversations the boards list, newest first.
const rows = [
  conversation('bbbbbbbb-0000-4000-8000-000000000001', 'La sospecha de Theo', 0,
    [['Esta frase lo explica demasiado. Arréglalo, pero que siga notándose el fajo.', 'Quito lo que explica y dejo que el ruido haga el trabajo. Tu texto no cambia hasta que lo aceptes.'], [ASKED, ANSWERED]]),
  conversation('bbbbbbbb-0000-4000-8000-000000000002', 'Plan del capítulo 8', 1, [['Falta Vera en la cocina', 'La pongo antes de la lonja.']]),
  conversation('bbbbbbbb-0000-4000-8000-000000000003', 'Final del episodio 4', 20, [['Tres finales posibles', 'El primero cierra con Iris.']]),
  conversation('bbbbbbbb-0000-4000-8000-000000000004', 'Escaleta temporada 2', 40, [['De nueve a diez episodios', 'Diez dan más aire.']]),
];
const long = [conversation('cccccccc-0000-4000-8000-000000000001', 'Plan de la despedida', 0,
  Array.from({ length: 14 }, (_, at) => [`Pregunta número ${at + 1}`, `Respuesta número ${at + 1}. ${'La marea baja y el muelle se queda en silencio. '.repeat(6)}`]))];

const chatting = (options = {}) => (appearance, work) => withConversations({ rows, ...options, appearance }, async (browser, { claude }) => {
  await sizeViewport(browser, 1440, 900);
  await work({ browser, claude });
});

const shown = (browser, words) => waitForText(browser, words, 'panel');

/** The panel as wide as Chat.dc.html draws it, with the list of conversations beside the thread. */
const widen = async ({ browser }) => {
  await browser.execute(() => {
    const handle = [...document.querySelectorAll('vv-column-handle')][1].querySelector('[role="separator"]');
    handle.focus();
    handle.dispatchEvent(new KeyboardEvent('keydown', { key: 'End', bubbles: true, cancelable: true }));
  });
  await eventually(() => browser.execute(() => document.querySelector('vv-panel vv-chat nav .row-title') !== null), Boolean, { message: 'the list beside the chat' });
};
const atWholeWindow = async ({ browser }) => {
  await shown(browser, ASKED);
  await enlarge(browser);
  await seenWhole(browser, (chat) => chat.thread?.includes(ASKED), 'the conversation');
};

boards('chat-8 · the chat beside the part', chatting(), [
  { go: async (context) => {
    await shown(context.browser, ASKED);
    await widen(context);
    // E34 (field-dictation-1): the composer offers «Dictar».
    assert.equal(await context.browser.execute(() => document.querySelector('vv-chat ki-icon[name="mic"]') !== null), true);
  }, board: 'Chat', within: PANEL, drawnWithin: 'aside[aria-label="Chat"]', least: 6 },
]);

boards('chat-8 · the chat on the whole window, its list folded and back', chatting(), [
  { go: atWholeWindow, board: 'ChatVentana', within: WHOLE, least: 10 },
  { go: async ({ browser }) => {
    await clickWhole(browser, 'Plegar la lista');
    await seenWhole(browser, (chat) => chat.list === null, 'the list folded');
  }, board: 'ChatVentanaPlegado', within: WHOLE, least: 4 },
]);

boards('chat-8 · the menu of a conversation, deleting it and searching', chatting(), [
  { go: async (context) => {
    await atWholeWindow(context);
    await rowAction(context.browser, 'Plan del capítulo 8');
  }, board: 'ChatVentanaEstados', cell: 'Menú de una conversación', within: `${WHOLE} vv-conversation-row ki-menu`, least: 3,
    but: { 'Cambiar el nombre': 'drawn with the pointer on it' } },
  { go: async ({ browser }) => {
    await rowAction(browser, 'Plan del capítulo 8', 'Eliminar…');
    await eventually(() => browser.execute(() => document.querySelector('ki-dialog[open]') !== null), Boolean, { message: 'the question' });
  }, board: 'ChatVentanaEstados', cell: 'Eliminar una conversación', within: 'ki-dialog[open]', least: 3,
    // As in the library: the cells draw dialogs small, and BibliotecaBorrar is the one that says how a dialog's heading looks.
    but: { '¿Eliminar «Plan del capítulo 8»?': 'the small dialog of a cell; BibliotecaBorrar draws the heading' } },
  { go: async ({ browser }) => {
    await page(browser, 'click', 'Cancelar', 'dialog');
    await searchFor(browser, 'bicicleta');
    await seenWhole(browser, (chat) => chat.nothing?.includes('bicicleta'), 'nothing found');
  }, board: 'ChatVentanaEstados', cell: 'Buscar, sin resultados', within: WHOLE, least: 1 },
]);

boards('chat-8 · a new conversation on the whole window', chatting(), [
  { go: async (context) => {
    await atWholeWindow(context);
    await clickWhole(context.browser, 'Nueva conversación');
    await seenWhole(context.browser, (chat) => chat.welcome !== null, 'the empty conversation');
  }, board: 'ChatVentanaEstados', cell: 'Conversación nueva', within: WHOLE, least: 2 },
]);

boards('chat-8 · read up in a long conversation', chatting({ rows: long }), [
  { go: async ({ browser }) => {
    await shown(browser, 'Pregunta número 14');
    await enlarge(browser);
    await seenWhole(browser, (chat) => chat.thread?.includes('Pregunta número 14'), 'the conversation');
    await readUp(browser, 3);
    await seenWhole(browser, (chat) => chat.toEnd, 'the way back to the last words');
  }, board: 'ChatVentanaEstados', cell: 'Has subido a leer', within: WHOLE, least: 1 },
]);

boards('chat-8 · with no AI', chatting({ state: 'missing' }), [
  { go: async ({ browser }) => {
    // With no AI the panel says what is missing (SinIA), so the window is opened with its shortcut.
    await pressWhole(browser);
    await seenWhole(browser, (chat) => chat.without !== null, 'the line in place of the field');
  }, board: 'ChatVentanaEstados', cell: 'Sin IA', within: WHOLE, least: 2 },
]);

/** The dark twins of these boards do not give Kimen's own face to the Kimen pieces, as the light ones do. */
const KIMEN_FACE = { ignoring: ['family'] };

const fresh = (review) => chatting({ rows: [], review });
const asked = (words) => async ({ browser }) => {
  await shown(browser, 'Nueva conversación');
  await sendChat(browser, '¿Qué sabe Theo al final del capítulo 7?');
  await shown(browser, words);
};

boards('chat-8, EstadosChat · a new conversation in the panel', fresh(), [
  { go: ({ browser }) => shown(browser, 'Nueva conversación'), board: 'EstadosChat', cell: 'Conversación nueva, vacía', within: PANEL, least: 2, ...KIMEN_FACE },
]);
boards('chat-8, EstadosChat · thinking, then the proposal', fresh('chat-documents'), [
  { go: asked('Leyendo:'), board: 'EstadosChat', cell: 'Pensando', within: PANEL, least: 2 },
]);
boards('chat-8, EstadosChat · an answer cut short', fresh('chat-error'), [
  { go: asked('La respuesta se cortó.'), board: 'EstadosChat', cell: 'Error, con reintento', within: PANEL, least: 2 },
]);
boards('chat-8, EstadosChat · the usage limit', fresh('chat-limit'), [
  { go: asked('Límite de uso'), board: 'EstadosChat', cell: 'Límite de uso alcanzado', within: PANEL, least: 2, ...KIMEN_FACE },
]);
boards('chat-8, EstadosChat · the AI disconnected', fresh('chat-disconnected'), [
  { go: asked('Conecta una IA para escribir aquí'), board: 'EstadosChat', cell: 'IA desconectada', within: PANEL, least: 2, ...KIMEN_FACE },
]);
