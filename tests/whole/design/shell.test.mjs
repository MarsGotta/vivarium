// gdd:shell-1 … shell-4 — The five fixed zones of the workspace match the December proposal on the canvas, light and dark, at
// 1440×900: the bar (BarraTitulo), the lateral with its three modes (Navegador), the writing screen (Main, SinIA) and the status
// bar (BarraEstado). Each test renders the artboard in WebKit and the app with the same appearance, measures the same things in
// both with one page-side function (heights, tops, radius, type size and weight, colors) and compares them. The width of a word is
// not compared, because the drawing is rendered without the fonts the app ships.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, openPart2 } from '../support/design-page.mjs';
import { eventually, page } from '../support/ui.mjs';

/** What both pages measure: one function, run on the drawing and on the app. */
const MEASURE = `(function () {
  const round = (n) => Math.round(n * 10) / 10;
  const shown = (el) => el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  const walk = (root) => { const out = []; const stack = [root]; while (stack.length) { const n = stack.pop(); if (n.nodeType === 1) out.push(n); if (n.children) stack.push(...[...n.children].reverse()); } return out; };
  const textOf = (el) => (el.getAttribute('label') || el.getAttribute('aria-label') || el.textContent).replace(/\\s+/g, ' ').trim();
  const own = (el) => [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join(' ').replace(/\\s+/g, ' ').trim();
  const byText = (root, text) => walk(root).filter((e) => shown(e) && own(e) === text).pop() || null;
  const type = (el) => { const s = getComputedStyle(el); return { size: s.fontSize, weight: s.fontWeight, color: s.color, transform: s.textTransform, spacing: s.letterSpacing, line: s.lineHeight }; };
  const box = (el, base) => { const r = el.getBoundingClientRect(); const o = base ? base.getBoundingClientRect() : { left: 0, top: 0 }; return { l: round(r.left - o.left), t: round(r.top - o.top), w: round(r.width), h: round(r.height) }; };
  const frame = (el) => { const s = getComputedStyle(el); return { bg: s.backgroundColor, radius: s.borderRadius, shadow: s.boxShadow, border: s.borderTopWidth + ' ' + s.borderTopColor, pad: s.padding }; };

  const header = walk(document.body).find((e) => e.localName === 'header' && shown(e));
  const nav = walk(document.body).find((e) => e.localName === 'nav' && e.getAttribute('aria-label') === 'Navegador del árbol');
  const footer = walk(document.body).find((e) => e.localName === 'footer' && shown(e));
  const main = walk(document.body).find((e) => e.localName === 'main' && shown(e));
  const panel = walk(document.body).find((e) => e.localName === 'aside' && e.getAttribute('aria-label') === 'Panel');

  const controls = walk(header).filter((e) => ['ki-icon-button', 'ki-button'].includes(e.localName) || (e.localName === 'button' && e.classList.contains('vv-chip')))
    .filter((e) => shown(e)).map((e) => ({ name: textOf(e), ...box(e, header), tag: e.localName }));
  const seg = nav.querySelector('.vv-seg');
  const segs = [...seg.children].map((e) => ({ text: e.textContent.trim(), current: e.getAttribute('aria-current') === 'page', ...box(e, seg), ...type(e), ...frame(e) }));
  const side = [...nav.querySelectorAll('.vv-side-h')].filter(shown)[0];
  const row = (text) => { const t = byText(nav, text); const r = t && (t.closest('[role=treeitem]') || t.closest('.vv-row')); return r ? { ...box(r, nav), ...frame(r), ...type(r), meta: r.querySelector('.vv-row-meta') ? type(r.querySelector('.vv-row-meta')) : null } : null; };
  const ini = nav.querySelector('.vv-ini');
  const spaceRow = ini && ini.closest('.vv-row');
  const h1 = main.querySelector('h1');
  const reading = walk(main).filter((e) => shown(e) && /min de lectura$/.test(own(e)))[0];
  const badge = walk(main).find((e) => e.localName === 'ki-badge' && shown(e));
  const prepare = walk(main).find((e) => e.localName === 'button' && shown(e) && /^Preparar/.test(e.textContent.trim()));
  const tabs = panel && panel.querySelector('.vv-tab-line');
  const tab = tabs && [...tabs.children].find((e) => e.getAttribute('aria-current') === 'page');
  const dots = [...footer.querySelectorAll('span')].filter((e) => e.getAttribute('aria-hidden') === 'true' || e.classList.contains('dot'));
  const dot = dots.find((e) => Math.round(e.getBoundingClientRect().width) === 7);
  return {
    header: { h: round(header.getBoundingClientRect().height), controls },
    lateral: { w: round(nav.getBoundingClientRect().width), seg: { ...box(seg, nav), ...frame(seg), items: segs }, side: side ? { ...box(side, nav), ...type(side), line: getComputedStyle(side).position } : null,
      rows: { episode: row('Episodio 3'), chapter: row('Capítulo 5'), part: row('Parte (II)'), published: row('Parte (I)') },
      foot: spaceRow ? { top: round(nav.getBoundingClientRect().bottom - spaceRow.getBoundingClientRect().bottom), h: round(spaceRow.getBoundingClientRect().height), ini: { ...box(ini), ...type(ini), bg: getComputedStyle(ini).backgroundColor, radius: getComputedStyle(ini).borderRadius } } : null },
    centre: { title: h1 ? type(h1) : null, titleBox: h1 ? box(h1, main) : null, reading: reading ? type(reading) : null, badge: badge ? box(badge) : null,
      prepare: prepare ? { ...box(prepare, main), ...frame(prepare), ...type(prepare) } : null },
    panel: { w: panel ? round(panel.getBoundingClientRect().width) : null, tabs: tabs ? box(tabs, panel) : null, tab: tab ? { ...box(tab, panel), ...type(tab), border: getComputedStyle(tab).borderBottom } : null },
    status: { h: round(footer.getBoundingClientRect().height), pad: getComputedStyle(footer).padding, gap: getComputedStyle(footer).columnGap, type: type(footer), border: getComputedStyle(footer).borderTop, dot: dot ? { ...box(dot), bg: getComputedStyle(dot).backgroundColor, border: getComputedStyle(dot).borderTopWidth } : null },
  };
})()`;

/** Compares what both pages measured, piece by piece, and says every difference at once. */
function compare(app, drawn, what) {
  const d = new Differences(what);
  const same = (name, a, b) => d.equal(name, JSON.stringify(a), JSON.stringify(b));
  d.near('the bar height', app.header.h, drawn.header.h, 0.5);
  for (const name of ['Mostrar u ocultar el lateral (⌃⌘S)', 'Atrás', 'Adelante', 'Revisar', 'Borrador', 'Comprobar', 'Marcar como publicada', 'Más acciones del ciclo']) {
    const a = app.header.controls.find((c) => c.name === name);
    const b = drawn.header.controls.find((c) => c.name === name);
    if (!a || !b) { d.ok(`the bar shows «${name}» in the app and in the drawing`, false, JSON.stringify({ app: Boolean(a), drawn: Boolean(b) })); continue; }
    d.near(`«${name}» top`, a.t, b.t, 0.5);
    d.near(`«${name}» height`, a.h, b.h, 0.5);
    if (a.tag === 'ki-icon-button') d.near(`«${name}» width`, a.w, b.w, 0.5);
  }
  d.near('the lateral width', app.lateral.w, drawn.lateral.w, 1.5);
  const sa = app.lateral.seg;
  const sb = drawn.lateral.seg;
  for (const key of ['l', 't', 'h']) d.near(`the control of the modes: ${key}`, sa[key], sb[key], 0.5);
  for (const key of ['bg', 'radius', 'pad']) d.equal(`the control of the modes: ${key}`, sa[key], sb[key]);
  d.equal('the modes', sa.items.map((i) => i.text).join('|'), sb.items.map((i) => i.text).join('|'));
  sa.items.forEach((item, at) => {
    const wanted = sb.items[at];
    if (!wanted) return;
    for (const key of ['h', 't']) d.near(`the mode «${item.text}»: ${key}`, item[key], wanted[key], 0.5);
    for (const key of ['size', 'weight', 'color', 'bg', 'radius', 'shadow']) d.equal(`the mode «${item.text}»: ${key}`, item[key], wanted[key]);
  });
  if (app.lateral.side && drawn.lateral.side) {
    same('the heading of a group of the lateral (type)', ['size', 'weight', 'color', 'transform', 'spacing'].map((k) => app.lateral.side[k]), ['size', 'weight', 'color', 'transform', 'spacing'].map((k) => drawn.lateral.side[k]));
    d.near('the heading of a group: height', app.lateral.side.h, drawn.lateral.side.h, 0.5);
    d.equal('the heading of a group stays at the top while the rows scroll', app.lateral.side.line, 'sticky');
  } else d.ok('both show a heading of a group', false);
  for (const name of ['chapter', 'part', 'published']) {
    const a = app.lateral.rows[name];
    const b = drawn.lateral.rows[name];
    if (!a || !b) { d.ok(`the row «${name}» is in the app and in the drawing`, false); continue; }
    d.near(`the row «${name}»: height`, a.h, b.h, 0.5);
    for (const key of ['radius', 'bg', 'size', 'weight', 'color']) d.equal(`the row «${name}»: ${key}`, a[key], b[key]);
    if (b.meta) same(`the state of the row «${name}»`, ['size', 'weight', 'color'].map((k) => a.meta?.[k]), ['size', 'weight', 'color'].map((k) => b.meta[k]));
  }
  if (app.lateral.foot && drawn.lateral.foot) {
    d.near('the foot of the lateral: row height', app.lateral.foot.h, drawn.lateral.foot.h, 0.5);
    d.near('the foot of the lateral: distance of the row from the bottom', app.lateral.foot.top, drawn.lateral.foot.top, 0.5);
    for (const key of ['w', 'h', 'size', 'weight', 'bg', 'radius', 'color']) d.equal(`the avatar of the space: ${key}`, app.lateral.foot.ini[key], drawn.lateral.foot.ini[key]);
  } else d.ok('both show the menu of the author space at the foot', false);
  d.equal('the title (size, weight, line)', [app.centre.title.size, app.centre.title.weight, app.centre.title.line].join('|'), [drawn.centre.title.size, drawn.centre.title.weight, drawn.centre.title.line].join('|'));
  d.near('where the title starts below the top of the editor', app.centre.titleBox.t, drawn.centre.titleBox.t, 0.5);
  if (app.centre.reading && drawn.centre.reading) same('the line under the title (type)', ['size', 'weight', 'color'].map((k) => app.centre.reading[k]), ['size', 'weight', 'color'].map((k) => drawn.centre.reading[k]));
  else d.ok('both show the reading time', false);
  if (app.centre.badge && drawn.centre.badge) d.near('the badge: height', app.centre.badge.h, drawn.centre.badge.h, 0.5);
  if (app.centre.prepare && drawn.centre.prepare) {
    d.near('the Preparar card: height', app.centre.prepare.h, drawn.centre.prepare.h, 0.5);
    d.near('the Preparar card: distance below the top of the editor', app.centre.prepare.t, drawn.centre.prepare.t, 0.5);
    for (const key of ['bg', 'radius', 'border', 'size', 'color']) d.equal(`the Preparar card: ${key}`, app.centre.prepare[key], drawn.centre.prepare[key]);
  } else d.ok('both show the Preparar card, folded', false);
  d.near('the panel width', app.panel.w, drawn.panel.w, 1);
  if (app.panel.tab && drawn.panel.tab) {
    d.near('the tabs of the panel: height', app.panel.tabs.h, drawn.panel.tabs.h, 0.5);
    for (const key of ['size', 'weight', 'color', 'border']) d.equal(`the tab in view: ${key}`, app.panel.tab[key], drawn.panel.tab[key]);
  } else d.ok('both show the tabs of the panel', false);
  d.near('the status bar height', app.status.h, drawn.status.h, 0.5);
  for (const key of ['pad', 'gap', 'border']) d.equal(`the status bar: ${key}`, app.status[key], drawn.status[key]);
  same('the status bar (type)', ['size', 'weight', 'color'].map((k) => app.status.type[k]), ['size', 'weight', 'color'].map((k) => drawn.status.type[k]));
  d.ok('the status bar shows the dot of the AI state', app.status.dot && drawn.status.dot);
  d.assertNone();
}

for (const [appearance, board] of [['Light', 'SinIA'], ['Dark', 'OscuroSinIA']]) {
  test(`shell-1 · in the ${appearance.toLowerCase()} appearance the bar, the lateral, the writing screen, the panel and the status bar match ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 900 });
      drawn = await artboard.evaluate(MEASURE);
    } finally {
      await renderer.close();
    }
    const opened = await openPart2(appearance);
    try {
      await eventually(() => page(opened.browser, 'find', 'Preparar', 'editor'), (hits) => hits.length > 0, { message: 'the Preparar card above the text' });
      const app = await opened.browser.execute(`return ${MEASURE}`);
      compare(app, drawn, `the shell in the ${appearance.toLowerCase()} appearance does not match ${board}`);
    } finally {
      await opened.close();
    }
  });
}
