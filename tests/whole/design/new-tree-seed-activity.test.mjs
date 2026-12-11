// gdd:seed-1 — The line above a reply that changed the seed, and the field it marks, match NuevaObraConversacion, light and dark.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { authorSession, click, sendIdea, treeDetails } from '../support/new-tree.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { waitForLibrary } from '../support/ui.mjs';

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
