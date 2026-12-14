// gdd:shell-6 — The modes Raíces and Cuaderno of the lateral match the canvas (Lateral.dc.html, light, and OscuroLateral.dc.html,
// dark): the headings of their groups, the rows of the views and of the notebook, their icons and the search of the roots. The
// mode Ramas is compared with the rest of the shell in shell.test.mjs. The rows the work has no documents for (La obra, Dónde
// estamos) are left out of the comparison, because the prepared work has none of those documents.
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, openPart2 } from '../support/design-page.mjs';
import { eventually, page } from '../support/ui.mjs';

/** What both pages measure in the mode that is shown: one function for the drawing and for the app. */
const MEASURE = `(function (nav) {
  const round = (n) => Math.round(n * 10) / 10;
  const shown = (el) => el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  const walk = (root) => { const out = []; const stack = [root]; while (stack.length) { const n = stack.pop(); if (n.nodeType === 1) out.push(n); if (n.children) stack.push(...[...n.children].reverse()); } return out; };
  const own = (el) => [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join(' ').replace(/\\s+/g, ' ').trim();
  const find = (text) => walk(nav).filter((e) => shown(e) && own(e) === text).pop() || null;
  const type = (el) => { const s = getComputedStyle(el); return [s.fontSize, s.fontWeight, s.color, s.textTransform, s.letterSpacing].join('|'); };
  const rowOf = (text) => {
    const t = find(text);
    const row = t && (t.closest('.vv-row') || t);
    if (!row) return null;
    const icon = row.querySelector('ki-icon');
    const s = getComputedStyle(row);
    return { h: round(row.getBoundingClientRect().height), radius: s.borderRadius, pad: s.padding, bg: s.backgroundColor, type: type(row), gap: s.gap,
      icon: icon ? [icon.getAttribute('name'), round(icon.getBoundingClientRect().width), getComputedStyle(icon).color].join('|') : null };
  };
  const head = (text) => { const t = find(text); const h = t && (t.closest('.vv-side-h') || t); return h ? { h: round(h.getBoundingClientRect().height), type: type(h), pad: getComputedStyle(h).padding } : null; };
  const search = nav.querySelector('input[type=search]') || nav.querySelector('ki-input');
  const box = search && (search.closest('label') || search);
  return {
    rows: Object.fromEntries(['Mapa', 'Cronología', 'Quién sabe qué', 'Canon', 'Decisiones', 'Revisiones', 'Entregas', 'Métricas'].map((t) => [t, rowOf(t)])),
    heads: Object.fromEntries(['Vistas', 'Fuente de la verdad', 'Memoria de la obra', 'Seguimiento'].map((t) => [t, head(t)])),
    search: box ? round(box.getBoundingClientRect().height) : null,
  };
})`;

const MODES = [['Raíces', 'raices', ['Mapa', 'Cronología', 'Quién sabe qué', 'Canon'], ['Vistas', 'Fuente de la verdad']], ['Cuaderno', 'cuaderno', ['Decisiones', 'Revisiones', 'Entregas', 'Métricas'], ['Memoria de la obra', 'Seguimiento']]];

for (const [appearance, board] of [['Light', 'Lateral'], ['Dark', 'OscuroLateral']]) {
  test(`shell-6 · in the ${appearance.toLowerCase()} appearance the modes Raíces and Cuaderno of the lateral match ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    const drawn = {};
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 1000 });
      for (const [, key] of MODES) {
        drawn[key] = await artboard.evaluate(`(${MEASURE})(document.querySelectorAll('nav[aria-label="Navegador del árbol"]')[${key === 'raices' ? 1 : 2}])`);
      }
    } finally {
      await renderer.close();
    }
    const opened = await openPart2(appearance);
    try {
      const d = new Differences(`the lateral does not match ${board}`);
      for (const [mode, key, rows, heads] of MODES) {
        await page(opened.browser, 'click', mode, 'navigator');
        await eventually(() => page(opened.browser, 'find', rows[0], 'navigator'), (hits) => hits.length > 0, { message: `the mode ${mode}` });
        // The first entry is the one the drawing marks as open, so it is opened here, as the author does.
        await page(opened.browser, 'click', rows[0], 'navigator');
        await eventually(() => opened.browser.execute((name) => [...document.querySelectorAll('nav[aria-label="Navegador del árbol"] [aria-current="page"]')].some((entry) => entry.textContent.trim() === name), rows[0]), Boolean, { message: `${rows[0]} marked` });
        const app = await opened.browser.execute(`return (${MEASURE})(document.querySelector('nav[aria-label="Navegador del árbol"]'))`);
        for (const row of rows) {
          const a = app.rows[row];
          const b = drawn[key].rows[row];
          if (!a || !b) { d.ok(`${mode}: the row «${row}» is in the app and in the drawing`, false); continue; }
          for (const field of ['h', 'radius', 'pad', 'type', 'gap', 'icon']) d.equal(`${mode}: the row «${row}»: ${field}`, a[field], b[field]);
        }
        for (const head of heads) {
          const a = app.heads[head];
          const b = drawn[key].heads[head];
          if (!a || !b) { d.ok(`${mode}: the heading «${head}» is in the app and in the drawing`, false); continue; }
          for (const field of ['h', 'type', 'pad']) d.equal(`${mode}: the heading «${head}»: ${field}`, a[field], b[field]);
        }
        if (key === 'raices') d.near('the search of the roots: height', app.search, drawn[key].search, 4);
      }
      d.assertNone();
    } finally {
      await opened.close();
    }
  });
}
