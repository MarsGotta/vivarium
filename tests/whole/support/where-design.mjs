// The measures where-view-design compares: «Dónde estamos» as a view in the app, and the same parts on the artboard that
// draws it ("design/canvas/DocDonde.dc.html"). The view keeps the board's own class names, so `measureParts` runs inside
// either page, as plain source, and finds each part with one selector from the corner of the view (`.dw-wrap`).
import { finishAnimations } from './ui.mjs';

export function measureParts(root) {
  const first = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
  const wrap = document.querySelector(root);
  const pick = (selector) => wrap?.querySelector(selector) ?? null;
  const parts = {
    bar: pick('p.vv-meta'),
    pin: pick('p.vv-meta ki-icon'),
    // The board draws the day as the page's h1; in the app the document's own title is that, and the day an h2 above it.
    day: pick(':scope > h1') ?? pick(':scope > h2.day'),
    hero: pick('.dw-hero'),
    next: pick('.dw-next'),
    nextEyebrow: pick('.dw-next .vv-eyebrow'),
    nextTitle: pick('.dw-next h2'),
    nextLine: pick('.dw-next p'),
    keepWriting: pick('.dw-next ki-button'),
    words: pick('.dw-next span.vv-meta'),
    season: pick('.dw-hero section.dw-box'),
    seasonTitle: pick('.dw-hero section.dw-box h2'),
    seasonMeta: pick('.dw-hero section.dw-box h2 .vv-meta'),
    stops: pick('.dw-season'),
    stopOut: pick('.dw-stop i[data-st="pub"]'),
    stopNow: pick('.dw-stop i[data-st="bor"]'),
    stopAhead: pick('.dw-stop i[data-st="no"]'),
    progress: pick('.dw-hero ki-progress'),
    figures: pick('.dw-hero dl'),
    figureTerm: pick('.dw-hero dl dt'),
    figureValue: pick('.dw-hero dl dd'),
    calendar: pick('section.dw-box[aria-label="Calendario de publicación"]'),
    calendarTitle: pick('section.dw-box[aria-label="Calendario de publicación"] h2'),
    buffer: pick('.vv-chip'),
    strip: pick('.dw-cal'),
    dayOut: pick('.dw-day[data-st="pub"]'),
    dayOutDot: pick('.dw-day[data-st="pub"] .dw-pt'),
    dayToday: pick('.dw-day[data-st="hoy"]'),
    dayTodayNumber: pick('.dw-day[data-st="hoy"] .dw-n'),
    dayPlanned: pick('.dw-day[data-st="plan"]'),
    dayPlannedDot: pick('.dw-day[data-st="plan"] .dw-pt'),
    dayLetter: pick('.dw-day .dw-wd'),
    grid: pick('.dw-grid'),
    since: pick('.dw-grid section.dw-box'),
    sinceTitle: pick('.dw-grid section.dw-box h2'),
    feedLine: pick('.dw-feed > li'),
    feedDate: pick('.dw-feed .dw-d'),
    feedMark: pick('.dw-feed .dw-b'),
    feedDecision: pick('.dw-feed .dw-b[data-k="dec"]'),
    feedClose: pick('.dw-feed .dw-b[data-k="close"]'),
    item: pick('.dw-item'),
    itemTitle: pick('.dw-item b'),
    itemLine: pick('.dw-item b + span, .dw-item div span'),
    itemCount: pick('.dw-item .vv-count'),
    note: pick('.dw-note'),
  };
  const origin = wrap?.getBoundingClientRect();
  const out = { wrapWidth: origin?.width ?? null, wrapTop: origin?.top ?? null };
  for (const [name, el] of Object.entries(parts)) {
    if (!el || !origin) {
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
      shadow: cs.boxShadow,
      gap: cs.columnGap,
      columns: cs.gridTemplateColumns,
    };
  }
  return out;
}

const SOURCE = `(${measureParts.toString()})`;
const FINISH = `(${finishAnimations.toString()})();`;

/** The measures of the view in the app. */
export const measureInApp = (browser) => browser.execute(`${FINISH} return ${SOURCE}('vv-where-we-are-view .dw-wrap');`);

/** The measures of the view on a rendered artboard. */
export const measureOnArtboard = (pwPage) => pwPage.evaluate(`${SOURCE}('.dw-wrap')`);
