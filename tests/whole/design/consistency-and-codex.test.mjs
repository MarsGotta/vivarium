// gdd:consistency-8
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { openConnections, openPart2, waitForCheck, withConsistency } from '../support/consistency.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { pressComprobar } from '../support/norm.mjs';

function phase() {
  const progress = document.querySelector('ki-progress[label="Leyendo contra lo publicado"]');
  const section = progress.closest('section, vv-check-consistency');
  const title = section.firstElementChild;
  const step = title.firstElementChild;
  const css = (node, fields) => fields.map((field) => getComputedStyle(node)[field]);
  return [title.textContent.replace(/\s+/g, ''), progress.hasAttribute('indeterminate'),
    css(section, ['padding', 'rowGap', 'borderTopColor']), css(title, ['columnGap', 'fontSize', 'fontWeight']),
    css(step, ['width', 'height', 'borderRadius', 'backgroundColor', 'color'])];
}

function finding() {
  const badge = [...document.querySelectorAll('ki-badge')].find((item) => item.textContent.trim() === 'Continuidad');
  const card = badge.parentElement.parentElement;
  const css = getComputedStyle(card);
  return [badge.getAttribute('tone'), badge.getAttribute('size'), css.backgroundColor, css.borderRadius,
    css.boxShadow, css.padding, css.rowGap, css.fontSize, css.lineHeight, Boolean(card.querySelector('a'))];
}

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
  test(`consistency-8 · running checks and Codex sign-in in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const drawing = await renderer.render(`${prefix}Comprobar`);
      const expected = await drawing.page.evaluate(phase);
      const expectedFinding = await drawing.page.evaluate(finding);
      await withConsistency({ appearance, failure: 'hold' }, async (browser, fake) => {
        await sizeViewport(browser, 1440, 900);
        await openPart2(browser);
        await pressComprobar(browser);
        await waitForCheck(browser, 'Leyendo contra lo publicado');
        assert.deepEqual(await browser.execute(phase), expected);
        fake.release();
        await waitForCheck(browser, 'contradice una raíz');
        assert.deepEqual(await browser.execute(finding), expectedFinding);
      });

      const states = await renderer.render(`${prefix}EstadosConexiones`);
      const expectedConnection = await states.page.evaluate(connection);
      await withConsistency({ appearance, codex: 'signedOut', failure: 'hold-login' }, async (browser, fake) => {
        await sizeViewport(browser, 1440, 900);
        await openConnections(browser);
        await waitForText(browser, 'Con tu cuenta de ChatGPT');
        await browser.execute(() => document.querySelector('vv-codex-card ki-button').click());
        await waitForText(browser, 'Esperando al navegador');
        assert.deepEqual(await browser.execute(connection), expectedConnection);
        fake.release();
      });
    } finally {
      await renderer.close();
    }
  });
}
