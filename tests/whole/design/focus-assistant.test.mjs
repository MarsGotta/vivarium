// gdd:focus-assistant-2, focus-assistant-3, focus-assistant-7 — Focus mode reads as Foco, FocoAsistente and the cells of
// FocoEstados draw it, in light and dark. The boards write another part and another conversation, so on Foco and on
// FocoAsistente only the words of the chrome are the same.
import { launchApp } from '../support/app.mjs';
import { makeChatSpace } from '../support/chat.mjs';
import { fakeClaude, QUOTE } from '../support/claude-review.mjs';
import { ask, assistant, clickIn, enterFocus, escape, FOCUS, press, seen, TALK } from '../support/focus.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { expandAll, openBranch, openWork, page } from '../support/ui.mjs';

const CARD = `${FOCUS} [role="dialog"]`;
const inFocus = (setup) => async (appearance, work) => {
  const space = makeChatSpace();
  const fake = fakeClaude(setup);
  let app;
  try {
    app = await launchApp(space, { appearance, env: fake.env });
    await openWork(app.browser);
    await expandAll(app.browser);
    await openBranch(app.browser, 'Parte (II)');
    await work({ app, browser: app.browser });
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
};

/** How FocoAsistente sets the name of the model beside the mark: with no button around it. */
const modelName = {
  app: { mark: 'header .vv-copa', name: '#focus-model', chevron: '#focus-model ki-icon' },
  drawn: { mark: 'header .vv-copa', name: 'header button', chevron: 'header button ki-icon' },
  read: ({ mark, name, chevron }, { box, words, css }) => ({
    'from the mark to the name': words(name).left - box(mark).right,
    'from the name to its chevron': box(chevron).left - words(name).right,
    'the chevron': `${css(chevron, 'width')} ${css(chevron, 'color')}`,
  }),
};

/** How Foco draws the key that leaves: the small keycap of the sheet, and the words after it. */
const escapeKey = {
  app: { key: '.focus-bottom .vv-kbd', foot: '.focus-bottom' },
  drawn: { key: '.vv-kbd', foot: '.vv-window > div:last-child' },
  read: ({ key, foot }, { box, words, css }) => ({
    'the key says': key.textContent.trim(),
    'the key is set': ['fontSize', 'fontWeight', 'color', 'borderTopWidth', 'borderBottomWidth', 'borderTopColor', 'borderTopLeftRadius', 'backgroundColor', 'paddingLeft', 'lineHeight']
      .map((name) => css(key, name)).join(' · '),
    'the key is high': box(key).height,
    'from the key to the words': words(foot).left - box(key).right,
  }),
};

boards('E17, E76 · focus mode and its assistant', inFocus({ review: 'chat-prose' }), [
  { go: async ({ browser }) => {
    await enterFocus(browser);
    await seen(browser, ({ mark }) => mark.opacity > 0.5, 'the mark at rest');
  }, board: 'Foco', within: 'body', least: 1, measures: escapeKey },
  { go: async ({ browser }) => {
    await press(browser, TALK);
    await seen(browser, ({ card }) => card !== null, 'the card');
  }, board: 'FocoEstados', cell: 'Al abrirlo por primera vez', within: CARD, drawnWithin: '[data-chosen] [role="dialog"]', least: 4 },
  { go: async ({ browser }) => {
    await escape(browser);
    await page(browser, 'selectBetween', QUOTE, 0, QUOTE, QUOTE.length);
    await press(browser, TALK);
    await seen(browser, ({ card }) => card?.quote === QUOTE, 'the phrase in the card');
  }, board: 'FocoEstados', cell: 'Con una frase seleccionada', within: CARD, drawnWithin: '[data-chosen] [role="dialog"]', least: 2 },
  { go: async ({ browser }) => {
    await ask(browser, 'Arréglalo');
    await seen(browser, ({ card }) => card?.words.includes('Descartar'), 'the change');
  }, board: 'FocoAsistente', within: CARD, drawnWithin: '.vv-foco-c', least: 1, measures: modelName },
  { board: 'FocoEstados', cell: 'Propone un cambio', within: CARD, drawnWithin: '[data-chosen] [role="dialog"]', least: 3 },
]);

boards('E76 · focus mode with no AI', inFocus({ state: 'signedOut' }), [
  { go: async ({ browser }) => {
    await enterFocus(browser);
    await seen(browser, ({ mark }) => mark?.name === 'Sin IA', 'the mark with no AI');
    await press(browser, TALK);
    await seen(browser, ({ offer }) => offer !== null, 'the way to connect one');
  }, board: 'FocoEstados', cell: 'Sin IA conectada', within: `${FOCUS} .offer`, drawnWithin: '[data-chosen] .vv-pop', least: 2 },
]);
