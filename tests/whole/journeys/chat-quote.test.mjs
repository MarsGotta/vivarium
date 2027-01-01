// gdd:chat-4 chat-5 — The fragment quoted in the chat composer can be taken off, and the conversation row keeps the
// title and the model selector apart at the narrowest panel.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude, waitForText, QUOTE } from '../support/claude-review.mjs';
import { openComments } from '../support/review-comments.mjs';
import { PART_2 } from '../support/paths.mjs';
import { removeSpace } from '../support/space.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { closeWork, eventually, openWork, page } from '../support/ui.mjs';
import { readFileSync } from 'node:fs';

const PLACEHOLDER = 'Pregunta, planifica o pide un cambio…';
const LONG = '¿Hola, hola, hola, ¿me escuchas? Necesito saber si Theo puede descubrir el plan de la campana antes de que Nora vuelva al muelle';

// The questions here go without a quote, so the fake holds its answer after reading instead of expecting the quote.
async function withChat(run, state = 'chat-thinking') {
  const space = makeChatSpace();
  const fake = fakeClaude({ review: state });
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    await openComments(app.browser);
    await page(app.browser, 'click', 'Chat', 'panel');
    await waitForText(app.browser, 'Nueva conversación', 'panel');
    await run(app.browser, space, fake);
  } catch (error) {
    if (fake.saw('error')) throw new Error(fake.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

async function quoteSelection(browser, from, to, toDelta) {
  assert.ok(await page(browser, 'selectBetween', from, 0, to, toDelta));
  await waitForText(browser, 'Preguntar a la IA', 'editor');
  await page(browser, 'click', 'Preguntar a la IA', 'editor');
  await eventually(() => browser.execute(() => document.querySelector('vv-chat-composer .quote')?.textContent), Boolean, { message: 'the quote in the composer' });
}

/**
 * The question went out: Claude is reading, or has read and is done. The fake reads for only a moment before it
 * stops, so waiting for the first of the two states would depend on catching it in that moment (chat-4).
 */
const questionSent = (browser) => eventually(
  () => page(browser, 'shownWords', 'panel'),
  (shown) => shown?.some((text) => text.startsWith('Leyendo:') || text.startsWith('Leyó:')),
  { message: 'Leyendo: or Leyó:' },
);

const composer = (browser) => browser.execute(() => ({
  quote: document.querySelector('vv-chat-composer .quote')?.textContent ?? null,
  placeholder: document.querySelector('vv-chat-composer ki-prompt-input')?.placeholder ?? null,
  label: document.querySelector('vv-chat-composer .unquote')?.getAttribute('label') ?? null,
}));

const focusInput = (browser) => browser.execute(() => document.querySelector('vv-chat-composer ki-prompt-input').shadowRoot.querySelector('textarea').focus());

test('chat-4 · the quote has a button that takes it off, and the next question goes without it', async () => {
  await withChat(async (browser, _space, fake) => {
    await quoteSelection(browser, QUOTE, QUOTE, QUOTE.length);
    const quoted = await composer(browser);
    assert.equal(quoted.quote, `«${QUOTE}»`);
    assert.equal(quoted.label, 'Quitar el fragmento');
    assert.notEqual(quoted.placeholder, PLACEHOLDER);
    await (await browser.$('vv-chat-composer .unquote')).click();
    await eventually(() => composer(browser), (now) => now.quote === null, { message: 'the quote taken off' });
    assert.equal((await composer(browser)).placeholder, PLACEHOLDER);
    await sendChat(browser, 'Una pregunta sin cita');
    await questionSent(browser);
    assert.equal(await browser.execute(() => document.querySelectorAll('vv-chat ki-message .quote').length), 0);
    fake.finish();
  });
});

test('chat-4 · Backspace in the empty input takes the quote off, and keeps the text when there is some', async () => {
  await withChat(async (browser, _space, fake) => {
    await quoteSelection(browser, QUOTE, QUOTE, QUOTE.length);
    await focusInput(browser);
    await browser.keys('a');
    await browser.keys('Backspace');
    assert.equal((await composer(browser)).quote, `«${QUOTE}»`, 'Backspace that erases a letter leaves the quote');
    await browser.keys('Backspace');
    await eventually(() => composer(browser), (now) => now.quote === null, { message: 'the quote taken off by Backspace' });
    assert.equal((await composer(browser)).placeholder, PLACEHOLDER);
    await sendChat(browser, 'Otra pregunta sin cita');
    await questionSent(browser);
    assert.equal(await browser.execute(() => document.querySelectorAll('vv-chat ki-message .quote').length), 0);
    fake.finish();
  });
});

test('chat-4 · a selection that ends on the opening guillemet of the next line quotes no stray guillemet', async () => {
  await withChat(async (browser, space) => {
    await openWork(browser).catch(() => undefined);
    await page(browser, 'caretInBlock', '—Me quedo.', 'end');
    await page(browser, 'insert', ' «');
    await eventually(() => readFileSync(`${space}/${PART_2}`, 'utf8'), (source) => source.includes('—Me quedo. «'));
    await quoteSelection(browser, '—Me quedo.', '—Me quedo.', '—Me quedo. «'.length);
    assert.equal((await composer(browser)).quote, '«—Me quedo.»');
    // The highlight in the editor covers what the composer quotes, not the stray guillemet after it.
    const shown = await eventually(() => browser.execute(() => [...document.querySelectorAll('.vv-prose .vv-select')].map((mark) => mark.textContent).join('')), Boolean, { message: 'the highlight of the quote' });
    assert.equal(shown, '—Me quedo.');
  });
});

test('chat-5 · at the narrowest panel the long title and the model selector do not overlap', async () => {
  await withChat(async (browser, _space, fake) => {
    await browser.execute(() => {
      const handle = document.querySelectorAll('vv-column-handle')[1].querySelector('[role="separator"]');
      handle.focus();
      handle.dispatchEvent(new KeyboardEvent('keydown', { key: 'Home', bubbles: true, cancelable: true }));
    });
    await sendChat(browser, LONG);
    await waitForText(browser, 'Leyendo:', 'panel');
    fake.finish();
    const boxes = () => browser.execute(() => {
      const box = (el) => { const r = el.getBoundingClientRect(); return { left: r.left, right: r.right, width: r.width }; };
      const header = document.querySelector('vv-chat-header');
      const shown = [...header.querySelectorAll('.title, .pick')].find((el) => el.getBoundingClientRect().width > 0);
      const label = shown.matches('.pick') ? shown.querySelector('.pick-title') : shown;
      return {
        panel: Math.round(document.querySelector('vv-panel .panel').getBoundingClientRect().width),
        title: box(shown), model: box(header.querySelector('#chat-model')), header: box(header),
        // Only a box that clips its own text ends it in «…»: an inline element has no width of its own (clientWidth is 0).
        ellipsis: label.clientWidth > 0 && label.scrollWidth > label.clientWidth && getComputedStyle(label).textOverflow === 'ellipsis',
        tooltip: shown.getAttribute('title'),
      };
    });
    const found = await eventually(boxes, (now) => now.title.width > 0 && now.panel <= 282, { message: 'the narrowest panel' });
    assert.ok(found.title.right <= found.model.left + 0.5, `the title ends at ${found.title.right}, the selector starts at ${found.model.left}`);
    assert.ok(found.model.right <= found.header.right + 0.5, 'the selector stays inside the row');
    assert.ok(found.ellipsis, 'the long title ends in an ellipsis');
    assert.ok(found.tooltip.startsWith('¿Hola, hola'), 'the full title is its tooltip');
  }, 'chat-documents');
});

// The text is on screen a moment before the chat has its work: on a busy Mac there is time to ask in between.
test('chat-4 · a question about a selection keeps its fragment and its words when it is asked before the chat has opened', async () => {
  for (const earlier of [false, true]) {
    await withChat(async (browser, _space, fake) => {
      if (earlier) {
        await sendChat(browser, '¿Qué queda por contar?');
        await questionSent(browser);
        fake.finish();
        await eventually(() => page(browser, 'shownWords', 'panel'), (shown) => shown?.some((text) => text.startsWith('Leyó:')), { message: 'the earlier answer' });
      }
      await closeWork(browser);
      await browser.execute(() => {
        const real = window.fetch;
        const late = new Promise((open) => { window.openChatNow = open; });
        window.held = [];
        window.fetch = async (url, ...rest) => {
          const command = decodeURIComponent(String(url?.url ?? url)).split('/').pop();
          if (['serve_work', 'conversations'].includes(command)) { window.held.push(command); await late; }
          return real.call(window, url, ...rest);
        };
      });
      await openWork(browser);
      await quoteSelection(browser, QUOTE, QUOTE, QUOTE.length);
      assert.deepEqual(await browser.execute(() => window.held), ['serve_work']);
      await (await browser.$('vv-chat-composer ki-prompt-input')).click();
      await browser.keys('¿Y si');
      await browser.execute(() => window.openChatNow());
      await eventually(() => page(browser, 'shownWords', 'panel'), (shown) => shown?.some((text) => text === (earlier ? '¿Qué queda por contar?' : 'Para empezar')), { message: 'the chat with its work' });
      assert.equal((await composer(browser)).quote, `«${QUOTE}»`);
      assert.equal(await browser.execute(() => document.querySelector('vv-chat-composer ki-prompt-input').value), '¿Y si');
    });
  }
});

test('chat-4 · a fragment quoted for the next question is let go when she leaves the work, and her words stay', async () => {
  await withChat(async (browser) => {
    await quoteSelection(browser, QUOTE, QUOTE, QUOTE.length);
    await (await browser.$('vv-chat-composer ki-prompt-input')).click();
    await browser.keys('¿Y si');
    await closeWork(browser);
    await openWork(browser);
    await eventually(() => browser.execute(() => document.querySelector('vv-chat-composer ki-prompt-input')?.value), (words) => words === '¿Y si', { message: 'her words in the composer' });
    assert.equal((await composer(browser)).quote, null, 'the fragment was of the text as it was on screen then');
  });
});
