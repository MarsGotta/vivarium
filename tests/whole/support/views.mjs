// How the author uses any visual view (ComoSeUsa): pointing at a thing explains it, one click shows its detail, a double click opens it.
import { eventually } from './ui.mjs';

/** Puts the pointer over a thing, coming from somewhere else, as a hand does. */
export async function pointOver(browser, selector, text) {
  await browser.execute((selector, text) => {
    const found = [...document.querySelectorAll(selector)].find((item) => !text || item.textContent.trim().includes(text) || item.getAttribute('aria-label')?.includes(text));
    if (!found) throw new Error(`nothing to point at: ${selector} ${text ?? ''}`);
    document.querySelectorAll('[data-pointed]').forEach((old) => { old.dispatchEvent(new PointerEvent('pointerleave')); delete old.dataset.pointed; });
    const box = found.getBoundingClientRect();
    found.dataset.pointed = '';
    document.body.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, pointerType: 'mouse' }));
    found.dispatchEvent(new PointerEvent('pointerenter', { pointerType: 'mouse', clientX: box.left + box.width / 2, clientY: box.top + box.height / 2 }));
  }, selector, text ?? null);
}

/** What the card over the thing says once the author points at it, and nothing once the pointer leaves. */
export async function pointAt(browser, selector, text) {
  await pointOver(browser, selector, text);
  const card = await eventually(() => browser.execute(() => {
    const card = document.querySelector('.vv-tip-card');
    return card && { title: card.querySelector('b')?.textContent ?? '', body: card.querySelector('p')?.textContent ?? '', foot: card.querySelector('footer')?.textContent ?? '' };
  }), Boolean, { message: `the card over ${text ?? selector}` });
  return card;
}

export async function pointAway(browser) {
  await browser.execute(() => document.querySelectorAll('[data-pointed]').forEach((old) => { old.dispatchEvent(new PointerEvent('pointerleave')); delete old.dataset.pointed; }));
  await eventually(() => browser.execute(() => document.querySelector('.vv-tip-card') === null), Boolean, { message: 'the card gone' });
}

/** One click, or a double click as the system sends it: two clicks, then the double. */
export async function press(browser, selector, text, times = 1) {
  await browser.execute((selector, text, times) => {
    const found = [...document.querySelectorAll(selector)].find((item) => !text || item.textContent.trim() === text || item.getAttribute('aria-label')?.includes(text));
    if (!found) throw new Error(`nothing to press: ${selector} ${text ?? ''}`);
    for (let at = 0; at < times; at += 1) found.click();
    if (times === 2) found.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true, view: window, detail: 2 }));
  }, selector, text ?? null, times);
}
