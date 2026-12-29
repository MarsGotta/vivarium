// The contrast of every text on screen, measured where it is drawn: WCAG relative luminance, 4.5:1 or more.
import assert from 'node:assert/strict';
import { eventually, finishAnimations } from './ui.mjs';

const SETTLED = `(${finishAnimations.toString()})();`;

// Visit the rendered tree, including slotted text and the text inside Kimen's shadow roots.
// Resolve transparent backgrounds through the same tree and apply ancestor opacity as a group
// before computing the WCAG relative luminance ratio.
export function textContrast() {
  const reports = [];
  const canvas = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
  const color = (css) => {
    canvas.clearRect(0, 0, 1, 1);
    canvas.fillStyle = css;
    canvas.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = canvas.getImageData(0, 0, 1, 1).data;
    return [r, g, b, a / 255];
  };
  const over = (top, below) => {
    const alpha = top[3] + below[3] * (1 - top[3]);
    const rgb = top.slice(0, 3).map((value, i) => alpha
      ? (value * top[3] + below[i] * below[3] * (1 - top[3])) / alpha : 0);
    return [...rgb, alpha];
  };
  const luminance = (rgba) => rgba.slice(0, 3).map((value) => {
    const srgb = value / 255;
    return srgb <= 0.04045 ? srgb / 12.92 : ((srgb + 0.055) / 1.055) ** 2.4;
  }).reduce((sum, channel, i) => sum + channel * [0.2126, 0.7152, 0.0722][i], 0);
  const surface = (paint, layers) => layers.reduceRight((top, { background, opacity }) => {
    const mixed = over(top, background);
    mixed[3] *= opacity;
    return mixed;
  }, paint);

  const pageBase = () => {
    const blackOrWhite = getComputedStyle(document.documentElement).colorScheme === 'dark' ? 0 : 255;
    return [blackOrWhite, blackOrWhite, blackOrWhite, 1];
  };

  function visit(node, layers = [], css) {
    if (node.nodeType === Node.TEXT_NODE) {
      const text = node.data.trim();
      if (!text || css.visibility !== 'visible') return;
      const range = document.createRange();
      range.selectNode(node);
      if (![...range.getClientRects()].some((box) => box.width > 0 && box.height > 0)) return;
      const base = pageBase();
      const foreground = color(css.webkitTextFillColor || css.color);
      // Text drawn fully transparent is not seen: the words a lateral label keeps whole for the screen reader are measured where they are
      // drawn, in its pseudo-element (below).
      if (foreground[3] === 0) return;
      const ink = luminance(over(surface(foreground, layers), base));
      const paper = luminance(over(surface([0, 0, 0, 0], layers), base));
      reports.push({ text, ratio: (Math.max(ink, paper) + 0.05) / (Math.min(ink, paper) + 0.05),
        foreground: css.color, backgrounds: layers.filter((layer) => layer.background[3]).map((layer) => layer.name) });
      return;
    }
    if (node.nodeType !== Node.ELEMENT_NODE || node.matches('script, style, svg, template')) return;
    const style = getComputedStyle(node);
    if (style.display === 'none' || Number(style.opacity) === 0) return;
    const next = [...layers, {
      background: color(style.backgroundColor), opacity: Number(style.opacity), name: style.backgroundColor,
    }];
    // The words a pseudo-element draws from an attribute (the lateral's cut labels, from data-shown) are seen as much as any text.
    for (const place of ['::before', '::after']) {
      const drawn = getComputedStyle(node, place);
      const words = drawn.content.match(/^"(.*)"$/s)?.[1]?.trim();
      if (!words || drawn.display === 'none' || drawn.visibility !== 'visible' || Number(drawn.opacity) === 0) continue;
      const foreground = color(drawn.color);
      if (foreground[3] === 0 || !node.getClientRects().length) continue;
      const ink = luminance(over(surface(foreground, next), pageBase()));
      const paper = luminance(over(surface([0, 0, 0, 0], next), pageBase()));
      reports.push({ text: words, ratio: (Math.max(ink, paper) + 0.05) / (Math.min(ink, paper) + 0.05),
        foreground: drawn.color, backgrounds: next.filter((layer) => layer.background[3]).map((layer) => layer.name) });
    }
    const slots = node.localName === 'slot' ? node.assignedNodes({ flatten: true }) : [];
    const children = slots.length ? slots : (node.shadowRoot || node).childNodes;
    for (const child of children) visit(child, next, style);
  }

  visit(document.documentElement);
  return reports;
}

export async function checkContrast(browser, screen, expected) {
  // A screen can still be filling in (a passage that loads after the document, a mention underlined inside a sentence),
  // so the texts are read again until every expected one shows, in one run or across consecutive runs.
  const shows = (runs) => {
    const joined = runs.map((run) => run.text).join('');
    return expected.every((text) => runs.some((run) => run.text.includes(text)) || joined.includes(text));
  };
  // A button half way from one colour to another is no colour of the design: it is measured where it stops.
  const measured = () => browser.execute(`${SETTLED} return (${textContrast.toString()})();`);
  let runs = await measured();
  if (!shows(runs)) runs = await eventually(measured, shows, { message: `${screen} shows its texts` }).catch(() => runs);
  const joined = runs.map((run) => run.text).join('');
  for (const text of expected) assert.ok(runs.some((run) => run.text.includes(text)) || joined.includes(text), `${screen} measures "${text}"`);
  const fails = runs.filter(({ ratio }) => ratio < 4.5);
  assert.deepEqual(fails.map(({ text, ratio, foreground, backgrounds }) =>
    `${ratio.toFixed(2)}:1 "${text}" ${foreground} over ${backgrounds.join(' / ')}`), [], screen);
}

