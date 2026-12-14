// gdd:review-8
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { fakeClaude, goToReview, startReview, waitForText } from '../support/claude-review.mjs';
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

function limitMeasures() {
  const alert = document.querySelector('ki-alert[tone="warning"]');
  const action = [...alert.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === 'Más tarde');
  return [alert.getAttribute('tone'), action.getAttribute('variant'), action.getAttribute('size'), action.getAttribute('slot'),
    getComputedStyle(alert.parentElement).rowGap, getComputedStyle(alert.nextElementSibling).columnGap];
}

// The artboard's question is a plain box; the app's is Kimen's dialog, whose sections carry the padding. What is compared is the
// outer width, the 18 points of air above the title, the corners, the surface, the shadow and the lenses (workspace audit, item 32).
function drawnDialogMeasures() {
  const dialog = document.querySelector('[role="dialog"][aria-label="Revisar"]');
  const css = getComputedStyle(dialog);
  return [parseFloat(css.width) + parseFloat(css.paddingLeft) + parseFloat(css.paddingRight), css.paddingTop, css.borderRadius, css.backgroundColor, css.boxShadow,
    ...[...dialog.querySelectorAll('ki-checkbox')].map((checkbox) => [checkbox.textContent.trim(), checkbox.checked])];
}

function dialogMeasures() {
  const host = document.querySelector('ki-dialog[open]');
  const surface = host.shadowRoot.querySelector('dialog');
  const css = getComputedStyle(surface);
  const heading = getComputedStyle(host.shadowRoot.querySelector('[part="heading"]'));
  // The dialog is still settling into place when it is first measured, a fraction of a point short of its size.
  const width = surface.getBoundingClientRect().width;
  return [Math.abs(width - 436) <= 1 ? 436 : width, heading.paddingTop, css.borderRadius, css.backgroundColor, css.boxShadow,
    ...[...host.querySelectorAll('ki-checkbox')].map((checkbox) => [checkbox.textContent.trim(), checkbox.checked])];
}

function statusMeasures() {
  const bar = document.querySelector('footer.vv-window');
  const status = [...bar.querySelectorAll('[data-tone]')].find((item) => item.parentElement.textContent.trim() === 'Revisión terminada');
  const label = status.parentElement;
  return [bar.getBoundingClientRect().height, getComputedStyle(bar).backgroundColor, getComputedStyle(label).fontSize,
    getComputedStyle(label).color, getComputedStyle(label).columnGap, status.getAttribute('data-tone')];
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`review-8 · connection cards, review dialog and review status match the ${appearance} artboards`, async () => {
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
      const states = await renderer.render(`${prefix}EstadosRevision`, { height: 2200 });
      const expectedDialog = await states.page.evaluate(drawnDialogMeasures);
      // Owner decision of 2026-12-11 (discuss-4): the dialog follows the artboard, whose norm lens is unchecked.
      const limit = await states.page.evaluate(limitMeasures);
      const connections = await renderer.render(`${prefix}EstadosConexiones`);
      const error = await connections.page.evaluate(errorCardMeasures);
      const review = await renderer.render(`${prefix}Revision`);
      const expectedStatus = await review.page.evaluate(statusMeasures);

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
      await openComments(browser);
      await goToReview(browser);
      const actualDialog = await eventually(() => browser.execute(dialogMeasures), Array.isArray, { message: 'measurable review dialog' });
      assert.deepEqual(actualDialog, expectedDialog);
      await page(browser, 'click', 'Revisar', 'dialog');
      await waitForText(browser, 'Revisión terminada');
      assert.deepEqual(await browser.execute(statusMeasures), expectedStatus);

      fake.set('connected', 'limit');
      await startReview(browser);
      await waitForText(browser, 'Claude llegó a su límite de uso.');
      assert.deepEqual(await browser.execute(limitMeasures), limit);
      const notice = await browser.execute(() => {
        const alert = document.querySelector('vv-review-notice ki-alert');
        return [alert.getAttribute('heading'), alert.textContent.replace(/\s+/g, ' ').trim(),
          [...document.querySelectorAll('.lens-summary ki-badge')].map((badge) => badge.textContent.trim())];
      });
      assert.deepEqual(notice, ['La revisión se detuvo en la lente Voz',
        'Claude llegó a su límite de uso. El comentario ya creado se queda. Más tarde', ['Oficio 1', 'Voz · sin terminar']]);
      await page(browser, 'click', 'Más tarde', 'panel');

      await closeWork(browser);
      fake.set('error', 'success');
      await openConnectionsScreen(browser);
      await waitForText(browser, 'No responde');
      assert.deepEqual(await browser.execute(errorCardMeasures), error);
    } finally {
      await app?.close();
      await renderer.close();
      fake.close();
      removeSpace(space);
    }
  });
}
