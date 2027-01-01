// gdd:look-1, look-2, look-4, look-6
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { HEADER_DATE, LIBRARY_DATE, openPart, openSettings, seedDate } from '../support/appearance.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const BRANCH_DATE = 'button[aria-label^="Entrega prevista:"]';
// PropBiblioteca: the delivery is the last line of the card's quiet footer, a short date with no icon.
const DELIVERY = 'vv-tree-card .featured .delivery';
const THEME = '[role="group"][aria-label="Tema"]';
const APP_THEME = 'ki-segmented-control[label="Tema"]';

function styles(selector) {
  const elements = [...document.querySelectorAll(selector)];
  return elements.map((element) => {
    const icon = element.querySelector('ki-icon');
    // A segment draws its button inside itself.
    const drawn = element.localName === 'ki-segment' ? element.shadowRoot.querySelector('button') : element;
    const css = getComputedStyle(drawn);
    return {
      text: element.textContent.replace(/\s+/g, ' ').trim(),
      color: css.color, background: css.backgroundColor, fontSize: css.fontSize,
      fontWeight: css.fontWeight, radius: css.borderTopLeftRadius,
      gap: css.columnGap, padding: [css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft],
      height: css.height === 'auto' ? null : Math.round(drawn.getBoundingClientRect().height),
      icon: icon && [icon.getAttribute('name'), getComputedStyle(icon).width, getComputedStyle(icon).height],
      pressed: element.getAttribute('aria-pressed') ?? drawn.getAttribute('aria-checked'),
    };
  });
}

function dateField(selector) {
  const popover = document.querySelector(selector);
  const component = popover.querySelector('ki-input');
  const label = component?.shadowRoot.querySelector('[part="label"]') ?? popover.querySelector('label span');
  const field = component?.shadowRoot.querySelector('[part="field"]') ?? popover.querySelector('input');
  const text = component?.shadowRoot.querySelector('input') ?? field;
  const origin = popover.getBoundingClientRect();
  const box = (element) => {
    const { left, top, width, height } = element.getBoundingClientRect();
    return [left - origin.left, top - origin.top, width, height].map(Math.round);
  };
  const labelStyle = getComputedStyle(label);
  const fieldStyle = getComputedStyle(field);
  const textStyle = getComputedStyle(text);
  return {
    popover: [origin.width, origin.height],
    label: [label.textContent.trim(), box(label), labelStyle.color, labelStyle.fontSize, labelStyle.fontWeight,
      labelStyle.lineHeight, labelStyle.paddingInlineStart],
    field: [box(field), fieldStyle.backgroundColor, fieldStyle.borderTopColor, fieldStyle.borderTopLeftRadius,
      textStyle.color, textStyle.fontSize, textStyle.fontWeight, textStyle.lineHeight],
  };
}

// Visit the rendered tree, including slotted text and the text inside Kimen's shadow roots.
// Resolve transparent backgrounds through the same tree and apply ancestor opacity as a group
// before computing the WCAG relative luminance ratio.
function textContrast() {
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

  function visit(node, layers = [], css) {
    if (node.nodeType === Node.TEXT_NODE) {
      const text = node.data.trim();
      if (!text || css.visibility !== 'visible') return;
      const range = document.createRange();
      range.selectNode(node);
      if (![...range.getClientRects()].some((box) => box.width > 0 && box.height > 0)) return;
      const blackOrWhite = getComputedStyle(document.documentElement).colorScheme === 'dark' ? 0 : 255;
      const base = [blackOrWhite, blackOrWhite, blackOrWhite, 1];
      const foreground = color(css.webkitTextFillColor || css.color);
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
    const slots = node.localName === 'slot' ? node.assignedNodes({ flatten: true }) : [];
    const children = slots.length ? slots : (node.shadowRoot || node).childNodes;
    for (const child of children) visit(child, next, style);
  }

  visit(document.documentElement);
  return reports;
}

async function checkContrast(browser, screen, expected) {
  const runs = await browser.execute(textContrast);
  for (const text of expected) assert.ok(runs.some((run) => run.text.includes(text)), `${screen} measures "${text}"`);
  const fails = runs.filter(({ ratio }) => ratio < 4.5);
  assert.deepEqual(fails.map(({ text, ratio, foreground, backgrounds }) =>
    `${ratio.toFixed(2)}:1 "${text}" ${foreground} over ${backgrounds.join(' / ')}`), [], screen);
}

for (const appearance of ['light', 'dark']) {
  test(`look-6 · date and Settings match the artboards and all main-screen text contrasts in ${appearance}`, async (t) => {
    const space = makeSpace();
    t.after(() => removeSpace(space));
    seedDate(space);
    const app = await launchApp(space, { appearance });
    t.after(() => app.close());
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());

    const { browser } = app;
    const prefix = appearance === 'dark' ? 'Oscuro' : '';
    await sizeViewport(browser, 1440, 900);
    await waitForLibrary(browser);
    // No board of 24 December draws the card's next delivery (library-entry checks it reads as the card's other lines): only that it
    // is there is asked here.
    await eventually(async () => (await browser.execute(styles, DELIVERY))[0]?.text ?? '', (text) => text.startsWith('Próxima entrega prevista: '), { message: 'the next delivery on the card' });
    await checkContrast(browser, 'the library', ['Biblioteca', 'Tidewater', LIBRARY_DATE]);

    await openSettings(browser);
    const theme = appearance === 'dark' ? 'Oscuro' : 'Claro';
    await page(browser, 'click', theme);
    await eventually(() => browser.execute((theme) =>
      document.querySelector('ki-segment.chosen')?.textContent.trim() === theme, theme), Boolean);
    const settings = (await renderer.render(`${prefix}AjustesSecciones`, { height: 1500 })).page;
    // In the dark the chosen choice is a lighter pill on its track than the drawn one, so that it never shows by bold text alone
    // (the design review of December, kept in panel.css): that one colour is left out.
    const choices = (found) => found.map((item) => (appearance === 'dark' && item.pressed === 'true' ? { ...item, background: null } : item));
    assert.deepEqual(choices(await browser.execute(styles, `${APP_THEME}, ${APP_THEME} ki-segment`)), choices(await settings.evaluate(styles, `${THEME}, ${THEME} button`)));
    await checkContrast(browser, 'Settings', ['Ajustes', 'Apariencia', 'Tema', 'Claro', 'Oscuro', 'Como el sistema']);

    await browser.switchToWindow('main');
    await openPart(browser);
    const main = (await renderer.render(`${prefix}Main`)).page;
    // The board's date is its own example (Main of 24-12 writes «dom 13 dic»): what is compared is how the line is set.
    const setAs = (found) => found.map(({ text, ...rest }) => ({ ...rest, shown: text.startsWith('Prevista ') }));
    assert.deepEqual(setAs(await browser.execute(styles, BRANCH_DATE)), setAs(await main.evaluate(styles, BRANCH_DATE)));
    await checkContrast(browser, 'the workspace', [HEADER_DATE, 'Parte (II)', 'El muelle olía a sal']);

    await page(browser, 'click', HEADER_DATE, 'editor');
    assert.deepEqual(await browser.execute((button) => {
      const field = document.querySelector('[role="dialog"] input');
      const trigger = document.querySelector(button);
      const popover = field.closest('form').getBoundingClientRect();
      const anchor = trigger.getBoundingClientRect();
      return [field.type, getComputedStyle(field).colorScheme, popover.left - anchor.left, popover.top - anchor.bottom];
    }, BRANCH_DATE), ['date', appearance, 0, 8]);
    const popover = (await renderer.render(`${prefix}EstadosOficio`, { height: 1500 })).page;
    const drawnPopover = '.vv-pop:has(ki-input[type="date"])';
    for (const child of ['> span:first-child', '> span.vv-meta', 'ki-button']) {
      assert.deepEqual(await browser.execute(styles, `[role="dialog"] ${child}`),
        await popover.evaluate(styles, `${drawnPopover} ${child}`));
    }
    assert.deepEqual(await browser.execute(dateField, 'form[popover]'), await popover.evaluate(dateField, drawnPopover));
    await checkContrast(browser, 'the date popover', ['Entrega prevista', 'Fecha', 'Guardar', 'Quitar fecha']);

    await sizeViewport(browser, 960, 600);
    assert.deepEqual(await browser.execute(() => {
      const form = document.querySelector('form[popover]');
      const box = form.getBoundingClientRect();
      const field = form.querySelector('input');
      const picker = field.getBoundingClientRect();
      const visible = (selector) => document.querySelector(selector).getBoundingClientRect().width > 0;
      return {
        // Below 1200 points the panel folds by itself (PropModelo); the lateral stays.
        panels: visible('vv-navigator nav') && !visible('vv-panel aside'),
        inWindow: box.left >= 0 && box.right <= innerWidth && box.top >= 0 && box.bottom <= innerHeight,
        picker: document.elementFromPoint(picker.right - 10, picker.top + picker.height / 2) === field,
      };
    }), { panels: true, inWindow: true, picker: true });

    await page(browser, 'click', 'Quitar fecha', 'dialog');
    await eventually(() => page(browser, 'find', 'Sin fecha', 'editor'), (matches) => matches.length === 1);
    await page(browser, 'click', 'Sin fecha', 'editor');
    assert.deepEqual(await page(browser, 'find', 'Quitar fecha', 'dialog'), []);
    await checkContrast(browser, 'the undated popover', ['Entrega prevista', 'Fecha', 'Guardar']);
  });
}
