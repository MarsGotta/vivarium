// The measures the design check of the Semilla's Vista compares (docview-6): the view in the app, and the same parts on
// the artboards that draw it ("design/canvas/DocSemilla.dc.html", "OscuroDocSemilla.dc.html"). `measureZeed` runs inside the
// page, as plain source: the same function reads the app (through WebDriver) and the drawing (through Playwright). Both draw
// the parts with the board's own classes; only the line on top and the one at the foot are found each its own way.
import { finishAnimations } from './ui.mjs';

export function measureZeed(side) {
  const first = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
  const app = side === 'app';
  const root = app ? document.querySelector('vv-doc-zeed-view') : document.querySelector('main .ds-wrap');
  if (!root) return null;
  const one = (selector) => root.querySelector(selector);
  const nth = (selector, index) => root.querySelectorAll(selector)[index] || null;
  const lines = [...root.querySelectorAll(':scope > p.vv-meta, :scope p.vv-meta.bar, :scope p.vv-meta.leads')];
  const decided = [...root.querySelectorAll('.ds-card')].find((card) => !card.hasAttribute('data-prop') && !card.hasAttribute('data-end') && card.querySelector('footer')) || null;
  const parts = {
    bar: app ? one('.bar') : lines[0],
    hero: one('.ds-hero'),
    season: one('.ds-hero .vv-eyebrow'),
    title: one('.ds-hero h1'),
    premise: one('.ds-log'),
    mention: one('.ds-log .vv-mention'),
    question: one('.ds-q'),
    questionEyebrow: one('.ds-q .vv-eyebrow'),
    questionText: one('.ds-q b'),
    answered: one('.ds-q .vv-meta'),
    peopleHeading: nth('.ds-sec h2', 0),
    duo: one('.ds-duo'),
    person: nth('.ds-pj', 0),
    personOther: nth('.ds-pj', 1),
    initials: one('.ds-pj .vv-ini'),
    personName: one('.ds-pj h3'),
    personRole: one('.ds-pj h3 span'),
    term: one('.ds-pj dt'),
    said: one('.ds-pj dd'),
    swap: one('.ds-swap .ic'),
    decisionsHeading: nth('.ds-sec h2', 1),
    count: one('.ds-sec h2 .vv-meta'),
    add: nth('.ds-sec', 1)?.querySelector('ki-button') ?? null,
    grid: one('.ds-dec'),
    card: decided,
    cardTitle: decided?.querySelector('h3') ?? null,
    cardBody: decided?.querySelector('p') ?? null,
    cardFoot: decided?.querySelector('footer') ?? null,
    cardOk: decided?.querySelector('.ds-ok') ?? null,
    end: one('.ds-card[data-end]'),
    endTitle: one('.ds-card[data-end] h3'),
    endFoot: one('.ds-card[data-end] footer'),
    proposal: one('.ds-card[data-prop]'),
    proposalBadge: one('.ds-card[data-prop] ki-badge'),
    leads: app ? one('.leads') : lines[lines.length - 1],
    chip: (app ? one('.leads') : lines[lines.length - 1])?.querySelector('.vv-chip') ?? null,
  };
  const origin = parts.hero?.getBoundingClientRect();
  const out = {};
  for (const [name, el] of Object.entries(parts)) {
    if (!el || !origin) {
      out[name] = null;
      continue;
    }
    const r = el.getBoundingClientRect();
    const cs = getComputedStyle(el);
    out[name] = {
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
  return out;
}

const SOURCE = `(${measureZeed.toString()})`;
const FINISH = `(${finishAnimations.toString()})();`;

/** The measures of the Semilla's Vista in the app. */
export const measureZeedInApp = (browser) => browser.execute(`${FINISH} return ${SOURCE}('app');`);

/** The measures of the Semilla's Vista on a rendered artboard. */
export const measureZeedOnArtboard = (pwPage) => pwPage.evaluate(`${SOURCE}('drawing')`);
