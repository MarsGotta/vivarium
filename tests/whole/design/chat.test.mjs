// gdd:chat-8 — The chat looks as its boards draw it, light and dark: beside the part (Chat.dc.html, EstadosChat.dc.html), on the
// whole window (ChatVentana, ChatVentanaPlegado) and in its states (ChatVentanaEstados). Redrawn on 24 December 2026.
import assert from 'node:assert/strict';
import { conversation, clickWhole, enlarge, pressWhole, readUp, rowAction, searchFor, seenWhole, withConversations } from '../support/chat-window.mjs';
import { sendChat } from '../support/chat.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { markRow, pointedRow } from '../support/menu-rows.mjs';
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
  await eventually(() => browser.execute(() => document.querySelector('vv-panel vv-chat nav .name') !== null), Boolean, { message: 'the list beside the chat' });
};
const atWholeWindow = async ({ browser }) => {
  await shown(browser, ASKED);
  await enlarge(browser);
  await seenWhole(browser, (chat) => chat.thread?.includes(ASKED), 'the conversation');
};

/** How wide her bubble gets with a long question: the boards give its limit to the words, with the bubble's air outside it. */
const longQuestion = {
  app: { words: 'ki-message[message-role="user"] .question', bubble: 'ki-message[message-role="user"] >>> .user' },
  drawn: { words: 'div[style*="align-self: flex-end"]', bubble: 'div[style*="align-self: flex-end"]' },
  read: ({ words, bubble }, { box }) => {
    if (!words.textContent.startsWith('palabra ')) words.textContent = 'palabra '.repeat(80);
    return { 'the width of a long question': box(bubble).width };
  },
};
/** The same in the whole window, whose board names the bubble. */
const longInTheWindow = { ...longQuestion, drawn: { words: '.cv-yo', bubble: '.cv-yo' } };

/** What Chat draws of the list beside the panel's chat, besides its words. */
const panelList = ({ first, next }, { box, words, css }) => ({
  'the height of a row': box(first).height,
  'from a row to the next': box(next).top - box(first).top,
  'from the edge of a row to its name': words(first).left - box(first).left,
  'the round corners of a row': css(first, 'borderTopLeftRadius'),
});

boards('chat-8 · the chat beside the part', chatting(), [
  { go: async (context) => {
    await shown(context.browser, ASKED);
    await widen(context);
    // E34 (field-dictation-1): the composer offers «Dictar».
    assert.equal(await context.browser.execute(() => document.querySelector('vv-chat ki-icon[name="mic"]') !== null), true);
  }, board: 'Chat', within: PANEL, drawnWithin: 'aside[aria-label="Chat"]', least: 6,
  measures: [{
    app: { first: 'vv-conversation-row:nth-of-type(1) .row', next: 'vv-conversation-row:nth-of-type(2) .row' },
    drawn: { first: 'a.vv-row:nth-of-type(1)', next: 'a.vv-row:nth-of-type(2)' },
    read: panelList,
  }, longQuestion] },
  { go: async ({ browser }) => {
    await rowAction(browser, 'Plan del capítulo 8');
    await markRow(browser, 'Cambiar el nombre');
  }, board: 'ChatVentanaEstados', cell: 'Menú de una conversación', within: `${PANEL} vv-conversation-row ki-menu[open]`, least: 3,
    but: { 'Cambiar el nombre': 'drawn with the pointer on it' }, measures: pointedRow },
]);

/** What Main draws of the title row of a narrow panel, besides its words. */
const narrowRow = ({ row, name, chevron, model, enlarge }, { box, words, css }) => ({
  'the height of the row': box(row).height,
  'the line under the row': `${css(row, 'borderBottomWidth')} ${css(row, 'borderBottomColor')}`,
  'from the edge to the name': words(name).left - box(row).left,
  'from the name to its chevron': box(chevron).left - words(name).right,
  'the chevron': `${css(chevron, 'width')} ${css(chevron, 'color')}`,
  'the height of the model': box(model).height,
  'the round ends of the model': css(model, 'borderTopLeftRadius'),
  'from the model to «Ampliar»': box(enlarge).left - box(model).right,
  'the size of «Ampliar»': box(enlarge).width,
  'from «Ampliar» to the edge': box(row).right - box(enlarge).right,
});

boards('chat-5, chat-8 · the title row of the narrow panel', chatting({ rows: [rows[1]] }), [
  { go: ({ browser }) => shown(browser, 'Plan del capítulo 8'), board: 'Main', within: PANEL, drawnWithin: 'aside[aria-label="Panel"]', least: 2,
    must: ['Plan del capítulo 8', 'Claude'],
    measures: {
      app: { row: 'vv-chat-header', name: '.pick-title', chevron: '.pick ki-icon', model: '#chat-model', enlarge: '#chat-enlarge' },
      drawn: {
        row: 'aside > div:nth-child(2)', name: 'div > button[aria-haspopup]', chevron: 'div > button[aria-haspopup] ki-icon', model: '.vv-chip',
        enlarge: 'ki-icon-button[label^="Ampliar"]',
      },
      read: narrowRow,
    } },
  { board: 'Main', within: PANEL, drawnWithin: 'aside[aria-label="Panel"]', least: 2, measures: longQuestion },
]);

/** The conversations under the name of the narrow panel, with this one open. */
const underTheName = async ({ browser }, title) => {
  const menu = (choose) => browser.execute((choose) => {
    const at = document.querySelector('vv-panel vv-conversation-pick ki-menu');
    if (!at?.open) return false;
    if (choose) [...at.querySelectorAll('ki-menu-item')].find((item) => item.textContent.trim() === choose).shadowRoot.querySelector('[part~=item]').click();
    return true;
  }, choose ?? null);
  const open = async () => {
    await browser.execute(() => document.querySelector('vv-panel #chat-conversations').click());
    await eventually(() => menu(), Boolean, { message: 'the conversations under the name' });
  };
  await shown(browser, ASKED);
  await open();
  await menu(title);
  await shown(browser, 'Falta Vera en la cocina');
  await open();
};

boards('chat-8, MenusEscribir · the conversations under the name of the narrow panel', chatting(), [
  { go: (context) => underTheName(context, 'Plan del capítulo 8'), board: 'MenusEscribir', cell: 'Selector de conversación (panel estrecho)',
    within: `${PANEL} vv-conversation-pick ki-menu`, least: 5, must: ['Cambiar el nombre', 'Fijar arriba', 'Guardar como nota en el Cuaderno', 'Eliminar…'],
    but: { 'Plan del capítulo 8': 'drawn with the pointer on it' } },
]);

/** What ChatVentana draws of the name over the conversation and of the row of the open one, besides their words. */
const windowTop = ({ top, name, chevron, row, more }, { box, words, css }) => ({
  'the height of the bar': box(top).height,
  'from the edge to the name': words(name).left - box(top).left,
  'from the name to its chevron': box(chevron).left - words(name).right,
  'the chevron': `${css(chevron, 'width')} ${css(chevron, 'color')}`,
  'the height of the open row': box(row).height,
  'from its «⋯» to the edge': box(row).right - box(more).right,
  'from its top to its «⋯»': box(more).top - box(row).top,
  'its «⋯» is there at rest': css(more, 'opacity'),
});

boards('chat-8 · the chat on the whole window, its list folded and back', chatting(), [
  { go: atWholeWindow, board: 'ChatVentana', within: WHOLE, least: 10,
    measures: {
      app: { top: '.top', name: '.pick-title', chevron: '.pick ki-icon', row: '.row[aria-current]', more: '.row[aria-current] ~ .more' },
      drawn: { top: '.cv-top', name: '.cv-top button', chevron: '.cv-top button ki-icon', row: '.cv-c[aria-current="page"]', more: '.cv-c[aria-current="page"] ~ span ki-icon-button' },
      read: windowTop,
    } },
  { board: 'ChatVentana', within: WHOLE, least: 10, measures: longInTheWindow },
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

/** What MenusEscribir draws of the card while she writes her own words for the proposal, besides its words. */
const ownWords = ({ field, accept }, { css }) => ({
  'the air of the card': css(field.parentElement, 'padding'),
  'between its pieces': css(field.parentElement, 'rowGap'),
  'the line of the field': `${css(field, 'borderTopWidth')} ${css(field, 'borderTopColor')}`,
  'its corners': css(field, 'borderTopLeftRadius'),
  'its air': css(field, 'padding'),
  'its letters': css(field, 'fontSize'),
  'its grip': css(field, 'resize'),
  'between the two buttons': css(accept.parentElement, 'columnGap'),
});

boards('chat-3, MenusEscribir · her own words for a proposal, before accepting it', fresh('chat-documents'), [
  { go: async (context) => {
    await asked('Leyendo:')(context);
    context.claude.finish();
    await shown(context.browser, 'Rechazar');
    await page(context.browser, 'click', 'Editar', 'panel');
    await eventually(() => context.browser.execute(() => document.activeElement?.matches('vv-chat-proposal textarea') ?? false), Boolean, { message: 'the keys in its field' });
  }, board: 'MenusEscribir', cell: 'Tarjeta de propuesta tras decidir', within: 'vv-panel vv-chat-proposal', drawnWithin: '[data-chosen] .st-frame > div:nth-child(3)',
  least: 3, must: ['Propuesta · Editando antes de aceptar', 'Aceptar editada', 'Cancelar'],
  measures: { app: { field: 'textarea', accept: 'ki-button' }, drawn: { field: 'textarea', accept: 'ki-button' }, read: ownWords } },
]);

/** The gaps of an answer that has not come: in EstadosCarga they are a share of its whole column, whatever the line above them says. */
const answerGaps = {
  app: { column: 'ki-message[message-role="assistant"]', first: '.vv-sk', second: '.vv-sk + .vv-sk' },
  drawn: { column: '.gi-f > div', first: '.vv-sk', second: '.vv-sk + .vv-sk' },
  read: ({ column, first, second }, { box }) => ({
    'from the edge of the column to the gaps': box(first).left - box(column).left,
    'from the first gap to the other edge': box(column).right - box(first).right,
    'the second gap, of the first': `${Math.round((100 * box(second).width) / box(first).width)} %`,
  }),
};

/** The bar after the last word of an answer that is being written. */
const lastWord = ({ bar }, { css }) => ({
  'the width of the bar': css(bar, 'width'),
  'its height, in the letters of its line': (parseFloat(css(bar, 'height')) / parseFloat(css(bar, 'fontSize'))).toFixed(2),
  'how far it hangs, in the same': (parseFloat(css(bar, 'verticalAlign')) / parseFloat(css(bar, 'fontSize'))).toFixed(2),
  'its colour': css(bar, 'backgroundColor'),
  'what moves it': css(bar, 'animationName'),
});

boards('chat-8, EstadosCarga · before the first word of an answer', fresh('chat-thinking'), [
  { go: asked('Puedes seguir escribiendo mientras responde'), board: 'EstadosCarga', cell: 'Piensa la IA', within: PANEL, least: 0, measures: answerGaps },
]);
/** The stops in sight in the chat, each by the words it shows, and whether «Pensando…» is seen. */
const stopsInSight = () => {
  const chat = document.querySelector('vv-panel vv-chat');
  const field = chat.querySelector('ki-prompt-input').shadowRoot;
  const seen = (one) => one.checkVisibility() && one.getBoundingClientRect().width > 1;
  return {
    stops: [...field.querySelectorAll('[part="stop"]'), ...chat.querySelectorAll('ki-button')].filter(seen)
      .map((one) => one.textContent.trim()).filter((words) => words === '' || words === 'Detener' || words === 'Parar'),
    thinking: [...field.querySelectorAll('[part="status"]')].some((one) => seen(one) && one.textContent.includes('Pensando')),
  };
};

boards('chat-8, EstadosCarga · an answer as it comes', fresh('chat-live-hold'), [
  { go: async (context) => {
    await asked('Empiezo por la campana')(context);
    assert.equal(await context.browser.execute(() => {
      const caret = document.querySelector('vv-panel ki-message[streaming]')?.shadowRoot.querySelector('[part="caret"]');
      return caret && getComputedStyle(caret).display;
    }), 'none', "Kimen's own mark, on a line under the answer, is not drawn");
    assert.deepEqual(await context.browser.execute(stopsInSight), { stops: ['Detener'], thinking: false }, 'one stop, as Chat draws it');
  }, board: 'EstadosCarga', cell: 'Se escribe a medida que llega', within: PANEL, least: 0,
  measures: { app: { bar: 'ki-markdown >>> [part="content"] > :last-child::after' }, drawn: { bar: '[aria-hidden="true"]:not(svg)' }, read: lastWord } },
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
