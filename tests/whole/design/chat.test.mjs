// gdd:chat-8
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { openComments } from '../support/review-comments.mjs';
import { removeSpace } from '../support/space.mjs';
import { makeChatSpace } from '../support/chat.mjs';
import { page } from '../support/ui.mjs';

function measures() {
  const panel = document.querySelector('aside.chat-open, aside[aria-label="Chat"]');
  const nav = panel.querySelector('nav');
  const textarea = panel.querySelector('textarea');
  const card = [...panel.querySelectorAll('p.vv-eyebrow')].find((item) => item.textContent.startsWith('Propuesta')).parentElement;
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  return {
    panel: [panel.getBoundingClientRect().width, ...pick(panel, ['backgroundColor', 'borderLeftColor'])],
    list: [nav.getBoundingClientRect().width, ...pick(nav, ['paddingTop', 'paddingLeft', 'borderRightColor'])],
    composer: pick(textarea.parentElement, ['backgroundColor', 'borderTopColor', 'borderRadius', 'rowGap', 'paddingTop']),
    card: pick(card, ['backgroundColor', 'borderTopColor', 'borderRadius', 'rowGap', 'paddingTop']),
    actions: [...card.querySelectorAll('ki-button')].map((button) => [button.getAttribute('variant'), button.getAttribute('size')]),
  };
}

function thinkingMeasures() {
  const spinner = document.querySelector('vv-chat ki-progress, .st-frame ki-progress');
  const composer = document.querySelector('vv-chat-composer .composer, .st-frame .st-composer');
  const css = getComputedStyle(spinner);
  const input = getComputedStyle(composer);
  const stop = composer.querySelector('ki-button');
  return {
    spinner: [spinner.getAttribute('shape'), css.getPropertyValue('--ki-progress-circular-size').trim(),
      css.getPropertyValue('--ki-progress-circular-track-width').trim(), getComputedStyle(spinner.parentElement).columnGap],
    composer: [input.backgroundColor, input.borderRadius, input.columnGap, input.paddingTop],
    stop: [stop.getAttribute('variant'), stop.getAttribute('size')],
  };
}

function noticeMeasures(state) {
  const panel = document.querySelector('vv-chat') ?? document;
  if (state === 'error') {
    const icon = panel.querySelector('ki-icon[name="circle-alert"]');
    const row = getComputedStyle(icon.parentElement);
    const button = icon.parentElement.querySelector('ki-button');
    return [getComputedStyle(icon).color, row.color, row.columnGap, button.getAttribute('variant'), button.getAttribute('size')];
  }
  const alert = panel.querySelector(`ki-alert[tone="${state}"]`);
  if (state === 'warning') return [alert.getAttribute('tone'), alert.getAttribute('heading')];
  const composer = panel.querySelector('.composer, .st-frame:has(ki-alert[tone="danger"]) .st-composer');
  const input = getComputedStyle(composer);
  const button = alert.querySelector('ki-button');
  return [alert.getAttribute('heading'), button.getAttribute('variant'), button.getAttribute('size'),
    input.backgroundColor, input.borderTopColor, composer.querySelector('ki-icon-button').disabled];
}

async function send(browser, text) {
  await (await browser.$('vv-chat textarea')).setValue(text);
  await page(browser, 'click', 'Enviar', 'panel');
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`chat-8 · chat panel and proposal card match the ${appearance} artboard`, async () => {
    const space = makeChatSpace();
    const fake = fakeClaude({ review: 'chat-documents' });
    const renderer = await artboardRenderer();
    let app;
    try {
      const drawing = await renderer.render(`${prefix}Chat`);
      const expected = await drawing.page.evaluate(measures);
      const states = await renderer.render(`${prefix}EstadosChat`, { height: 1380 });
      const thinking = await states.page.evaluate(thinkingMeasures);
      const error = await states.page.evaluate(noticeMeasures, 'error');
      const limit = await states.page.evaluate(noticeMeasures, 'warning');
      const disconnected = await states.page.evaluate(noticeMeasures, 'danger');
      app = await launchApp(space, { appearance, env: fake.env });
      await sizeViewport(app.browser, 1440, 900);
      await openComments(app.browser);
      await page(app.browser, 'click', 'Chat', 'panel');
      await waitForText(app.browser, 'Nueva conversación', 'panel');
      await send(app.browser, '¿Cómo podría Theo descubrir el plan?');
      await waitForText(app.browser, 'Leyendo:', 'panel');
      assert.deepEqual(await app.browser.execute(thinkingMeasures), thinking);
      fake.finish();
      await waitForText(app.browser, 'Editar', 'panel');
      assert.deepEqual(await app.browser.execute(measures), expected);
      assert.equal(await app.browser.execute(() => document.querySelector('vv-chat ki-icon[name="mic"]') !== null), false);
      fake.set('connected', 'chat-error');
      await send(app.browser, '¿Cómo termina?');
      await waitForText(app.browser, 'La respuesta se cortó.', 'panel');
      assert.deepEqual(await app.browser.execute(noticeMeasures, 'error'), error);

      fake.set('connected', 'chat-limit');
      await page(app.browser, 'click', 'Reintentar', 'panel');
      await waitForText(app.browser, 'Límite de uso de Claude', 'panel');
      assert.deepEqual(await app.browser.execute(noticeMeasures, 'warning'), limit);

      fake.set('connected', 'chat-disconnected');
      await page(app.browser, 'click', 'Reintentar', 'panel');
      await waitForText(app.browser, 'Conecta una IA para escribir aquí', 'panel');
      assert.deepEqual(await app.browser.execute(noticeMeasures, 'danger'), disconnected);
    } finally {
      await app?.close();
      await renderer.close();
      fake.close();
      removeSpace(space);
    }
  });
}
