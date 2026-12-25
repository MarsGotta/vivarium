import { eventually } from './ui.mjs';
import { PART_2 } from './paths.mjs';
import { makeSpace } from './space.mjs';

export function makeChatSpace(extra = []) {
  return makeSpace({ additions: [
    ['chat/part-2.md', PART_2],
    ['roots', 'tidewater/roots'],
    ['chat/outline.md', 'tidewater/outline.md'],
    ...extra,
  ] });
}

/** Types into the chat's Kimen composer (its textarea is inside the element) and sends with its own button. */
export async function typeInChat(browser, text) {
  await eventually(() => browser.execute((value) => {
    const field = document.querySelector('vv-chat-composer ki-prompt-input')?.shadowRoot?.querySelector('textarea');
    if (!field) return false;
    field.focus();
    field.value = value;
    field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
    return true;
  }, text), Boolean, { message: 'the chat composer' });
}

export async function sendChat(browser, text) {
  await typeInChat(browser, text);
  await eventually(() => browser.execute(() => {
    const send = document.querySelector('vv-chat-composer ki-prompt-input')?.shadowRoot?.querySelector('[part~="send"]');
    if (!send || send.disabled) return false;
    send.click();
    return true;
  }), Boolean, { message: 'the chat send button' });
}
