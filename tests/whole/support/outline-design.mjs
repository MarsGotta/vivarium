// The measures docs-14 compares: the Escaleta's view in the app, and the same parts on the artboard that draws it
// ("design/canvas/Escaleta.dc.html"). `measureParts` runs inside the page, as plain source: the same function reads
// the app (through WebDriver) and the drawing (through Playwright), each by its own way of finding a part.
import { finishAnimations } from './ui.mjs';

export function measureParts(side) {
  const first = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
  const app = side === 'app';
  const pick = (selector, from = document) => from.querySelector(selector);
  const sections = app ? [...document.querySelectorAll('vv-outline-section .section')] : [...document.querySelectorAll('[data-d="folded"], [data-d="card"]')];
  const rowAt = (index) => (app ? sections[1]?.querySelectorAll('vv-outline-row .row')[index] : pick(`[data-d="row-${index}"]`));
  const rowPart = (index, key, selector) => (app ? rowAt(index)?.querySelector(selector) : pick(`[data-d="row-${index}-${key}"]`));
  const parts = {
    outline: app ? pick('vv-outline-structure .outline') : pick('[data-d="outline"]'),
    heading: app ? pick('vv-outline-structure h2') : pick('[data-d="heading"]'),
    intro: app ? pick('vv-outline-structure .intro p') : pick('[data-d="intro"]'),
    folded: sections[0],
    foldedToggle: app ? sections[0]?.querySelector('.toggle') : pick('[data-d="folded-toggle"]'),
    foldedTitle: app ? sections[0]?.querySelector('.title') : pick('[data-d="folded-title"]'),
    foldedState: app ? sections[0]?.querySelector('.head .state') : pick('[data-d="folded-state"]'),
    card: sections[1],
    head: app ? sections[1]?.querySelector('.head') : pick('[data-d="head"]'),
    toggle: app ? sections[1]?.querySelector('.toggle') : pick('[data-d="toggle"]'),
    title: app ? sections[1]?.querySelector('.title') : pick('[data-d="title"]'),
    kind: app ? sections[1]?.querySelector('.head .kind') : pick('[data-d="kind"]'),
    plan: app ? sections[1]?.querySelector('.plan') : pick('[data-d="plan"]'),
    rows: app ? sections[1]?.querySelector('.rows') : pick('[data-d="rows"]'),
    link: app ? pick('main .vv-prose a.vv-outline-link') : pick('[data-d="link"]'),
    badge: app ? rowAt(2)?.querySelector('ki-badge') : pick('[data-d="row-2"] ki-badge'),
  };
  for (const index of [0, 1, 2]) {
    parts[`row${index}`] = rowAt(index);
    parts[`row${index}Label`] = rowPart(index, 'label', '.label');
    parts[`row${index}Kind`] = rowPart(index, 'kind', '.kind');
    parts[`row${index}State`] = rowPart(index, 'state', '.state');
    parts[`row${index}Pov`] = rowPart(index, 'pov', '.pov');
    parts[`row${index}Words`] = rowPart(index, 'words', '.words');
  }
  const origin = parts.outline?.getBoundingClientRect();
  const out = {};
  for (const [name, el] of Object.entries(parts)) {
    if (!el) {
      out[name] = null;
      continue;
    }
    const r = el.getBoundingClientRect();
    const cs = getComputedStyle(el);
    out[name] = {
      left: r.left - origin.left,
      right: r.right - origin.left,
      top: r.top - origin.top,
      width: r.width,
      height: r.height,
      family: first(cs.fontFamily),
      size: cs.fontSize,
      weight: cs.fontWeight,
      lineHeight: cs.lineHeight,
      color: cs.color,
      letterSpacing: cs.letterSpacing,
      background: cs.backgroundColor,
      border: `${cs.borderTopWidth} ${cs.borderTopStyle} ${cs.borderTopColor}`,
      radius: cs.borderTopLeftRadius,
      decoration: `${cs.textDecorationLine} ${cs.textDecorationThickness} ${cs.textDecorationColor}`,
    };
  }
  const badge = parts.badge?.shadowRoot?.firstElementChild;
  out.badgeInner = badge ? { background: getComputedStyle(badge).backgroundColor, color: getComputedStyle(badge).color } : null;
  return out;
}

const SOURCE = `(${measureParts.toString()})`;
const FINISH = `(${finishAnimations.toString()})();`;

/** The measures of the view in the app. */
export const measureInApp = (browser) => browser.execute(`${FINISH} return ${SOURCE}('app');`);

/** The measures of the view on a rendered artboard. */
export const measureOnArtboard = (pwPage) => pwPage.evaluate(`${SOURCE}('drawing')`);
