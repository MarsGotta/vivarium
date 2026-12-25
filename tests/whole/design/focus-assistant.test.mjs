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

boards('E17, E76 · focus mode and its assistant', inFocus({ review: 'chat-prose' }), [
  { go: async ({ browser }) => {
    await enterFocus(browser);
    await seen(browser, ({ mark }) => mark.opacity > 0.5, 'the mark at rest');
  }, board: 'Foco', within: 'body', least: 1 },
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
  }, board: 'FocoAsistente', within: CARD, drawnWithin: '.vv-foco-c', least: 1 },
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
