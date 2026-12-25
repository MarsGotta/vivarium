// gdd:discuss-1, discuss-2, discuss-3, discuss-4 — Commenting a fragment looks as MenusEscribir.dc.html draws it, in light and
// dark: the box opens under the fragment and the panel stays where it was. The thread, the chips and what is done with a comment
// are held to Revision.dc.html and EstadosRevision.dc.html in review-comments.test.mjs.
import assert from 'node:assert/strict';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { makeReviewSpace, openComments } from '../support/review-comments.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const commenting = async (appearance, work) => {
  const space = makeReviewSpace();
  const fake = fakeClaude();
  let app;
  try {
    app = await launchApp(space, { appearance, env: fake.env });
    await openComments(app.browser);
    await work({ app, browser: app.browser, space });
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
};

async function openBox({ browser }) {
  assert.equal(await page(browser, 'selectWord', 2, 'quedo'), true);
  await eventually(() => page(browser, 'find', 'Comentar', 'editor'), (matches) => matches.length > 0, { message: 'Comentar on the selection' });
  await page(browser, 'click', 'Comentar', 'editor');
  await waitForText(browser, 'Enviar a la IA', 'editor');
  assert.equal(await browser.execute(() => document.querySelector('vv-comment-panel textarea')), null, 'the form is not in the panel');
  assert.equal(await browser.execute(() => [...document.querySelectorAll('aside[aria-label="Panel"] [role="tab"]')]
    .find((tab) => tab.getAttribute('aria-current') === 'page')?.textContent.trim().replace(/\d+$/, '')), 'Comentarios', 'the panel stays on its tab');
  const under = await browser.execute(() => ({
    top: document.querySelector('vv-comment-box .box').getBoundingClientRect().top,
    bottom: document.querySelector('.ProseMirror .vv-select')?.getBoundingClientRect().bottom ?? null,
    wide: document.querySelector('vv-comment-box .box').getBoundingClientRect().width,
  }));
  assert.notEqual(under.bottom, null, 'the fragment stays highlighted');
  assert.ok(under.top >= under.bottom, 'the box opens under the fragment');
  assert.equal(under.wide, 324, 'as wide as MenusEscribir.dc.html draws it');
  await checkContrast(browser, 'the comment box', ['Solo para mí', 'Enviar a la IA']);
}

boards('discuss-1 · commenting a fragment', commenting, [
  { go: openBox, board: 'MenusEscribir', cell: 'Comentar un fragmento', within: 'vv-comment-box .box', least: 2 },
]);
