// The measures the design checks of the Escaleta's views compare (outline-view-design-1 to -3): the Recorrido and the Tablero
// in the app, and the same parts on the artboards that draw them ("design/canvas/DocEscaleta.dc.html",
// "OscuroDocEscaleta.dc.html", "DocEscaletaTablero.dc.html"). `measureOutline` runs inside the page, as plain source: the same
// function reads the app (through WebDriver) and the drawing (through Playwright). Both draw the parts with the boards' own
// classes (`.de-*`, `.dt-*`).
import { finishAnimations } from './ui.mjs';

export function measureOutline(side, which) {
  const first = (family) => (family || '').split(',')[0].trim().replace(/^["']|["']$/g, '');
  const app = side === 'app';
  const recorrido = which === 'recorrido';
  const root = recorrido
    ? (app ? document.querySelector('vv-outline-recorrido') : document.querySelector('main .de-wrap'))
    : (app ? document.querySelector('vv-outline-board .dt-main') : document.querySelector('main.dt-main'));
  if (!root) return null;
  const one = (selector) => root.querySelector(selector);
  const parts = recorrido
    ? {
      head: one('.de-head'),
      eyebrow: one('.de-head p.vv-meta'),
      title: one('.de-head h1'),
      sum: one('.de-sum'),
      stat: one('.de-stat b'),
      statLabel: one('.de-stat span'),
      progress: one('.de-stat ki-progress'),
      card: one('.de-card'),
      cardHeading: one('.de-card h2.vv-doc-h2'),
      legend: one('.de-legend'),
      shape: one('.de-legend .vv-st[data-st="pub"]'),
      pov: one('.de-legend .vv-pov'),
      linesButton: one('.de-legend ki-button'),
      label: one('.de-grid .de-lbl'),
      labelName: one('.de-grid .de-lbl b'),
      stop: one('.de-stop'),
      dotPublished: one('.de-dot[data-st="pub"]'),
      dotDraft: one('.de-dot[data-st="bor"]'),
      dotToWrite: one('.de-dot[data-st="no"]'),
      here: one('.de-here'),
      selected: one('.de-sel'),
      stationName: one('.de-ename'),
      stationDay: one('.de-edate'),
      row: one('.de-row'),
      chapter: one('.de-cap[data-h="1"]'),
      chapterOther: one('.de-cap[data-h="2"]'),
      eve: one('.de-vis'),
      undecided: one('.de-vis i'),
      lane: one('.de-row .de-lane[data-c="on"]'),
      markCentre: one('.de-lane[data-c="on"] .de-mk[data-v="2"]'),
      mark: one('.de-lane[data-c="off"] .de-mk[data-v="2"]'),
      key: one('.de-key'),
      square: one('.de-sq[data-st="pub"]'),
      squareDraft: one('.de-sq[data-st="bor"]'),
      squareToWrite: one('.de-sq[data-st="no"]'),
      section: one('.de-sec h2'),
      sectionMeta: one('.de-sec h2 .vv-meta'),
      sectionButton: one('.de-sec ki-button'),
      strip: one('.de-strip'),
      unit: one('.de-part[data-st="pub"]'),
      unitCurrent: one('.de-part[data-cur]'),
      unitName: one('.de-part h3'),
      unitPov: one('.de-part .vv-pov[data-h="2"]'),
      unitLine: one('.de-part p'),
      unitFoot: one('.de-part footer'),
    }
    : {
      top: one('.dt-top'),
      title: one('.dt-top h1'),
      hint: one('.dt-top > .vv-meta'),
      segment: one('.dt-top .vv-seg'),
      segmentOn: one('.dt-top .vv-seg [aria-pressed="true"]'),
      chip: one('.dt-top .vv-chip'),
      board: one('.dt-board'),
      column: one('.dt-col'),
      columnHead: one('.dt-colh'),
      columnName: one('.dt-colh b'),
      columnMeta: one('.dt-colh span:last-child'),
      columnNumber: one('.dt-colh .dt-n[data-st="pub"]'),
      caption: one('.dt-cap'),
      captionPov: one('.dt-cap .vv-pov'),
      card: one('.dt-card[data-st="pub"]'),
      cardEve: one('.dt-card[data-h="3"]'),
      cardName: one('.dt-card h3'),
      cardState: one('.dt-card h3 .vv-st'),
      cardLine: one('.dt-card p'),
      initials: one('.dt-card .vv-ini'),
      cardCurrent: one('.dt-card[data-cur]'),
      cardToWrite: one('.dt-card[data-st="no"][data-h="2"]'),
      add: one('.dt-add'),
    };
  const anchor = recorrido ? parts.head : parts.top;
  const origin = anchor?.getBoundingClientRect();
  // The pane a view scrolls in takes its scrollbar out of the width; the drawing has none.
  const pane = app ? root.closest('.pane') : null;
  const out = { scrollbar: pane ? pane.offsetWidth - pane.clientWidth : 0 };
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
      backgroundImage: cs.backgroundImage,
      border: `${cs.borderLeftWidth} ${cs.borderLeftStyle} ${cs.borderLeftColor}`,
      borderTop: `${cs.borderTopWidth} ${cs.borderTopStyle} ${cs.borderTopColor}`,
      borderBottom: `${cs.borderBottomWidth} ${cs.borderBottomStyle} ${cs.borderBottomColor}`,
      radius: cs.borderTopLeftRadius,
      padding: cs.padding,
      shadow: cs.boxShadow,
      gap: cs.gap,
    };
  }
  return out;
}

const SOURCE = `(${measureOutline.toString()})`;
const FINISH = `(${finishAnimations.toString()})();`;

/** The measures of one of the Escaleta's views in the app. */
export const measureOutlineInApp = (browser, which) => browser.execute(`${FINISH} return ${SOURCE}('app', ${JSON.stringify(which)});`);

/** The measures of one of the Escaleta's views on a rendered artboard. */
export const measureOutlineOnArtboard = (pwPage, which) => pwPage.evaluate(`${SOURCE}('drawing', ${JSON.stringify(which)})`);
