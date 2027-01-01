// Compares a screen of the app with its artboard by the words both say: each piece of text of the drawing that the app also shows has to
// look the same (typeface, size, weight, slant, case, spacing, colour and the surface under it), and each Kimen control has to be the
// same control. The words themselves are the app's copy, so a caption, a heading or a button that moved to another style is seen at once,
// and nothing here depends on how either side names its elements. What the words do not tell (a gap, a line, a place), a step asks for by
// piece.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { artboardRenderer } from './artboard.mjs';
import { Differences, sizeViewport } from './design-page.mjs';
import { ROOT } from './paths.mjs';
import { measureDifferences } from './same-measures.mjs';
import { eventually } from './ui.mjs';

/** The boards of the shell and its states have no Oscuro twin: the board itself is drawn under the dark theme, as the twins draw theirs. So is a board that a press took to another state. */
const darken = () => {
  document.body.classList.add('vv-dark');
  document.body.setAttribute('data-ki-theme', 'vivarium');
  document.body.setAttribute('data-ki-color-scheme', 'dark');
  // A colour that changes little by little is read once it has changed.
  return Promise.all(document.getAnimations().filter((one) => one instanceof CSSTransition).map((one) => one.finished));
};
const hasTwin = (board) => existsSync(path.join(ROOT, 'design/canvas', `Oscuro${board}.dc.html`));

/** The page of a board in the appearance asked: its Oscuro twin in the dark, or itself under the dark theme when it has none. */
export async function drawnIn(renderer, board, dark, asked) {
  const twin = dark && hasTwin(board);
  const { page } = await renderer.render(twin ? `Oscuro${board}` : board, asked);
  if (dark && !twin) await page.evaluate(`(${darken.toString()})()`);
  return page;
}

/** Runs in both pages: every visible piece of text inside the elements `within` names, with how it looks, inside Kimen's pieces too. */
export function wordsAsDrawn(within, without) {
  const CONTROLS = ['ki-button', 'ki-badge', 'ki-menu-item'];
  const clear = (color) => color === 'transparent' || /,\s*0\)$/.test(color);
  // The tree as it is drawn: what is put in a slot takes its look from where the slot stands.
  const up = (node) => node.assignedSlot ?? node.parentElement ?? node.parentNode?.host ?? null;
  const surface = (el) => {
    for (let at = el; at; at = up(at)) {
      const color = getComputedStyle(at).backgroundColor;
      if (!clear(color)) return color;
    }
    return null;
  };
  const controlOf = (el) => {
    for (let at = el; at; at = up(at)) if (CONTROLS.includes(at.localName)) return at;
    return null;
  };
  const inside = (el, selector) => {
    for (let at = el; selector && at; at = up(at)) if (at.matches(selector)) return true;
    return false;
  };
  const boxOf = (node) => {
    const range = document.createRange();
    range.selectNodeContents(node);
    return range.getBoundingClientRect();
  };
  const out = [];
  const read = (node) => {
    const text = node.data.replace(/\s+/g, ' ').trim();
    const el = up(node);
    if (text.length < 2 || !el || inside(el, without) || boxOf(node).width < 1) return;
    const css = getComputedStyle(el);
    if (css.visibility !== 'visible') return;
    const control = controlOf(el);
    out.push({
      text, control: control && `${control.localName} ${control.variant ?? ''} ${control.size ?? ''} ${control.tone ?? control.getAttribute('tone') ?? ''}`.replace(/\s+/g, ' ').trim(),
      family: css.fontFamily.split(',')[0].replace(/["']/g, ''), size: css.fontSize, weight: css.fontWeight, slant: css.fontStyle,
      case: css.textTransform, spacing: css.letterSpacing, color: css.color, surface: surface(el),
    });
  };
  const walk = (node) => {
    if (node.nodeType === Node.TEXT_NODE) return read(node);
    if (node.nodeType !== Node.ELEMENT_NODE || /^(STYLE|SCRIPT|TEMPLATE)$/i.test(node.tagName)) return undefined;
    if (getComputedStyle(node).display === 'none') return undefined;
    const slotted = node.localName === 'slot' ? node.assignedNodes() : [];
    return (slotted.length ? slotted : [...(node.shadowRoot ?? node).childNodes]).forEach(walk);
  };
  const roots = [...document.querySelectorAll(within)].filter((el) => el.checkVisibility());
  roots.filter((el) => !roots.some((other) => other !== el && other.contains(el))).forEach(walk);
  return out;
}

/**
 * Runs in both pages: finds a piece of a screen by a selector both sides have, or by its words, for what a step measures of it. A space
 * between two pieces of text is the same on both sides whatever each one names its elements.
 */
function piecesOf(within) {
  const roots = [...document.querySelectorAll(within)].filter((el) => el.checkVisibility());
  const all = (selector) => roots.flatMap((root) => [...root.querySelectorAll(selector)]).filter((el) => el.checkVisibility());
  const words = (text) => {
    for (const root of roots) {
      const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
      while (walker.nextNode()) {
        const at = walker.currentNode.data.indexOf(text);
        if (at < 0) continue;
        const range = document.createRange();
        range.setStart(walker.currentNode, at);
        range.setEnd(walker.currentNode, at + text.length);
        const box = range.getBoundingClientRect();
        // What only a screen reader hears is cut to a point.
        if (box.width && walker.currentNode.parentElement.clientWidth !== 1) return box;
      }
    }
    throw new Error(`no «${text}» in ${within}`);
  };
  return { all, words, one: (selector) => all(selector)[0], box: (selector) => all(selector)[0].getBoundingClientRect() };
}
/** A step's `measure` as source to run in either page. A piece that is not there is one more difference, never a step that passes. */
const measuring = (measure, within) => `(() => {
  try { return (${measure.toString()})((${piecesOf.toString()})(${JSON.stringify(within)})); }
  catch (error) { return { missing: error.message }; }
})()`;

const FIELDS = ['family', 'size', 'weight', 'slant', 'case', 'spacing', 'color', 'surface'];
/** The same Kimen control looks the same by itself: which one it is, and in which variant and size, is what a screen chooses. */
const wrong = (mine, theirs, ignoring) => (mine.control && theirs.control ? ['control'] : FIELDS).filter((field) => !ignoring.includes(field) && mine[field] !== theirs[field]);

/**
 * What differs between `shown` (the app) and `drawn` (the board). `least` is how many different texts both have to share, so a screen that
 * is not the one drawn cannot pass; `but` names texts whose difference is decided, each with its reason; `ignoring`, what a drawing says
 * nothing about.
 */
export function compareWords(what, shown, drawn, { least, must = [], but = {}, ignoring = [] }) {
  const d = new Differences(what);
  const shared = new Set();
  for (const text of new Set(drawn.map((item) => item.text))) {
    const mine = shown.filter((item) => item.text === text);
    if (mine.length === 0) continue;
    shared.add(text);
    if (text in but) continue;
    const theirs = drawn.filter((item) => item.text === text);
    // The same words can stand in two places of a screen: each place drawn has to be found among the app's.
    for (const place of theirs) {
      const nearest = mine.map((item) => wrong(item, place, ignoring)).sort((a, b) => a.length - b.length)[0];
      const like = mine.find((item) => wrong(item, place, ignoring).length === nearest.length);
      for (const field of nearest) d.equal(`«${text}» ${field}`, like[field] ?? null, place[field] ?? null);
    }
  }
  for (const text of must) d.ok(`«${text}» is shown`, shown.some((item) => item.text === text));
  d.ok(`at least ${least} texts are the drawing's`, shared.size >= least, `${shared.size}: ${[...shared].join(' | ')}`);
  return { d, shared: [...shared], onlyDrawn: [...new Set(drawn.map((item) => item.text))].filter((text) => !shared.has(text)) };
}

/** A piece of a screen to measure beside its words: the element the app and the drawing have it in, what `of` it, and the element, in each, its place is taken `from`. */
export const piece = (name, app, drawn, of, from = null) => ({ name, of, app: { at: app, from: from?.[0] }, drawn: { at: drawn, from: from?.[1] } });

/**
 * Runs in both pages: how each piece is set, read from the first shown element that `at` finds (from its `::after` when it ends so). `of`
 * names CSS properties, properties of a Kimen control (`.variant`), or places: how far the piece starts from the `top` or the `left` of the
 * element `from`, `under` it or `after` it.
 */
export function measuresAsDrawn(pieces) {
  const shown = (selector) => [...document.querySelectorAll(selector)].find((el) => el.checkVisibility() && el.getClientRects().length > 0);
  return pieces.map(({ at, of, from }) => {
    const [selector, pseudo] = at.split('::');
    const [el, other] = [shown(selector), shown(from ?? selector)];
    if (!el || !other) return null;
    const css = getComputedStyle(el, pseudo && `::${pseudo}`);
    const [box, start] = [el.getBoundingClientRect(), other.getBoundingClientRect()];
    const places = { top: box.top - start.top, left: box.left - start.left, under: box.top - start.bottom, after: box.left - start.right };
    return of.map((name) => (name.startsWith('.') ? el[name.slice(1)] ?? null : places[name] ?? css.getPropertyValue(name)));
  });
}

/** Each piece of the app against the drawing's: a place may be a point off, the rest is the same. */
function comparePieces(d, pieces, shown, drawn) {
  pieces.forEach(({ name, of }, at) => {
    d.ok(`${name} is in the app and in the drawing`, shown[at] && drawn[at], `app ${Boolean(shown[at])}, drawing ${Boolean(drawn[at])}`);
    of.forEach((measure, i) => {
      const [mine, theirs] = [shown[at]?.[i], drawn[at]?.[i]];
      if (typeof mine === 'number' && typeof theirs === 'number') d.near(`${name}: ${measure}`, mine, theirs, 1);
      else d.equal(`${name}: ${measure}`, mine, theirs);
    });
  });
}

/** On a board of states: marks the cell whose title is `title`, so only what it draws is read. */
export function chooseCell(title) {
  const cell = [...document.querySelectorAll('.gi-cell, .ps-cell, .st-cell, .bk-cell')].find((item) => item.firstElementChild?.textContent.trim() === title);
  if (!cell) throw new Error(`no cell «${title}»`);
  cell.setAttribute('data-chosen', '');
}

/** What a step measured on each side: a number may be a point away, as two renderings are, and the rest has to be the same. */
function compareMeasures(d, shown, drawn) {
  for (const side of [shown, drawn]) d.ok(side.missing, !side.missing);
  for (const [name, value] of Object.entries(drawn)) {
    if (typeof value === 'number') d.near(name, shown[name], value, 1);
    else d.equal(name, shown[name], value);
  }
}

/**
 * Reads the board `name` in WebKit and the screen that is open in the app, and fails with every difference at once: the words both have and
 * the `pieces` to measure. `props` and `state` say which of its drawings to take. `measure` gives by name what the words do not say (a space,
 * a ring, an icon), read on both sides; `measures` asks both for it as same-measures.mjs explains.
 */
export async function matchesBoard(browser, renderer, name, { within, cell = null, drawnWithin = cell ? '[data-chosen]' : 'body', without = null, drawnWithout = null, width = 1440, height = 900, dark = false, props, state, pieces = [], measure = null, measures = null, ...asked }) {
  // A cell shows a piece on the board's own paper, not on the surface it stands on in the app.
  const rules = cell ? { ignoring: ['surface'], ...asked } : asked;
  const page = await drawnIn(renderer, name, dark, { width, height, props, state });
  if (cell) await page.evaluate(`(${chooseCell.toString()})(${JSON.stringify(cell)})`);
  const drawn = await page.evaluate(`(${wordsAsDrawn.toString()})(${JSON.stringify(drawnWithin)}, ${JSON.stringify(drawnWithout)})`);
  const on = (side) => pieces.map((one) => ({ ...one[side], of: one.of }));
  const drawnPieces = await page.evaluate(`(${measuresAsDrawn.toString()})(${JSON.stringify(on('drawn'))})`);
  await sizeViewport(browser, width, height);
  await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { message: 'the fonts loaded' });
  const read = () => browser.execute(`return (${wordsAsDrawn.toString()}).apply(null, arguments)`, within, without);
  const measured = measure && await page.evaluate(measuring(measure, drawnWithin));
  const readPieces = () => browser.execute(`return (${measuresAsDrawn.toString()}).apply(null, arguments)`, on('app'));
  let last;
  await eventually(async () => {
    last = compareWords(`the app against ${name}${cell ? ` «${cell}»` : ''}`, await read(), drawn, rules);
    comparePieces(last.d, pieces, await readPieces(), drawnPieces);
    if (measure) compareMeasures(last.d, await browser.execute(`return ${measuring(measure, within)}`), measured);
    return last.d.list.length;
  }, (count) => count === 0, { message: 'the same words drawn the same', timeout: 4000 }).catch(() => undefined);
  if (process.env.VIVARIUM_WORDS) console.log(`${name} ${cell ?? ''}: ${last.shared.length} shared; only drawn: ${last.onlyDrawn.join(' | ')}`);
  for (const set of [measures].flat().filter(Boolean)) last.d.list.push(...await measureDifferences(browser, page, set, { within, drawnWithin }));
  last.d.assertNone();
}

/**
 * One launch of the app in each appearance, and each step of it against its drawing: `go` takes the app to the state, and the rest says
 * which board (in the dark, its Oscuro twin) and what of it. Every step is tried, so one run names all that differs.
 */
export function boards(name, withApp, steps) {
  for (const appearance of ['light', 'dark']) {
    test(`${name} · as drawn, in ${appearance}`, () => withApp(appearance, async (context) => {
      const renderer = await artboardRenderer();
      const wrong = [];
      try {
        for (const { go, board, ...what } of steps) {
          await go?.(context);
          if (!board) continue;
          await matchesBoard(context.browser, renderer, board, { ...what, dark: appearance === 'dark' }).catch((error) => wrong.push(error.message));
        }
      } finally {
        await renderer.close();
      }
      assert.equal(wrong.join('\n'), '');
    }));
  }
}
