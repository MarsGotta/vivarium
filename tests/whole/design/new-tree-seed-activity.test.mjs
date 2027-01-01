// gdd:seed-1, E75 — The line above a reply that changed the seed, the field it marks, the thread and its composer match
// NuevaObraConversacion, and the wait for a reply what EstadosCarga draws while the AI thinks, light and dark.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { authorSession, click, sendIdea, treeDetails } from '../support/new-tree.mjs';
import { boards } from '../support/same-words.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { waitForLibrary } from '../support/ui.mjs';
import { slow } from '../support/waits.mjs';

/** The conversation of a new tree, open and with nothing said in it yet. */
const conversing = async (appearance, work) => {
  const space = makeSpace();
  const session = authorSession('connected');
  let app;
  try {
    app = await session.launch(space, space, appearance);
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await waitForLibrary(browser);
    await treeDetails(browser);
    await click(browser, 'Continuar a la conversación');
    await work({ browser });
  } finally {
    await app?.close();
    session.close();
    removeSpace(space);
  }
};

/** The box the author writes in: its words over its foot, with who answers at the left and the two buttons together at the right. */
const composer = {
  app: { box: '.composer >>> [part~="field"]', field: '.composer >>> textarea', who: '.composer .vv-meta', mic: '.composer vv-dictate-button', send: '.composer >>> [part~="send"]' },
  drawn: { box: 'div:has(> textarea)', field: 'textarea', who: 'textarea + div .vv-meta', mic: '[label="Dictar"]', send: '[label="Enviar"]' },
  read: ({ box: paper, field, who, mic, send }, { box, words, css }) => ({
    'where the words start': box(field).left + parseFloat(css(field, 'paddingLeft')) - box(paper).left,
    'over the words': box(field).top + parseFloat(css(field, 'paddingTop')) - box(paper).top,
    'where who answers starts': words(who).left - box(paper).left,
    'from «Dictar» to «Enviar»': box(send).left - box(mic).right,
    'from «Enviar» to the edge': box(paper).right - box(send).right,
    'how high the box is': box(paper).height,
  }),
};

boards('seed-1, E75 · the thread, its composer and the wait for a reply', conversing, [
  { go: async ({ browser }) => { await slow(browser, 'discuss_tree', 12_000); sendIdea(browser).catch(() => undefined); },
    board: 'EstadosCarga', cell: 'Piensa la IA', within: 'vv-new-tree vv-thinking', least: 1 },
  { go: ({ browser }) => waitForText(browser, 'Semilla actualizada'), board: 'NuevaObraConversacion', within: 'vv-new-tree .dialogue', drawnWithin: 'main', least: 3, measures: composer },
]);

/** The line and the marked field as the page draws them. Sent to the page as plain source. */
function measure() {
  const look = (el) => {
    const css = getComputedStyle(el);
    return { color: css.color, background: css.backgroundColor, radius: css.borderTopLeftRadius, fontSize: css.fontSize, fontWeight: css.fontWeight, lineHeight: css.lineHeight };
  };
  const line = [...document.querySelectorAll('span.vv-meta')].find((span) => span.textContent.includes('Semilla actualizada'));
  const icon = line.querySelector('ki-icon');
  const mark = document.querySelector('textarea.changed') ?? [...document.querySelectorAll('.vv-add')].find((item) => item.textContent.includes('Qué está dispuesta'));
  const first = line.getBoundingClientRect();
  return {
    text: line.textContent.trim(), line: look(line), gap: getComputedStyle(line).columnGap,
    icon: [icon.getAttribute('name'), getComputedStyle(icon).width, getComputedStyle(icon).height, getComputedStyle(icon).color],
    mark: look(mark), height: Math.round(first.height),
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`seed-1 · the line and the marked field match ${prefix}NuevaObraConversacion`, async () => {
    const space = makeSpace();
    const session = authorSession('connected');
    const renderer = await artboardRenderer();
    let app;
    try {
      app = await session.launch(space, space, appearance);
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await waitForLibrary(browser);
      await treeDetails(browser);
      await click(browser, 'Continuar a la conversación');
      await sendIdea(browser);
      await waitForText(browser, 'Semilla actualizada');
      const drawing = await renderer.render(`${prefix}NuevaObraConversacion`);
      const [mine, drawn] = [await browser.execute(measure), await drawing.page.evaluate(measure)];
      // The artboard's seed marks a span of the paragraph and the app marks the field whole: what is compared is the mark's look.
      assert.deepEqual(mine, drawn);
    } finally {
      await app?.close();
      await renderer.close();
      session.close();
      removeSpace(space);
    }
  });
}
