// Compares a screen of the app with its artboard by what has no words: the room between two things, a size, a colour, an icon. One
// function reads both pages with the same ruler, each with its own elements, so a value is never copied from the drawing by hand.
import { Differences } from './design-page.mjs';
import { chooseCell, drawnIn } from './same-words.mjs';
import { finishAnimations } from './ui.mjs';

/** What every reader measures with, sent to both pages as plain source: distances in half points, and looks as computed. */
function ruler() {
  const round = (n) => Math.round(n * 2) / 2;
  const box = (el) => el.getBoundingClientRect();
  return {
    box,
    round,
    look: (el, ...keys) => keys.map((key) => getComputedStyle(el)[key]).join(' · '),
    size: (el) => `${round(box(el).width)} × ${round(box(el).height)}`,
    below: (upper, lower) => round(box(lower).top - box(upper).bottom),
    beside: (left, right) => round(box(right).left - box(left).right),
    /** The words of an element, without the room its box leaves around them. */
    words: (el) => {
      const said = document.createTreeWalker(el, NodeFilter.SHOW_TEXT, (node) => (node.data.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP));
      const range = document.createRange();
      range.selectNodeContents(said.nextNode());
      return range;
    },
    /** The look of an element with the pointer over it: its own `:hover` rules, read from the page and tried on it. */
    hovered: (el, ...keys) => {
      const sheets = [...document.styleSheets].filter((sheet) => !sheet.href || sheet.href.startsWith(location.origin));
      const parts = (rule) => (rule.selectorText?.includes(':hover') ? rule.selectorText.split(/,(?![^(]*\))/) : []);
      const said = el.getAttribute('style');
      el.style.transition = 'none';
      for (const rule of sheets.flatMap((sheet) => [...sheet.cssRules])) {
        if (parts(rule).some((part) => part.includes(':hover') && el.matches(part.replaceAll(':hover', '')))) el.style.cssText += rule.style.cssText;
      }
      const seen = keys.map((key) => getComputedStyle(el)[key]).join(' · ');
      el.setAttribute('style', said ?? '');
      return seen;
    },
    /** A Kimen control by what a screen chooses of it: which one, its variant, its size, its words and its icon. */
    control: (el) => [el.localName, el.variant, el.size, el.label ?? el.textContent.trim(), el.querySelector('ki-icon')?.getAttribute('name') ?? el.querySelector('ki-icon')?.name].filter(Boolean).join(' '),
  };
}

/**
 * Reads the board and the app with `read(ruler, selectors)`, which gives a record of names and values, and fails with every value
 * of the drawing the app does not have. `props` and `state` open the board where a press would have left it.
 */
export async function matchesMeasures(browser, renderer, what, { board, cell = null, dark = false, read, app, drawn, ...asked }) {
  const page = await drawnIn(renderer, board, dark, asked);
  if (cell) await page.evaluate(`(${chooseCell.toString()})(${JSON.stringify(cell)})`);
  // The theme just changed and a press just left: what is measured is where the colours and the sizes end.
  const source = `(${finishAnimations.toString()})() ?? (${read.toString()})((${ruler.toString()})(), `;
  const theirs = await page.evaluate(`${source}${JSON.stringify(drawn)})`);
  const mine = await browser.execute(`return ${source}arguments[0])`, app);
  const d = new Differences(`${what}, against ${board}${cell ? ` «${cell}»` : ''}${dark ? ' in the dark' : ''}`);
  for (const [name, value] of Object.entries(theirs)) d.equal(name, mine[name], value);
  d.assertNone();
}
