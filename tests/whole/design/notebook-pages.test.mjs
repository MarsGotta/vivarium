// gdd:notebook-10 — The pages of the Cuaderno match their artboards, light and dark: Decisiones and Revisiones (Cuaderno.dc.html,
// CuadernoRevisiones.dc.html) and Entregas (Entregas.dc.html), with their Oscuro twins. Each value is read from the drawing
// and from the app by the same function.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { launchApp } from '../support/app.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { notebookSpace, openNotebook, WORK } from '../support/notebook.mjs';
import { NOW, makeStateSpace, withState } from '../support/publication.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openView, openWork } from '../support/ui.mjs';

/** What both the drawing and the app are measured by on a page of decisions (or of revisions). */
function measureList(withFilters) {
  const props = (el) => {
    if (!el) return null;
    const css = getComputedStyle(el);
    return ['fontFamily', 'fontSize', 'lineHeight', 'fontWeight', 'color', 'backgroundColor', 'borderRadius', 'letterSpacing', 'textTransform'].map((name) => css[name]).join('|');
  };
  const pick = (root, selectors) => selectors.map((selector) => root.querySelector(selector)).find(Boolean) ?? null;
  const main = [...document.querySelectorAll('main')].find((item) => item.getClientRects().length > 0);
  // The eyebrow is «Cuaderno» in the meta type with the notebook in moss (PropCuaderno).
  const eyebrow = main.querySelector('.vv-meta');
  const icon = eyebrow?.querySelector('ki-icon');
  const heading = main.querySelector('h1');
  const intro = heading.nextElementSibling;
  const pending = document.querySelector('.vv-nrow[data-standing="pending"], li[data-standing="pending"]');
  const decided = document.querySelector('.vv-nrow[data-standing="decided"], li[data-standing="decided"]');
  const row = (el) => el && ({
    title: props(pick(el, ['h3', '.entry-title'])),
    gist: props(pick(el, ['p', '.entry-gist'])),
    meta: props(pick(el, ['.vv-nmeta', '.entry-meta'])),
    // A Kimen badge sets its own type face, so the badge is compared by size, weight and colour.
    state: props(pick(el, ['ki-badge', '.vv-nrow-top > .vv-meta', '.standing']))?.split('|').slice(pick(el, ['ki-badge']) ? 1 : 0).join('|'),
    stateTag: pick(el, ['ki-badge', '.vv-nrow-top > .vv-meta', '.standing'])?.localName ?? null,
    link: props(pick(el, ['.vv-nmeta a', '.entry-meta .link'])),
    surface: `${getComputedStyle(el).backgroundColor}|${getComputedStyle(el).borderTopLeftRadius}`,
  });
  const chips = [...main.querySelectorAll('.vv-chip')].map((chip) => ({ pressed: chip.getAttribute('aria-pressed') === 'true', css: props(chip), padding: getComputedStyle(chip).padding, height: Math.round(chip.getBoundingClientRect().height) }));
  // From the inside of the page's top edge: the drawing draws its line on the page, the app on the bar above it.
  const top = main.getBoundingClientRect().top + parseFloat(getComputedStyle(main).borderTopWidth);
  const text = (el) => el.getBoundingClientRect().top - top;
  return {
    eyebrow: props(eyebrow),
    eyebrowIcon: icon ? `${icon.getAttribute('name')}|${getComputedStyle(icon).color}|${Math.round(icon.getBoundingClientRect().width)}` : null,
    heading: props(heading),
    headingTop: Math.round(text(heading)),
    intro: props(intro),
    introGap: Math.round(intro.getBoundingClientRect().top - heading.getBoundingClientRect().bottom),
    chips: withFilters ? chips : [],
    chipsGap: withFilters ? Math.round(chips[0] ? main.querySelector('.vv-chip').getBoundingClientRect().top - intro.getBoundingClientRect().bottom : 0) : 0,
    pending: withFilters ? row(pending) : null,
    decided: row(decided),
  };
}

/** What both are measured by on a month of Entregas. */
function measureMonth() {
  const props = (el) => {
    if (!el) return null;
    const css = getComputedStyle(el);
    return ['fontFamily', 'fontSize', 'lineHeight', 'fontWeight', 'color', 'backgroundColor', 'borderRadius', 'boxShadow', 'letterSpacing'].map((name) => css[name]).join('|');
  };
  const box = (el) => (el ? `${Math.round(el.getBoundingClientRect().width)}x${Math.round(el.getBoundingClientRect().height)}` : null);
  const pick = (selectors) => selectors.map((selector) => document.querySelector(selector)).find(Boolean) ?? null;
  const main = [...document.querySelectorAll('main')].find((item) => item.getClientRects().length > 0);
  const heading = main.querySelector('h1');
  const note = heading.nextElementSibling;
  const day = pick(['.vv-cal-d:not([data-off]):not([data-today])', '.day:not(.blank):not([data-today])']);
  const today = pick(['.vv-cal-d[data-today]', '.day[data-today]']);
  const weekdays = pick(['.vv-cal-dow span', '.dow']);
  const title = pick(['main [style*="min-width: 128px"]', '.months .month-title']);
  const swatches = [...document.querySelectorAll('.vv-cal-it[style*="width: 14px"], .swatch')];
  const drawn = { approved: 'apr', scheduled: 'prog', planned: 'prev' };
  const entry = (state) => pick([`.vv-cal-it${state === 'published' ? ':not([data-s])' : `[data-s="${drawn[state]}"]`}:not([style])`, `.entry[data-shown="${state}"]`]);
  const outside = pick(['.vv-cal-d[data-off]', '.day.blank']);
  const icon = main.querySelector('.vv-meta ki-icon');
  const rows = [...document.querySelectorAll('.vv-cal-wk, .week.row')].map((row) => Math.round(row.getBoundingClientRect().height));
  const surfaces = (el) => (el ? `${getComputedStyle(el).backgroundColor}|${getComputedStyle(el).borderTopColor}|${getComputedStyle(el).borderTopLeftRadius}|${getComputedStyle(el).padding}|${getComputedStyle(el).minHeight}` : null);
  return {
    eyebrow: props(main.querySelector('.vv-meta')),
    eyebrowIcon: icon ? `${icon.getAttribute('name')}|${getComputedStyle(icon).color}` : null,
    heading: props(heading),
    note: props(note),
    month: props(title),
    monthBox: box(title),
    weekday: props(weekdays),
    day: surfaces(day),
    today: surfaces(today),
    number: props(day?.firstElementChild),
    published: props(entry('published')),
    approved: props(entry('approved')),
    planned: props(entry('planned')),
    scheduled: props(entry('scheduled')),
    // A day of the month beside it is drawn by its number alone, on no card.
    outside: `${surfaces(outside)}|${outside?.textContent.trim() ? 'numbered' : 'empty'}`,
    // Every week of the month is as tall as the others.
    evenRows: new Set(rows).size === 1,
    swatches: swatches.map((swatch) => `${box(swatch)}|${getComputedStyle(swatch).backgroundColor}|${getComputedStyle(swatch).borderTopLeftRadius}`),
  };
}

function compare(what, actual, expected, d = new Differences(what)) {
  for (const [key, value] of Object.entries(expected)) {
    if (Array.isArray(value)) {
      d.equal(`${what}: ${key} (count)`, (actual[key] ?? []).length, value.length);
      value.forEach((item, at) => {
        if (item && typeof item === 'object') for (const [field, drawn] of Object.entries(item)) d.equal(`${what}: ${key}[${at}].${field}`, actual[key]?.[at]?.[field], drawn);
        else d.equal(`${what}: ${key}[${at}]`, actual[key]?.[at], item);
      });
    } else if (value && typeof value === 'object') {
      for (const [field, drawn] of Object.entries(value)) d.equal(`${what}: ${key}.${field}`, actual[key]?.[field], drawn);
    } else {
      d.equal(`${what}: ${key}`, actual[key], value);
    }
  }
  return d;
}

/** The month the work is in: a published part, an approved one, one scheduled with its day and one that is only planned, all in December 2026. */
function monthSpace() {
  const space = makeStateSpace({ part1: { status: 'stable', published: '2026-12-05' }, part2: { status: 'approved', planned: '2026-12-12' } });
  const folder = path.join(space, WORK, 'branches/ep3-harvest-festival/ch-05-iris');
  mkdirSync(folder, { recursive: true });
  const part = (order) => Buffer.from(`---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: ${order}\n---\n\nUna parte más.\n`);
  writeFileSync(path.join(folder, 'part-3.md'), withState(part(3), 'draft', { planned: '2026-12-20' }));
  writeFileSync(path.join(folder, 'part-4.md'), withState(part(4), 'scheduled', { planned: '2026-12-16' }));
  return space;
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  for (const [name, board, section, filters] of [['decisions', 'Cuaderno', 'Decisiones', true], ['revisions', 'CuadernoRevisiones', 'Revisiones', false]]) {
    test(`notebook-10 · the page of the ${name} matches ${prefix}${board}.dc.html in ${appearance}`, async (t) => {
      const renderer = await artboardRenderer();
      t.after(() => renderer.close());
      const drawing = await renderer.render(prefix + board);
      const drawn = await drawing.page.evaluate(measureList, filters);
      const space = notebookSpace();
      t.after(() => removeSpace(space));
      const app = await launchApp(space, { appearance });
      t.after(() => app.close());
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openWork(browser);
      await openNotebook(browser, section);
      if (filters) await eventually(() => browser.execute(() => Boolean(document.querySelector('li[data-standing="pending"]'))), Boolean, { message: 'the decision that waits for the text' });
      const shown = await browser.execute(measureList, filters);
      const d = new Differences(`the page of the ${name} does not match ${prefix}${board}`);
      for (const key of ['eyebrow', 'eyebrowIcon', 'heading', 'headingTop', 'intro', 'introGap']) d.equal(key, shown[key], drawn[key]);
      if (filters) {
        d.equal('the filters (count)', shown.chips.length, drawn.chips.length);
        drawn.chips.forEach((chip, at) => {
          d.equal(`filter ${at}: pressed`, shown.chips[at]?.pressed, chip.pressed);
          d.equal(`filter ${at}: look`, shown.chips[at]?.css, chip.css);
          d.equal(`filter ${at}: height`, shown.chips[at]?.height, chip.height);
        });
        d.equal('the gap between the intro and the filters', shown.chipsGap, drawn.chipsGap);
        compare('the decision that waits', { pending: shown.pending }, { pending: drawn.pending }, d);
        compare('a decision that is decided', { decided: shown.decided }, { decided: drawn.decided }, d);
      }
      d.assertNone();
    });
  }

  test(`notebook-10 · Entregas matches ${prefix}Entregas.dc.html in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawing = await renderer.render(prefix + 'Entregas');
    const drawn = await drawing.page.evaluate(measureMonth);
    const space = monthSpace();
    t.after(() => removeSpace(space));
    const app = await launchApp(space, { appearance, env: { VIVARIUM_DEBUG_NOW: NOW } });
    t.after(() => app.close());
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openWork(browser);
    await openView(browser, 'Entregas');
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-calendar .entry').length), (count) => count >= 4, { message: 'the four parts of the month' });
    const shown = await browser.execute(measureMonth);
    const d = new Differences(`Entregas does not match ${prefix}Entregas.dc.html`);
    // Today is the author's own clock, so the cell marked «hoy» is only compared when the month is this one.
    const { today: _today, ...rest } = drawn;
    compare('Entregas', shown, rest, d);
    d.assertNone();
  });
}
