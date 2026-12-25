import { eventually, page } from './ui.mjs';

/** Where the AI of focus mode stands: the mark, and the card it opens. */
export const FOCUS = 'vv-focus-assistant';
/** ⌥⌘J, as a Spanish keyboard sends it: with Option down the letter is another. */
export const TALK = { key: '¶', code: 'KeyJ', metaKey: true, altKey: true };

export const press = (browser, init) => browser.execute((init) => document.activeElement.dispatchEvent(
  new KeyboardEvent('keydown', { bubbles: true, cancelable: true, ...init })), init);
export const escape = (browser) => press(browser, { key: 'Escape' });

/** What there is at the side of the text: the mark's name and look, the card's words and its hint, and what the foot says. */
export const assistant = (browser) => browser.execute((at) => {
  const one = (selector) => document.querySelector(`${at} ${selector}`);
  const mark = one('.mark'), card = one('[role=dialog]');
  return {
    mark: mark && {
      name: mark.getAttribute('aria-label'), dot: mark.classList.contains('answered'), opacity: Number(getComputedStyle(mark).opacity),
      drawn: one('.vv-copa').getAttribute('data-st'),
    },
    offer: one('.offer')?.innerText.replace(/\s+/g, ' ').trim() ?? null,
    card: card && {
      quote: one('.quote:not(ki-message .quote)')?.textContent ?? null, words: [one('.thread').innerText, ...[...document.querySelectorAll(`${at} ki-markdown`)].map((answer) => answer.srcText)].join('\n'), hint: one('ki-prompt-input')?.placeholder ?? null,
      at: (({ left, top, right, bottom }) => ({ left, top, right, bottom }))(card.getBoundingClientRect()),
    },
    foot: document.querySelector('.focus-bottom')?.checkVisibility() ? document.querySelector('.focus-bottom').innerText.replace(/\s+/g, ' ').trim() : null,
  };
}, FOCUS);

export const seen = (browser, held, message) => eventually(() => assistant(browser), held, { message });

export async function enterFocus(browser) {
  await page(browser, 'click', 'Modo foco');
  await seen(browser, ({ mark }) => mark !== null, 'the mark of focus mode');
}

/** Writes a question in the card and sends it with its own button. */
export async function ask(browser, text) {
  await browser.execute((at, value) => {
    const field = document.querySelector(`${at} ki-prompt-input`).shadowRoot.querySelector('textarea');
    field.focus();
    field.value = value;
    field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  }, FOCUS, text);
  await eventually(() => browser.execute((at) => {
    const send = document.querySelector(`${at} ki-prompt-input`)?.shadowRoot.querySelector('[part~="send"]');
    if (!send || send.disabled) return false;
    send.click();
    return true;
  }, FOCUS), Boolean, { message: 'the send button of the card' });
}

export const clickIn = (browser, name) => browser.execute((at, name) => {
  const found = [...document.querySelectorAll(`${at} :is(button, ki-button, ki-icon-button)`)]
    .find((one) => (one.getAttribute('label') ?? one.textContent).trim() === name);
  if (!found) throw new Error(`no «${name}» in the card`);
  found.click();
}, FOCUS, name);

/** Each paragraph's place in the window, to know that the text has not moved. */
export const placesOf = (browser) => browser.execute(() => [...document.querySelectorAll('.vv-prose > *')]
  .map((block) => (({ left, top, width }) => [left, top, width].map(Math.round).join())(block.getBoundingClientRect())));
