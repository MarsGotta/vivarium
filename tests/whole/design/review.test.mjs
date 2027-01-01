// gdd:review-8 — The connection cards match ConexionesVacia, Bienvenida and EstadosConexiones, light and dark, and the mark in
// the status bar rests once a review has ended (PropEstado).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { fakeClaude, startReview, waitForRead, waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { makeReviewSpace, openComments } from '../support/review-comments.mjs';
import { installCodex } from '../support/settings.mjs';
import { removeSpace } from '../support/space.mjs';
import { closeWork, eventually, page, waitForLibrary } from '../support/ui.mjs';
import { openConnectionsScreen } from '../support/settings.mjs';

function connectionMeasures() {
  const heading = document.querySelector('main h1');
  const column = heading.parentElement.parentElement;
  const card = column.querySelector('ki-card');
  const action = card.querySelector('ki-button');
  const content = card.firstElementChild;
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  return {
    window: pick(heading.closest('.vv-window'), ['backgroundColor', 'color']),
    heading: pick(heading, ['color', 'fontSize', 'lineHeight', 'fontWeight', 'letterSpacing']),
    column: [column.getBoundingClientRect().width, column.getBoundingClientRect().top, ...pick(column, ['rowGap'])],
    card: [card.getBoundingClientRect().width, card.getBoundingClientRect().top],
    row: pick(content, ['alignItems', 'columnGap']),
    // What Claude's card and Codex's say under their name: what each one does while nothing is connected, and then only how it is reached.
    via: [...column.querySelectorAll('ki-card')].slice(0, 2).map((item) => item.querySelector('.vv-meta').textContent.trim()),
    icon: pick(content.firstElementChild, ['width', 'height', 'borderRadius', 'backgroundColor']),
    button: [action.getAttribute('variant'), action.getAttribute('size')],
    continueAt: [...column.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === 'Continuar').getBoundingClientRect().top,
    // From the note about Codex to the buttons below it, where the drawing has a note.
    afterNote: column.querySelector('ki-alert') && [...column.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === 'Continuar').getBoundingClientRect().top
      - column.querySelector('ki-alert').getBoundingClientRect().bottom,
  };
}

function errorCardMeasures() {
  const card = [...document.querySelectorAll('ki-card')].find((item) => item.textContent.includes('No responde'));
  const heading = card.querySelector('ki-status').parentElement;
  const icon = card.querySelector('ki-icon').parentElement;
  const details = card.firstElementChild;
  const message = card.querySelector('p');
  const action = card.querySelector('ki-button');
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  return {
    details: pick(details, ['rowGap', 'flexDirection']),
    icon: pick(icon, ['width', 'height', 'borderRadius', 'backgroundColor']),
    status: [card.querySelector('ki-status').getAttribute('tone'), ...pick(heading, ['color', 'fontSize', 'columnGap'])],
    body: [message.textContent.trim(), ...pick(message, ['fontSize', 'lineHeight', 'color'])],
    action: [action.textContent.trim(), action.getAttribute('variant'), action.getAttribute('size')],
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`review-8 · the connection cards match the ${appearance} artboards`, async () => {
    const space = makeReviewSpace();
    const fake = fakeClaude({ state: 'signedOut' });
    // The drawing's Codex card is the signed-out one, so the command is on this Mac and not signed in.
    installCodex(fake, 'signedOut');
    const renderer = await artboardRenderer();
    let app;
    try {
      const empty = await renderer.render(`${prefix}ConexionesVacia`);
      const emptyMeasures = await empty.page.evaluate(connectionMeasures);
      const connected = await renderer.render(`${prefix}Bienvenida`);
      const connectedMeasures = await connected.page.evaluate(connectionMeasures);
      const connections = await renderer.render(`${prefix}EstadosConexiones`);
      const error = await connections.page.evaluate(errorCardMeasures);

      app = await launchApp(space, { appearance, env: fake.env });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await waitForLibrary(browser);
      await openConnectionsScreen(browser);
      await waitForText(browser, 'Sin conectar');
      assert.deepEqual(await browser.execute(connectionMeasures), emptyMeasures);
      // Corrected for dictate-1 ("the dictation card states the model's size") and, citing the owner decision of 2026-12-11 and
      // codex-card-1 (ConexionesVacia draws three cards always), for the Codex card: the connections show Claude's card, Codex's
      // and the dictation card, as the drawing's three cards.
      await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-connections ki-card')].map((card) => card.querySelector('strong').textContent.replace(/\s+/g, ' ').trim())),
        (cards) => JSON.stringify(cards) === JSON.stringify(['Claude', 'Codex', 'Dictado local · opcional']), { message: 'the three cards' });
      await page(browser, 'click', 'Conectar');
      await waitForText(browser, 'Conectada · author@example.test');
      // Corrected for codex-card-1 (owner decision of 2026-12-11: three cards always): the app used to stand in for the drawn Codex card
      // with a fixed height; now the card is real. The drawing's dictation card is the one in progress, which is taller than the
      // offered one the app shows here, so the buttons' own height is not compared: their distance from the note is.
      assert.deepEqual({ ...(await browser.execute(connectionMeasures)), continueAt: 0 }, { ...connectedMeasures, continueAt: 0 });
      await page(browser, 'click', 'Continuar');
      // «Revisar» is a panel beside the part since 24 December 2026 (Revisar.dc.html, norm-check-panel.test.mjs); what stops a
      // reading is held to EstadosRevision.dc.html in consistency-and-codex.test.mjs. PropEstado: the mark rests when it ends.
      await openComments(browser);
      await startReview(browser);
      await waitForRead(browser);
      assert.equal(await browser.execute(() => document.querySelector('vv-status-bar svg.vv-copa').getAttribute('data-st')), null);

      await closeWork(browser);
      fake.set('error', 'success');
      await openConnectionsScreen(browser);
      await waitForText(browser, 'No responde');
      await eventually(() => browser.execute(() => [...document.querySelectorAll('ki-card')].some((card) => card.textContent.includes('No responde') && card.querySelector('ki-button'))),
        Boolean, { message: 'the card of the connection that does not answer, whole' });
      assert.deepEqual(await browser.execute(errorCardMeasures), error);
    } finally {
      await app?.close();
      await renderer.close();
      fake.close();
      removeSpace(space);
    }
  });
}
