// The menu of the right button over a text and the card of «Consultar», as the author reaches and reads them (E81).
import { eventually } from './ui.mjs';

/** What the debug build's dictionary says, one entry for each line, so a check does not depend on the Mac's own. */
export const DICTIONARY = [
  'farol=farol nombre masculino 1 Caja de cristales con una luz dentro que alumbra desde fuera.',
  'muelle=muelle nombre masculino Obra en la orilla donde atracan los barcos.',
].join('\n');

/**
 * Presses the right button on a word of the page as the hand does: the button goes down and the menu is asked for, both at the
 * middle of the word. `within` is the element it is looked for in; a component's own tree is looked into as well.
 */
export function rightClick(browser, word, { within = '.tiptap', nth = 0 } = {}) {
  return browser.execute((word, within, nth) => {
    const nodes = [];
    const walk = (root) => {
      for (const node of root.childNodes) {
        if (node instanceof Text) nodes.push(node);
        else if (node instanceof Element) {
          if (node.shadowRoot) walk(node.shadowRoot);
          walk(node);
        }
      }
    };
    for (const root of document.querySelectorAll(within)) {
      if (root.shadowRoot) walk(root.shadowRoot);
      walk(root);
    }
    const node = nodes.filter((item) => item.data.includes(word))[nth];
    if (!node) throw new Error(`No «${word}» in ${within}`);
    const range = document.createRange();
    range.setStart(node, node.data.indexOf(word));
    range.setEnd(node, node.data.indexOf(word) + word.length);
    const box = range.getBoundingClientRect();
    const at = { bubbles: true, cancelable: true, composed: true, button: 2, clientX: box.left + box.width / 2, clientY: box.top + box.height / 2 };
    node.parentElement.dispatchEvent(new MouseEvent('mousedown', at));
    const asked = new MouseEvent('contextmenu', at);
    node.parentElement.dispatchEvent(asked);
    return asked.defaultPrevented;
  }, word, within, nth);
}

/** The menu on screen, by its groups: what each row says, its shortcut, whether it is dimmed and whether it is the one ready. */
export function textMenu(browser) {
  return browser.execute(() => {
    const menu = document.querySelector('[data-text-menu] [role="menu"]');
    if (!menu?.checkVisibility()) return [];
    const groups = [[]];
    for (const item of menu.children) {
      if (item.getAttribute('role') === 'separator') groups.push([]);
      else {
        const keys = item.querySelector('.vv-mi-key')?.textContent.trim() ?? '';
        groups.at(-1).push({
          text: item.textContent.replace(keys, '').trim(),
          keys,
          off: item.getAttribute('aria-disabled') === 'true',
          active: item.hasAttribute('data-active'),
        });
      }
    }
    return groups;
  });
}

export const waitForMenu = (browser) =>
  eventually(() => textMenu(browser), (groups) => groups.length > 0, { interval: 50, message: 'the menu of the text' });

export const waitForNoMenu = (browser) =>
  eventually(() => textMenu(browser), (groups) => groups.length === 0, { interval: 50, message: 'the menu of the text to close' });

/**
 * Opens the menu on a word with one press of the right button and reads it. Only a press the page did not hear, as in the first
 * moments of its window, is made again: a page that heard it and opens nothing has swallowed hers.
 */
export async function menuOn(browser, word, options) {
  await eventually(() => rightClick(browser, word, options), Boolean, { interval: 100, message: `the page hearing the right button on «${word}»` });
  return waitForMenu(browser);
}

/** The rows as one list of words, with the dimmed ones between brackets. */
export const said = (groups) => groups.map((group) => group.map(({ text, off }) => (off ? `(${text})` : text)));

export const choose = (browser, label) => browser.execute((label) => {
  const row = [...document.querySelectorAll('[data-text-menu] [role="menuitem"]')].find((item) => item.textContent.trim().startsWith(label));
  if (!row) throw new Error(`No «${label}» in the menu`);
  row.click();
}, label);

export const readCard = (browser) => browser.execute(() => {
  const card = document.querySelector('[data-text-menu] [role="dialog"]');
  return card?.checkVisibility() ? {
    words: [...card.querySelectorAll('p, b')].map((item) => item.textContent.trim()),
    buttons: [...card.querySelectorAll('ki-button')].map((item) => ({ text: item.textContent.trim(), off: item.disabled })),
  } : null;
});

export const waitForCard = (browser) => eventually(() => readCard(browser), Boolean, { interval: 50, message: 'the card of the dictionary' });

export const pressInCard = (browser, label) => browser.execute((label) => {
  [...document.querySelectorAll('[data-text-menu] ki-button')].find((item) => item.textContent.trim() === label).click();
}, label);

/** A key as the page hears it, for the ones the driver cannot send to a window that is not in front. */
export const press = (browser, key) => browser.execute((key) => {
  let target = document.activeElement ?? document.body;
  while (target.shadowRoot?.activeElement) target = target.shadowRoot.activeElement;
  target.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, composed: true, ...key }));
}, key);
