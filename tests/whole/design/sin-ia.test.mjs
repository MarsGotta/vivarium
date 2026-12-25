// gdd:chat-8 — Writing with no AI connected reads as SinIA draws it, in light and dark: the actions over a selection and
// what the panel says.
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { fakeClaude, QUOTE } from '../support/claude-review.mjs';
import { makeChatSpace } from '../support/chat.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const withoutAi = async (appearance, work) => {
  const space = makeChatSpace();
  const fake = fakeClaude({ state: 'missing' });
  let app;
  try {
    app = await launchApp(space, { appearance, env: fake.env });
    await openPart(app.browser);
    await work({ app, browser: app.browser });
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
};

boards('chat-8 · writing with no AI', withoutAi, [
  { go: async ({ browser }) => {
    await page(browser, 'selectBetween', QUOTE, 0, QUOTE, QUOTE.length);
    await eventually(() => browser.execute(() => document.querySelector('vv-selection-bar [role="toolbar"]')?.checkVisibility()), Boolean, { message: 'the actions over the selection' });
  }, board: 'SinIA', within: 'vv-selection-bar > *', drawnWithin: '[role="toolbar"][aria-label="Acciones sobre la selección"]', least: 3 },
  // The panel says «Escribes sin IA», as E60, EstadosChat and ChatVentanaEstados have it, where this screen says «El chat
  // necesita una IA»: of the panel only its tabs are the same words.
  { board: 'SinIA', within: 'vv-panel > *', drawnWithin: 'aside[aria-label="Panel"]', least: 2 },
]);
