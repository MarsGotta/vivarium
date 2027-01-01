// gdd:field-dictation-6 — The microphone of the chat composer and its listening state, as MenusEscribir and Main draw
// them, in both appearances. Owner decision of 2026-12-11 (E34): the canvas's microphones belong to v1.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { makeChatSpace } from '../support/chat.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { dictationApp, modelFolder, serveModel } from '../support/dictation.mjs';
import { openComments } from '../support/review-comments.mjs';
import { matchesBoard } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

/** What is drawn for the microphone button, read in the drawing and in the app alike. */
function measureMic(scope) {
  const root = scope === 'chat' ? document.querySelector('vv-chat-composer') ?? document : document;
  const button = [...root.querySelectorAll('ki-icon-button[label="Dictar"]')]
    .find((item) => item.closest('div[style*="raised"], .composer, vv-chat-composer')) ?? root.querySelector('ki-icon-button[label="Dictar"]');
  const { width, height } = button.getBoundingClientRect();
  return {
    variant: button.getAttribute('variant'), size: button.getAttribute('size'), label: button.getAttribute('label'),
    icon: button.querySelector('ki-icon').getAttribute('name'), box: [Math.round(width), Math.round(height)],
  };
}

/** What is drawn for the listening state: the bars, the words, «Detener» and the ring around the field. */
function measureListening() {
  const status = [...document.querySelectorAll('[role="status"]')].find((item) => item.textContent.trim().startsWith('Escuchando'));
  const row = status.parentElement;
  const bars = [...row.querySelector('[aria-hidden="true"]').children];
  const css = (element, keys) => keys.map((key) => getComputedStyle(element)[key]);
  const stop = [...row.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === 'Detener');
  const ring = status.closest('.composer') ?? row.parentElement;
  const { width, height } = stop.getBoundingClientRect();
  return {
    words: status.textContent.replace(/\d:\d\d/, '0:00').replace(/\s+/g, ' ').trim(),
    wordsStyle: css(status, ['fontSize', 'color', 'lineHeight']),
    bars: { count: bars.length, widths: bars.map((bar) => bar.getBoundingClientRect().width), colors: [...new Set(bars.map((bar) => getComputedStyle(bar).backgroundColor))], radius: css(bars[0], ['borderRadius']) },
    stop: { variant: stop.getAttribute('variant'), size: stop.getAttribute('size'), box: [Math.round(width), Math.round(height)] },
    ring: css(ring, ['borderTopColor', 'boxShadow']),
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`field-dictation-6 · the chat microphone and its listening state match the ${appearance} artboards`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawn = async (artboard, fn) => (await renderer.render(`${prefix}${artboard}`, { height: 1500 })).page.evaluate(`(${fn.toString()})('chat')`);
    const mic = await drawn('Main', measureMic);
    const listening = await (await renderer.render(`${prefix}MenusEscribir`, { height: 1500 })).page.evaluate(`(${measureListening.toString()})()`);

    const server = await serveModel();
    const model = modelFolder(server.manifest(), { ready: true });
    const space = makeChatSpace();
    const fake = fakeClaude({ review: 'success' });
    const app = await dictationApp(space, model, { appearance, env: fake.env });
    t.after(async () => { await app.close(); fake.close(); await server.close(); model.remove(); removeSpace(space); });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    assert.deepEqual(await browser.execute(`return (${measureMic.toString()})('chat')`), mic, 'the microphone of the composer');
    await page(browser, 'click', 'Dictar', 'panel');
    await eventually(() => page(browser, 'shownText', 'panel'), (shown) => /Escuchando · \d:\d\d/.test(shown));
    const actual = await browser.execute(`return (${measureListening.toString()})()`);
    // The drawn bars are at fixed heights; ours follow the level, so only what stays the same is compared.
    assert.deepEqual(actual, listening, 'the listening state');
    // What becomes of what she says, under the field: its own margin parts it from it, and the board's frame its cells.
    await matchesBoard(browser, renderer, `${prefix}MenusEscribir`, {
      cell: 'Dictado activo en el chat', within: 'vv-panel vv-chat-composer', least: 2,
      must: ['La transcripción queda en el campo para revisarla antes de enviar. El audio no sale de tu Mac.'],
      measures: {
        app: { field: '.composer', note: '.private' },
        drawn: { field: '.st-frame > div', note: '.vv-meta' },
        read: ({ field, note }, { box }) => ({ 'from the field to the sentence': box(note).top - box(field).bottom, 'the sentence starts with the field': box(note).left - box(field).left }),
      },
    });
  });
}
