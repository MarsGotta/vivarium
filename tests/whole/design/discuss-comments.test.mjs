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

// MenusEscribir draws the comment box under the fragment (owner decision of 2026-12-11: match the canvas).
function commentBox(selector) {
  const box = document.querySelector(selector);
  const css = getComputedStyle(box);
  const field = getComputedStyle(box.querySelector('textarea'));
  return {
    box: [box.getBoundingClientRect().width, css.paddingTop, css.paddingLeft, css.rowGap, css.borderRadius, css.backgroundColor, css.boxShadow],
    field: [field.borderTopWidth, field.borderTopColor, field.borderRadius, field.paddingTop, field.paddingLeft, field.fontSize, field.lineHeight, box.querySelector('textarea').rows],
    actions: [getComputedStyle(box.lastElementChild).columnGap, ...[...box.lastElementChild.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size')])],
  };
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
      const menus = await renderer.render(`${prefix}MenusEscribir`, { height: 1800 });
      const drawnBox = await menus.page.evaluate(commentBox, '.st-cell:has(textarea[aria-label="Comentario"]) .vv-pop');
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
      assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('ki-dialog[open] ki-checkbox')].map((item) => item.checked)), [true, true, true, true, false]); // Owner decision of 2026-12-11: the norm lens is left to the check, as drawn.
      await page(browser, 'click', 'Cancelar', 'dialog');
      assert.equal(await page(browser, 'selectWord', 2, 'quedo'), true);
      await eventually(() => page(browser, 'find', 'Comentar', 'editor'), (matches) => matches.length > 0, { message: 'Comentar on the selection' });
      await page(browser, 'click', 'Comentar', 'editor');
      await waitForText(browser, 'Enviar a la IA', 'editor');
      assert.deepEqual(await browser.execute(commentBox, 'vv-comment-box .box'), drawnBox);
      assert.equal(await browser.execute(() => document.querySelector('vv-comment-panel textarea')), null, 'the form is not in the panel');
      assert.equal(await browser.execute(() => [...document.querySelectorAll('aside[aria-label="Panel"] [role="tab"]')].find((tab) => tab.getAttribute('aria-current') === 'page')?.textContent.trim().replace(/\d+$/, '')), 'Comentarios', 'the panel stays on its tab');
      const under = await browser.execute(() => {
        const box = document.querySelector('vv-comment-box .box').getBoundingClientRect();
        const mark = document.querySelector('.ProseMirror .vv-select');
        return { top: box.top, bottom: mark ? mark.getBoundingClientRect().bottom : null };
      });
      assert.notEqual(under.bottom, null, 'the fragment stays highlighted');
      assert.ok(under.top >= under.bottom, 'the box opens under the fragment');
    } finally {
      await app?.close();
      await renderer.close();
      fake.close();
      removeSpace(space);
    }
  });
}
