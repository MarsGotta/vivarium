// What the «Añadir a una raíz» checks share: the card beside the selection and what it shows.
import { eventually, openBranch, page, selectWordSteady } from './ui.mjs';

export const CARD = 'vv-root-card';

export const card = (browser) => browser.execute(() => document.querySelector('vv-root-card .vv-ar')?.innerText.replace(/\s+/g, ' ').trim() ?? '');

export const toast = (browser) => browser.execute(() => document.querySelector('vv-notices ki-toast')?.textContent.replace(/\s+/g, ' ').trim() ?? '');

export const shows = (browser, words) => eventually(() => card(browser), (text) => text.includes(words), { message: `«${words}» in the card` });

export const gone = (browser) => eventually(() => card(browser), (text) => text === '', { message: 'the card closed' });

/** Selects `words` in block `index` of the open part and opens the card with ⇧⌘A. */
export async function openCard(browser, index, words) {
  await selectWordSteady(browser, index, words);
  await browser.keys(['Meta', 'Shift', 'a']);
  await shows(browser, 'Añadir a una raíz');
}

export async function openPart(browser, label) {
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranch(browser, label);
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === label, { message: `the part ${label}` });
}

/** Writes in the card's search. */
export async function search(browser, words) {
  // The card's heading is drawn before what it can offer has been read.
  await eventually(() => browser.execute(() => !!document.querySelector('vv-choose-step input')), Boolean, { message: 'the search of the card' });
  await browser.execute((words) => {
    const input = document.querySelector('vv-choose-step input');
    input.focus();
    input.value = words;
    input.dispatchEvent(new InputEvent('input', { bubbles: true }));
  }, words);
}

/** Presses a button, option or radio of the card or of the notice by its words. */
export async function pressIn(browser, words, scope = 'vv-add-to-root') {
  await eventually(() => browser.execute((words, scope) => {
    const items = [...document.querySelectorAll(`${scope} button, ${scope} ki-button`)];
    const found = items.find((item) => item.textContent.replace(/\s+/g, ' ').trim().startsWith(words));
    if (!found) return false;
    found.click();
    return true;
  }, words, scope), Boolean, { message: `«${words}» to press` });
}

/** Selects `words` wherever they are drawn under `selector` and lets go of the pointer, as dragging over them does. */
export const drag = (browser, selector, words) => eventually(() => browser.execute((selector, words) => {
  const roots = [...document.querySelectorAll(selector)];
  while (roots.length) {
    const root = roots.shift();
    for (const node of root.childNodes) {
      const at = node.nodeType === 3 ? node.data.indexOf(words) : -1;
      if (at >= 0) {
        // Base and extent reach into a shadow tree, as a drag of the pointer does; a range added by hand does not.
        getSelection().setBaseAndExtent(node, at, node, at + words.length);
        document.dispatchEvent(new PointerEvent('pointerup', { bubbles: true }));
        return true;
      }
      if (node.nodeType === 1) roots.push(node, ...(node.shadowRoot ? [node.shadowRoot] : []));
    }
    if (root.shadowRoot) roots.push(root.shadowRoot);
  }
  return false;
}, selector, words), Boolean, { message: `«${words}» selected` });
