// gdd:chat-8
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { openComments } from '../support/review-comments.mjs';
import { removeSpace } from '../support/space.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { page } from '../support/ui.mjs';

function measures() {
  const panel = document.querySelector('aside.chat-open, aside[aria-label="Chat"]');
  const nav = panel.querySelector('nav');
  const box = panel.querySelector('vv-chat-composer .composer') ?? panel.querySelector('textarea').parentElement;
  const message = panel.querySelector('ki-message[message-role="user"]');
  const bubble = message ? message.shadowRoot.querySelector('.user') : [...panel.querySelectorAll('div')].find((item) => item.style.alignSelf === 'flex-end');
  const card = [...panel.querySelectorAll('p.vv-eyebrow')].find((item) => item.textContent.startsWith('Propuesta')).parentElement;
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  const active = nav.querySelector('a.vv-row[aria-current="page"]');
  return {
    row: [...pick(active, ['fontSize', 'fontWeight', 'rowGap', 'paddingTop', 'paddingLeft']), ...pick(active.querySelector('span:last-child'), ['fontSize', 'fontWeight'])],
    panel: [panel.getBoundingClientRect().width, ...pick(panel, ['backgroundColor', 'borderLeftColor'])],
    list: [nav.getBoundingClientRect().width, ...pick(nav, ['paddingTop', 'paddingLeft', 'borderRightColor'])],
    composer: pick(box, ['backgroundColor', 'borderTopColor', 'borderRadius', 'rowGap', 'paddingTop']),
    bubble: pick(bubble, ['backgroundColor', 'borderTopLeftRadius', 'borderBottomRightRadius', 'paddingTop', 'paddingLeft', 'fontSize', 'lineHeight']),
    card: pick(card, ['backgroundColor', 'borderTopColor', 'borderRadius', 'rowGap', 'paddingTop']),
    actions: [...card.querySelectorAll('ki-button')].map((button) => [button.getAttribute('variant'), button.getAttribute('size')]),
  };
}

// The title row: the name of the conversation and, at its right, the model that answers (Chat.dc.html).
function headerMeasures() {
  const panel = document.querySelector('vv-chat, aside[aria-label="Chat"]');
  const trigger = [...panel.querySelectorAll('ki-button')].find((button) => button.textContent.trim() === 'Claude' && button.querySelector('ki-icon[name="chevron-down"]'));
  const row = trigger.parentElement;
  const title = [...row.querySelectorAll('span')].find((span) => span.textContent.trim() && !span.closest('ki-button'));
  const css = getComputedStyle(row);
  return [trigger.getAttribute('variant'), trigger.getAttribute('size'), trigger.querySelector('ki-icon').getAttribute('slot'),
    css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft, css.columnGap, getComputedStyle(title).fontSize, getComputedStyle(title).fontWeight];
}

function menuItems(trigger) {
  const menu = document.querySelector(`ki-menu[anchor="${trigger}"]`);
  return {
    heading: menu.querySelector('ki-menu-group')?.label ?? null,
    items: [...menu.querySelectorAll('ki-menu-item')].map((item) => [item.textContent.trim(), item.type, item.disabled]),
  };
}

// The two starting suggestions of a new conversation: EstadosChat draws them as small secondary buttons.
function suggestionMeasures() {
  const pick = (node, keys) => keys.map((key) => getComputedStyle(node)[key]);
  const chips = [...document.querySelectorAll('vv-chat ki-suggestion')].filter((chip) => chip.getClientRects().length);
  if (chips.length) {
    return chips.map((chip) => {
      const button = chip.shadowRoot.querySelector('button');
      return [button.getBoundingClientRect().height, ...pick(button, ['backgroundColor', 'borderTopColor', 'borderTopWidth', 'borderRadius', 'fontSize', 'fontWeight', 'paddingLeft'])];
    });
  }
  const cell = [...document.querySelectorAll('.st-cell')].find((item) => item.textContent.includes('Conversación nueva'));
  return [...cell.querySelectorAll('ki-button')].map((chip) => {
    const button = chip.shadowRoot.querySelector('button');
    return [button.getBoundingClientRect().height, ...pick(button, ['backgroundColor', 'borderTopColor', 'borderTopWidth', 'borderRadius', 'fontSize', 'fontWeight', 'paddingLeft'])];
  });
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
  await sendChat(browser, text);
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
      const suggestions = await states.page.evaluate(suggestionMeasures);
      const error = await states.page.evaluate(noticeMeasures, 'error');
      const limit = await states.page.evaluate(noticeMeasures, 'warning');
      const disconnected = await states.page.evaluate(noticeMeasures, 'danger');
      const header = await drawing.page.evaluate(headerMeasures);
      const menus = await renderer.render(`${prefix}MenusEscribir`, { height: 1800 });
      const drawnMenus = await menus.page.evaluate(() => {
        const read = (label) => {
          const menu = document.querySelector(`.vv-menu[aria-label="${label}"]`);
          return { heading: menu.querySelector('.vv-menu-label')?.textContent.trim() ?? null, items: [...menu.querySelectorAll('.vv-mi')].map((item) => item.textContent.trim()) };
        };
        return { model: read('Modelo de esta conversación'), conversations: read('Conversaciones') };
      });
      app = await launchApp(space, { appearance, env: fake.env });
      await sizeViewport(app.browser, 1440, 900);
      await openComments(app.browser);
      await page(app.browser, 'click', 'Chat', 'panel');
      await waitForText(app.browser, 'Nueva conversación', 'panel');
      assert.deepEqual(await app.browser.execute(headerMeasures), header);
      assert.deepEqual(await app.browser.execute(suggestionMeasures), suggestions, 'the starting suggestions');
      const model = await app.browser.execute(menuItems, 'chat-model');
      assert.equal(model.heading, drawnMenus.model.heading);
      assert.deepEqual(model.items.map(([name]) => name), drawnMenus.model.items);
      assert.deepEqual(model.items.map(([, type]) => type), ['radio', 'radio', 'item'].slice(0, model.items.length));
      // Codex cannot answer the chat yet (Task::runs_on_codex), so its entry is listed but not offered.
      assert.equal(model.items[1][2], true);
      await send(app.browser, '¿Cómo podría Theo descubrir el plan?');
      await waitForText(app.browser, 'Leyendo:', 'panel');
      assert.deepEqual(await app.browser.execute(thinkingMeasures), thinking);
      fake.finish();
      await waitForText(app.browser, 'Editar', 'panel');
      assert.deepEqual(await app.browser.execute(measures), expected);
      const conversations = await app.browser.execute(menuItems, 'chat-conversations');
      assert.equal(conversations.items.at(-1)[0], drawnMenus.conversations.items.at(-1));
      assert.equal(conversations.items.length, 2, 'the work\'s conversation and a new one');
      const lines = await app.browser.execute(() => {
        const title = document.querySelector('vv-chat nav .row-title');
        return { height: title.getBoundingClientRect().height, clipped: title.scrollWidth > title.clientWidth, overflow: getComputedStyle(title).textOverflow };
      });
      assert.deepEqual(lines, { height: 20, clipped: true, overflow: 'ellipsis' }, 'a long title stays on one line');
      const divider = (scroll) => app.browser.execute((top) => {
        const thread = document.querySelector('vv-chat .thread');
        document.querySelector('vv-chat .history').style.minHeight = '2400px';
        thread.scrollTop = top;
        thread.dispatchEvent(new Event('scroll'));
        return new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve(getComputedStyle(document.querySelector('vv-chat-header')).borderBottomColor))));
      }, scroll);
      // Corrected for the owner decision of 2026-12-11 (scenario E34, field-dictation-1): the canvas draws «Dictar» in the composer,
      // so the microphone is there now; it used to be absent because dictation was not built for the composer yet.
      assert.equal(await app.browser.execute(() => document.querySelector('vv-chat ki-icon[name="mic"]') !== null), true);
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
