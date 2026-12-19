// The measures the design checks of the Tono's and the guide's Vista compare (tone-view-design, guide-view-design): each view
// in the app, and the same parts on the artboards that draw them ("design/canvas/DocTono.dc.html", "DocGuia.dc.html" and
// their dark wrappers). `measureTone` and `measureGuide` run inside the page, as plain source: the same function reads the
// app (through WebDriver) and the drawing (through Playwright). Both draw the parts with the board's own classes.
import { finishAnimations } from './ui.mjs';

/** What every measure reads of one element, from `origin`'s corner. */
export function boxOf(el, origin) {
  const first = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
  if (!el || !origin) return null;
  const r = el.getBoundingClientRect();
  const cs = getComputedStyle(el);
  return {
    left: r.left - origin.left,
    top: r.top - origin.top,
    width: r.width,
    height: r.height,
    family: first(cs.fontFamily),
    size: cs.fontSize,
    weight: cs.fontWeight,
    style: cs.fontStyle,
    lineHeight: cs.lineHeight,
    color: cs.color,
    letterSpacing: cs.letterSpacing,
    transform: cs.textTransform,
    background: cs.backgroundColor,
    border: `${cs.borderLeftWidth} ${cs.borderLeftStyle} ${cs.borderLeftColor}`,
    borderTop: `${cs.borderTopWidth} ${cs.borderTopStyle} ${cs.borderTopColor}`,
    radius: cs.borderTopLeftRadius,
    padding: cs.padding,
    shadow: cs.boxShadow,
    gap: cs.gap,
    columns: cs.gridTemplateColumns,
  };
}

export function measureTone(side, box) {
  const app = side === 'app';
  const root = app ? document.querySelector('vv-doc-tone-view') : document.querySelector('main .dn-wrap');
  if (!root) return null;
  const one = (selector) => root.querySelector(selector);
  const nth = (selector, index) => root.querySelectorAll(selector)[index] || null;
  const head = one('.dn-head[data-h="1"]');
  const parts = {
    bar: app ? one('.bar') : one(':scope > p.vv-meta'),
    title: one('h1'),
    top: one('.dn-top'),
    layersBox: nth('.dn-box', 0),
    layersHeading: nth('.dn-box h2', 0),
    layersHint: nth('.dn-box h2 .vv-meta', 0),
    layers: one('.dn-layers'),
    layer: one('.dn-layer[data-cur]'),
    otherLayer: nth('.dn-layer', 1),
    layerName: one('.dn-layer b'),
    layerLine: one('.dn-layer div span'),
    layerIcon: one('.dn-layer ki-icon'),
    dialsBox: nth('.dn-box', 1),
    dials: one('.dn-dials'),
    dialName: one('.dn-dial h3'),
    track: one('.dn-track'),
    thumb: one('.dn-track i'),
    fill: one('.dn-track s'),
    ends: one('.dn-ends'),
    dialText: one('.dn-dial p'),
    headsHeading: nth('.dn-sec h2', 0),
    heads: one('.dn-heads'),
    head,
    headName: head?.querySelector('h3') ?? null,
    initials: head?.querySelector('.vv-ini') ?? null,
    headLines: head?.querySelector('ul') ?? null,
    headLine: head?.querySelector('li') ?? null,
    headIcon: head?.querySelector('li ki-icon') ?? null,
    example: head?.querySelector('.dn-ej') ?? null,
    rulesHeading: nth('.dn-sec h2', 1),
    lists: one('.dn-yn'),
    list: one('.dn-list'),
    yes: nth('.dn-list h3', 0),
    never: nth('.dn-list h3', 1),
    rule: one('.dn-list li'),
    count: one('.dn-list li span'),
  };
  const origin = parts.top?.getBoundingClientRect();
  return Object.fromEntries(Object.entries(parts).map(([name, el]) => [name, box(el, origin)]));
}

export function measureGuide(side, box) {
  const app = side === 'app';
  const root = app ? document.querySelector('vv-doc-guide-view') : document.querySelector('main .dg-wrap');
  if (!root) return null;
  const one = (selector) => root.querySelector(selector);
  const nth = (selector, index) => root.querySelectorAll(selector)[index] || null;
  const on = [...root.querySelectorAll('.dg-focus .dg-sq i')];
  const dots = [...root.querySelectorAll('.dg-hist li i')];
  const parts = {
    bar: app ? one('.bar') : one(':scope > p.vv-meta'),
    title: one('h1'),
    now: one('.dg-now'),
    focus: one('.dg-focus'),
    eyebrow: one('.dg-focus .vv-eyebrow'),
    practised: one('.dg-focus h2'),
    sentence: one('.dg-focus h2 + p'),
    examples: one('.dg-ex'),
    example: one('.dg-ex > div'),
    exampleLabel: one('.dg-ex span'),
    trace: one('.dg-focus .dg-trace'),
    squares: one('.dg-focus .dg-sq'),
    squareOn: on.find((i) => i.hasAttribute('data-on')) ?? null,
    squareOff: on.find((i) => !i.hasAttribute('data-on')) ?? null,
    side: one('.dg-side'),
    second: one('.dg-second'),
    secondEyebrow: one('.dg-second .vv-eyebrow'),
    secondTitle: one('.dg-second h3'),
    secondText: one('.dg-second p'),
    quote: one('.dg-quote'),
    quoted: one('.dg-quote .dg-q'),
    who: app ? one('.dg-quote .who') : one('.dg-quote span'),
    cols: one('.dg-cols'),
    checklistBox: nth('.dg-cols .dg-box', 0),
    checklistHeading: nth('.dg-cols h2', 0),
    check: nth('.dg-check li', 1),
    checkNote: one('.dg-check small'),
    history: one('.dg-hist'),
    historyItem: one('.dg-hist li'),
    dotOpen: dots.find((i) => !i.hasAttribute('data-done')) ?? null,
    dotDone: dots.find((i) => i.hasAttribute('data-done')) ?? null,
    historyState: one('.dg-hist small'),
    historyWhen: one('.dg-hist .vv-meta'),
  };
  const origin = parts.now?.getBoundingClientRect();
  return Object.fromEntries(Object.entries(parts).map(([name, el]) => [name, box(el, origin)]));
}

const FINISH = `(${finishAnimations.toString()})();`;
/** The source that runs `measure` on one side, with the reader of one element passed to it. */
const run = (measure, side) => `(${measure.toString()})(${JSON.stringify(side)}, ${boxOf.toString()})`;

/** The measures of the Tono's Vista in the app. */
export const measureToneInApp = (browser) => browser.execute(`${FINISH} return ${run(measureTone, 'app')};`);
/** The measures of the Tono's Vista on a rendered artboard. */
export const measureToneOnArtboard = (pwPage) => pwPage.evaluate(run(measureTone, 'drawing'));
/** The measures of the guide's Vista in the app. */
export const measureGuideInApp = (browser) => browser.execute(`${FINISH} return ${run(measureGuide, 'app')};`);
/** The measures of the guide's Vista on a rendered artboard. */
export const measureGuideOnArtboard = (pwPage) => pwPage.evaluate(run(measureGuide, 'drawing'));
