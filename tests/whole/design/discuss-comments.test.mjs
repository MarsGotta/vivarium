// gdd:discuss-1, discuss-2, discuss-3, discuss-4
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { fakeClaude, goToReview, QUOTE, waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeReviewSpace, openComments, reviewComment, seedComments } from '../support/review-comments.mjs';
import { bytes, removeSpace, splitBranch } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

function buttons(selector) {
  const group = document.querySelector(selector);
  return [getComputedStyle(group).columnGap, ...[...group.querySelectorAll('ki-button')].filter((button) => button.getClientRects().length).map((button) =>
    [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size')])];
}

function conversation(selector) {
  const thread = document.querySelector(selector);
  const css = getComputedStyle(thread);
  const card = getComputedStyle(thread.parentElement);
  return [css.paddingLeft, css.borderLeftWidth, css.borderLeftColor, css.rowGap, css.fontSize, css.lineHeight,
    card.backgroundColor, card.borderTopColor, card.borderRadius, card.paddingTop, card.rowGap,
    [...thread.querySelectorAll('strong')].map((name) => name.textContent.trim())];
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`discussion uses the ${appearance} review artboards`, async () => {
    const space = makeReviewSpace();
    const fake = fakeClaude();
    const renderer = await artboardRenderer();
    let app;
    try {
      const revision = await renderer.render(`${prefix}Revision`);
      const labels = await revision.page.evaluate(buttons, '[aria-label="Filtrar por etiqueta"]');
      const states = await renderer.render(`${prefix}EstadosRevision`, { height: 2200 });
      const statuses = await states.page.evaluate(buttons, 'ki-button-group[label="Estado"]');
      const expected = await states.page.evaluate(conversation, '.st-card div[style*="border-left"][style*="gap: 6px"]');
      const actions = await states.page.evaluate(buttons, '.st-card:has(div[style*="border-left"][style*="gap: 6px"]) > :last-child');
      const own = await states.page.evaluate(buttons, '.st-cell:nth-child(3) .st-card:nth-child(2) div:last-child');
      const { body } = splitBranch(bytes(space, PART_2));
      seedComments(space, [
        reviewComment(body, QUOTE, { label: 'oficio', proposal: 'Iris se subió el cuello.', proposalUpdated: true, thread: [
          { author: 'author', text: 'No, Iris todavía no lo sabe.', at: '2026-12-09T12:00:00Z' },
          { author: 'ai', text: 'Entonces que no mire el abrigo.', at: '2026-12-09T12:01:00Z' },
        ] }),
        ...['continuidad', 'norma', 'voz'].map((label) => reviewComment(body, QUOTE, { label, status: 'rejected' })),
      ]);
      app = await launchApp(space, { appearance, env: fake.env });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openComments(browser);
      await waitForText(browser, 'Propuesta actualizada', 'panel');
      await waitForText(browser, 'Responder', 'panel');
      assert.deepEqual(await browser.execute(conversation, '.review-thread'), expected);
      assert.deepEqual(await browser.execute(buttons, 'vv-comment-actions .review-actions'), actions);
      const actualLabels = await browser.execute(buttons, '[aria-label="Filtrar por etiqueta"]');
      assert.deepEqual(actualLabels.slice(0, labels.length), labels);
      assert.deepEqual(await browser.execute(buttons, 'ki-button-group[label="Estado"]'), statuses);

      await goToReview(browser);
      assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('ki-dialog[open] ki-checkbox')].map((item) => item.checked)), Array(5).fill(true));
      await page(browser, 'click', 'Cancelar', 'dialog');
      assert.equal(await page(browser, 'selectWord', 2, 'quedo'), true);
      await eventually(() => page(browser, 'find', 'Comentar', 'editor'), (matches) => matches.length > 0, { message: 'Comentar on the selection' });
      await page(browser, 'click', 'Comentar', 'editor');
      await waitForText(browser, 'Enviar a la IA', 'panel');
      assert.deepEqual(await browser.execute(buttons, '.review-note-actions'), own);
    } finally {
      await app?.close();
      await renderer.close();
      fake.close();
      removeSpace(space);
    }
  });
}
