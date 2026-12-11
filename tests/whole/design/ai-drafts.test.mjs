// gdd:drafts-6
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { SECOND, requestDraft, withDrafts } from '../support/ai-drafts.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { page } from '../support/ui.mjs';

function measures() {
  const block = document.querySelector('section[aria-label="Borrador de la IA"]');
  const [header, prose, actions] = block.children;
  const [title, note] = header.children;
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  return {
    block: pick(block, ['backgroundColor', 'borderTopColor', 'borderTopStyle', 'borderTopWidth', 'borderRadius']),
    header: pick(header, ['paddingTop', 'paddingLeft', 'rowGap', 'borderBottomStyle', 'borderBottomColor']),
    title: pick(title, ['columnGap']),
    note: [note.children.length, ...pick(note, ['display', 'columnGap', 'color', 'fontSize', 'lineHeight'])],
    prose: pick(prose, ['paddingTop', 'paddingLeft', 'paddingBottom', 'color']),
    actions: [...pick(actions, ['columnGap', 'paddingLeft', 'paddingBottom']),
      ...[...actions.querySelectorAll('ki-button')].map((button) => [button.getAttribute('variant'), button.getAttribute('size')])],
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`drafts-6 · the marked block matches the ${appearance} artboard`, async () => {
    const renderer = await artboardRenderer();
    try {
      const drawing = await renderer.render(`${prefix}Borrador`);
      const expected = await drawing.page.evaluate(measures);
      await withDrafts(async (browser, _space, fake) => {
        await sizeViewport(browser, 1440, 900);
        await page(browser, 'caret', 0, 'end');
        await requestDraft(browser);
        fake.set('connected', 'draft-second');
        await page(browser, 'click', 'Pedir otra versión', 'editor');
        await waitForText(browser, SECOND, 'editor');
        await waitForText(browser, 'Versión 2 de 2', 'editor');
        assert.deepEqual(await browser.execute(measures), expected);
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
