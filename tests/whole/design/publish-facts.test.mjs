// gdd:publish-facts-1 — The line about facts that go from draft to firm stands under «Al marcarla» as Publicar.dc.html (and its Oscuro
// twin) draws it. The drawing names the facts of an invented chapter, so the sentence itself is the app's, and it is held to the look of
// the line under it, which the drawing draws the same way.
import assert from 'node:assert/strict';
import { launchApp } from '../support/app.mjs';
import { commentsOf, openDialogFromTitleBar, openPart2, publishEnv } from '../support/publish.mjs';
import { makeFactsSpace } from '../support/publish-facts.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const SENTENCE = '2 hechos que salen de esta parte pasan de borrador a firmes: Nora Vance sabe de Las cartas; Las cartas.';

const inPart = async (appearance, work) => {
  const space = makeFactsSpace({ comments: commentsOf(2) });
  const app = await launchApp(space, { appearance, env: publishEnv() });
  try {
    await openPart2(app.browser);
    await work({ app, browser: app.browser, space });
  } finally {
    await app.close();
    removeSpace(space);
  }
};

const open = async ({ browser }) => {
  await openDialogFromTitleBar(browser);
  const lines = await eventually(() => browser.execute(() => {
    const look = (line) => {
      const css = getComputedStyle(line);
      return { text: line.textContent.trim(), looks: [css.fontSize, css.fontWeight, css.lineHeight, css.color, css.columnGap, line.getBoundingClientRect().left] };
    };
    const [facts, close] = ['.facts-line', '.close-line'].map((name) => document.querySelector(`ki-dialog ${name}`));
    return facts && close ? { facts: look(facts), close: look(close) } : null;
  }), Boolean, { message: 'the two lines under «Al marcarla»' });
  assert.equal(lines.facts.text, SENTENCE);
  assert.deepEqual(lines.facts.looks, lines.close.looks, 'the line about facts is set as the one about the close');
};

boards('publish-facts-1 · the facts line of the publish dialog', inPart, [
  { go: open, board: 'Publicar', within: 'ki-dialog .marking-box', drawnWithin: '[role="dialog"] > div:nth-of-type(3)', least: 2 },
]);
