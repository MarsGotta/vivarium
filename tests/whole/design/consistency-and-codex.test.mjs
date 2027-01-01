// gdd:consistency-8 — The readings of «Revisar» while they are made, what they find and what stops them look as the cells of
// EstadosRevision.dc.html draw them (E35, E45, E50, E06), and signing in to Codex as EstadosConexiones.dc.html does.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { goToReview, pressRead, readingRows, showComments, waitForNotice, waitForRead, waitForText } from '../support/claude-review.mjs';
import { openConnections, openPart2, withConsistency } from '../support/consistency.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { boards, piece } from '../support/same-words.mjs';
import { eventually } from '../support/ui.mjs';

const PANEL = 'vv-review-panel > *';

const reading = (options) => (appearance, work) => withConsistency({ appearance, ...options }, (browser, fake) => work({ browser, fake }));

async function open({ browser }) {
  await sizeViewport(browser, 1440, 900);
  await openPart2(browser);
  await goToReview(browser);
}

boards('consistency-8, E35 · the part being read', reading({ failure: 'hold-craft' }), [
  { go: async (context) => {
    await open(context);
    await context.browser.execute(() => [...document.querySelectorAll('vv-review-readings ki-checkbox')]
      .find((box) => box.textContent.trim() === 'Corrección').shadowRoot.querySelector('input').click());
    await pressRead(context.browser);
    await eventually(() => readingRows(context.browser), (lines) => /Escritura Claude leyendo…/.test(lines[1]), { message: 'the second reading under way' });
  }, board: 'EstadosRevision', cell: 'E35 · La IA está leyendo la parte', within: PANEL, least: 9,
    // Only a blank stands between a reading's name and the model that makes it.
    pieces: [piece('the model after the name', '.vv-review-line strong + .vv-meta', '[data-chosen] b + .vv-meta', ['after'],
      ['.vv-review-line strong', '[data-chosen] b'])] },
]);

boards('consistency-8, E45 · a contradiction with a root', reading({}), [
  { go: async (context) => {
    await open(context);
    await pressRead(context.browser);
    await waitForRead(context.browser);
    await showComments(context.browser);
    await eventually(() => context.browser.execute(() => document.querySelectorAll('vv-comment-card').length), (count) => count === 2, { message: 'the comments' });
  }, board: 'EstadosRevision', cell: 'E45 · Contradicción con una raíz', within: 'vv-comment-card', least: 2,
    but: { Responder: 'Revision.dc.html, the whole screen, draws the small button on a card without a thread' } },
]);

boards('consistency-8, E50 · the model that reviews is down', reading({ codex: 'signedOut', failure: 'hold' }), [
  { go: async (context) => {
    await open(context);
    await pressRead(context.browser);
    await waitForNotice(context.browser, 'Esta vez redacta y revisa el mismo modelo');
  }, board: 'EstadosRevision', cell: 'E50 · El modelo que revisa está caído', within: PANEL, least: 2,
    // The dark twin of the board does not give Kimen's own face to the Kimen pieces, as the light one does.
    ignoring: ['family'] },
]);

boards('consistency-8, E06 · the usage limit while it reads', reading({ failure: 'limit-craft' }), [
  { go: async (context) => {
    await open(context);
    await pressRead(context.browser);
    await waitForNotice(context.browser, 'La lectura se detuvo en Escritura');
  }, board: 'EstadosRevision', cell: 'E06 · Límite de uso mientras lee', within: PANEL, least: 2, ignoring: ['family'] },
]);

function connection() {
  const status = [...document.querySelectorAll('ki-status')].find((item) => item.parentElement.textContent.includes('Esperando al navegador'));
  const card = status.closest('ki-card');
  const icon = card.querySelector('ki-icon');
  const button = card.querySelector('ki-button');
  const css = (node, fields) => fields.map((field) => getComputedStyle(node)[field]);
  return [status.getAttribute('tone'), icon.getAttribute('name'),
    css(icon.parentElement, ['backgroundColor', 'width', 'height', 'borderRadius']),
    css(card.querySelector('p'), ['fontSize', 'lineHeight', 'color']),
    button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size')];
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`consistency-8 · Codex sign-in in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const states = await renderer.render(`${prefix}EstadosConexiones`);
      const expected = await states.page.evaluate(connection);
      await withConsistency({ appearance, codex: 'signedOut', failure: 'hold-login' }, async (browser, fake) => {
        await sizeViewport(browser, 1440, 900);
        await openConnections(browser);
        await waitForText(browser, 'Con tu cuenta de ChatGPT');
        await browser.execute(() => document.querySelector('vv-codex-card ki-button').click());
        await waitForText(browser, 'Esperando al navegador');
        assert.deepEqual(await browser.execute(connection), expected);
        fake.release();
      });
    } finally {
      await renderer.close();
    }
  });
}
