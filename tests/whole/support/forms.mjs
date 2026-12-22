// What the checks of the half-filled forms share: writing in a box, reading it back, going back and forth, and asking the window to close.
import { eventually } from './ui.mjs';

export const NOT_SAVED = 'Hay algo que no has guardado';
export const KEEP_WRITING = 'Seguir aquí';
export const CLOSE_ANYWAY = 'Cerrar sin guardarlo';

/** Writes `value` in the box `selector` names, one of the app's own or the one a Kimen field keeps inside, as typing does. */
export function writeIn(browser, selector, value) {
  return browser.execute((css, words) => {
    const host = document.querySelector(css);
    if (!host) throw new Error(`no box ${css}`);
    const box = host.shadowRoot?.querySelector('textarea, input') ?? host;
    box.focus();
    box.value = words;
    box.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
  }, selector, value);
}

/** What the box `selector` names holds, or null when it is not on the page. */
export const wordsIn = (browser, selector) => browser.execute((css) => document.querySelector(css)?.value ?? null, selector);

export const waitForWords = (browser, selector, words) =>
  eventually(() => wordsIn(browser, selector), (value) => value?.includes(words) ?? false, { message: `«${words}» in ${selector}`, timeout: 8000 });

/** Presses ⌘[ (back) or ⌘] (forward), with the keyboard where it is. */
export const pressCommand = (browser, key) => browser.execute((bracket) => {
  (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent('keydown', { key: bracket, metaKey: true, bubbles: true, cancelable: true, composed: true }));
}, key);

/** Asks the window to close, as its red button does, without waiting for the app to end. */
export const askToClose = (browser) => browser.closeWindow().catch(() => undefined);

/** The question about unsaved words that is on the page: its heading and what it says, or null when there is none. */
export const questionShown = (browser) => browser.execute(() => {
  const dialog = document.querySelector('vv-unsaved-dialog ki-dialog');
  return dialog ? { heading: dialog.heading ?? dialog.getAttribute('heading'), body: dialog.querySelector('p')?.textContent.trim() ?? '' } : null;
});

export const waitForQuestion = (browser) => eventually(() => questionShown(browser), Boolean, { message: 'the question about what is not saved', timeout: 8000 });

export const answer = (browser, label) => browser.execute((words) => {
  const button = [...document.querySelectorAll('vv-unsaved-dialog ki-button')].find((item) => item.textContent.trim() === words);
  if (!button) throw new Error(`no answer ${words}`);
  button.click();
}, label);

/** Whether the app's process is still there. */
export function stillOpen(app) {
  try {
    process.kill(app.pid, 0);
    return true;
  } catch {
    return false;
  }
}
