// Compares what the words of a screen say nothing about, on the app and on its artboard: how high a row is, how far a name stands from
// its icon, whether a line closes a header. Each side names its own pieces and `read` says once what is asked of them, so the value the
// app must have is always the one the drawing has.
import { Differences } from './design-page.mjs';
import { eventually } from './ui.mjs';

/**
 * Runs in both pages. `pieces` has a selector for each piece, looked for inside the first visible `within`: « >>> » goes into a shadow
 * tree, and one that ends in `::after` asks for the style of what is drawn there. `read` takes them by the same names, with `box`, `words`
 * (the box of an element's own text) and `css` to ask, and gives a number or a word for each thing it says.
 */
export function measuredPieces(pieces, within, read) {
  const shown = (root, selector) => [...(root?.querySelectorAll(selector) ?? [])].find((el) => el.checkVisibility()) ?? null;
  const scope = within ? shown(document, within) : document;
  const drawnBy = new Map();
  const find = (selector) => {
    const [element, pseudo] = selector.split(/(?=::after$)/);
    const found = element.split(' >>> ').reduce((at, part, step) => shown(step ? at?.shadowRoot : at, part), scope);
    if (found && pseudo) drawnBy.set(found, pseudo);
    return found;
  };
  const found = Object.fromEntries(Object.entries(pieces).map(([name, selector]) => [name, find(selector)]));
  const missing = Object.keys(found).filter((name) => !found[name]);
  if (missing.length) return { missing };
  const box = (el) => el.getBoundingClientRect();
  const words = (el) => {
    const range = document.createRange();
    range.selectNodeContents([...el.childNodes].find((node) => node.nodeType === Node.TEXT_NODE && node.data.trim()) ?? el);
    return range.getBoundingClientRect();
  };
  const css = (el, name) => getComputedStyle(el, drawnBy.get(el))[name];
  return { missing, said: read(found, { box, words, css }) };
}

/** Runs in the app: the elements of `selector` whose words take more than one line, by what they say. */
export function brokenWords(selector) {
  const lines = (el) => [...el.childNodes].filter((node) => node.nodeType === Node.TEXT_NODE && node.data.trim()).flatMap((node) => {
    const range = document.createRange();
    range.selectNodeContents(node);
    return [...range.getClientRects()].map((box) => Math.round(box.top));
  });
  return [...document.querySelectorAll(selector)].filter((el) => el.checkVisibility() && new Set(lines(el)).size > 1).map((el) => el.textContent.trim());
}

const asked = (pieces, within, read) => `(${measuredPieces.toString()})(${JSON.stringify(pieces)}, ${JSON.stringify(within)}, ${read.toString()})`;

function compared(shown, wanted) {
  const d = new Differences('');
  d.equal('pieces missing in the app', shown.missing.join(', '), '');
  d.equal('pieces missing in the drawing', wanted.missing.join(', '), '');
  if (!shown.said || !wanted.said) return d.list;
  for (const [name, value] of Object.entries(wanted.said)) {
    if (typeof value === 'number') d.near(name, shown.said[name], value, 0.5);
    else d.equal(name, shown.said[name], value);
  }
  return d.list;
}

/** What `read` says differently of the pieces the app shows (`app`) and of those of the rendered board (`drawn`). */
export async function measureDifferences(browser, board, { app, drawn, read }, { within, drawnWithin }) {
  const wanted = await board.evaluate(asked(drawn, drawnWithin, read));
  let last = [];
  await eventually(async () => {
    last = compared(await browser.execute(`return ${asked(app, within, read)}`), wanted);
    return last.length;
  }, (count) => count === 0, { message: 'the same measures', timeout: 4000 }).catch(() => undefined);
  return last;
}
