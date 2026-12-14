// gdd:shell-2 … shell-5 — The states of the shell match PropEstados, which the canvas keeps as EstadosMarco.dc.html (light) and
// OscuroEstadosMarco.dc.html (dark), at 1440×900: «Escribes sin IA» in the panel, the one-line notice of a published part, Salud
// opened upward from the status bar in plain words, and the dialog that deletes, under a veil at 22 % with red on the action that
// deletes and nowhere else. Each test measures the same things on the drawing and on the app, with one page-side function.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, openPart2 } from '../support/design-page.mjs';
import { eventually, openBranch, page } from '../support/ui.mjs';
import { PART_2_ID, chooseFromBranchMenu, openBranchMenu } from '../support/workspace-shell.mjs';

const HELPERS = `
  const round = (n) => Math.round(n * 10) / 10;
  const shown = (el) => el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  const walk = (root) => { const out = []; const stack = [root]; while (stack.length) { const n = stack.pop(); if (n.nodeType === 1) out.push(n); if (n.children) stack.push(...[...n.children].reverse()); } return out; };
  const own = (el) => [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join(' ').replace(/\\s+/g, ' ').trim();
  const find = (root, text) => walk(root).filter((e) => shown(e) && own(e) === text).pop() || null;
  const type = (el) => { const s = getComputedStyle(el); return [s.fontSize, s.fontWeight, s.color, s.lineHeight].join('|'); };
  const rect = (el) => el.getBoundingClientRect();
  const frame = (el) => { const s = getComputedStyle(el); return [s.backgroundColor, s.borderRadius, s.boxShadow].join('|'); };
`;

const SIN_IA = `(function (root) { ${HELPERS}
  const h2 = find(root, 'Escribes sin IA');
  const tile = h2.previousElementSibling;
  const body = h2.nextElementSibling;
  const tabs = walk(root).find((e) => e.classList.contains('vv-tab-line'));
  const connect = walk(root).filter((e) => e.localName === 'ki-button' && shown(e) && e.textContent.trim() === 'Conectar')[0];
  const below = (el, above) => round(rect(el).top - rect(above).bottom);
  return { title: type(h2), body: type(body), tile: [round(rect(tile).width), round(rect(tile).height), frame(tile)].join('|'),
    gaps: [below(tile, tabs), below(h2, tile), below(body, h2), below(connect, body)].join('|'), connect: round(rect(connect).height) };
})`;

const LOCK = `(function (root) { ${HELPERS}
  const test = (e) => /^El texto \\w+ está protegido\\.$/.test(e.textContent.trim());
  const text = walk(root).filter((e) => shown(e) && /^El texto \\w+ está protegido\\.$/.test(own(e)))[0];
  // The drawing sets the sentence as a text of the row itself; the app wraps it in a span.
  const row = text.querySelector('ki-icon') ? text : text.parentElement;
  const link = walk(row).filter((e) => shown(e) && own(e) === 'Editar igualmente').pop();
  return { height: round(rect(row).height), row: [frame(row), getComputedStyle(row).gap, getComputedStyle(row).padding].join('|'), text: type(text).replace(/\|[^|]*$/, ''), link: type(link).replace(/\|[^|]*$/, ''),
    glyph: round(rect(walk(row).find((e) => e.localName === 'ki-icon')).width) };
})`;

const HEALTH = `(function (root) { ${HELPERS}
  const pop = walk(root).filter((e) => shown(e) && e.classList.contains('vv-pop') && /Salud del árbol/.test(e.textContent))[0];
  const eyebrow = [...pop.children].find((e) => own(e) === 'Salud del árbol');
  const rows = [...pop.children].filter((e) => e !== eyebrow && e.localName === 'div');
  const row = rows[0];
  const dot = walk(row).find((e) => e.getAttribute('aria-hidden') === 'true' && Math.round(rect(e).width) === 7);
  const note = [...pop.children].filter((e) => e.localName === 'p').pop();
  const bar = walk(root).filter((e) => shown(e) && (e.localName === 'footer' || /height: 28px/.test(e.getAttribute('style') || ''))).pop();
  return { frame: [round(rect(pop).width), getComputedStyle(pop).padding, frame(pop)].join('|'), eyebrow: type(eyebrow),
    row: [getComputedStyle(row).gap, getComputedStyle(row).padding, getComputedStyle(row).borderTop].join('|'),
    dot: [round(rect(dot).width), getComputedStyle(dot).backgroundColor].join('|'), note: type(note),
    aboveBar: round(rect(bar).top - rect(pop).bottom), fromLeft: round(rect(pop).left - rect(bar).left),
    plain: !/\\.\\.\\/|\\w\\/\\w|\\d+ aviso/.test(pop.textContent) };
})`;

/** Two roots of Tidewater that declare the same alias, as the second row of «Salud se abre» draws it. */
function sharedAlias(space) {
  const roots = path.join(space, 'tidewater/roots');
  mkdirSync(path.join(roots, 'characters'), { recursive: true });
  mkdirSync(path.join(roots, 'places'), { recursive: true });
  writeFileSync(path.join(roots, 'characters/nora.md'), '---\ntype: Character\ntitle: Nora\nx-vivarium-alias: [Nora]\n---\n');
  writeFileSync(path.join(roots, 'places/casa-de-nora.md'), '---\ntype: Place\ntitle: Casa de Nora\nx-vivarium-alias: [Nora]\n---\n');
}

for (const [appearance, board] of [['Light', 'EstadosMarco'], ['Dark', 'OscuroEstadosMarco']]) {
  const cell = (label) => `[...document.querySelectorAll('section')].find((s) => ${label}.test(s.textContent))`;

  test(`shell-2 · in the ${appearance.toLowerCase()} appearance «Escribes sin IA» in the panel matches ${board}.dc.html, with no red`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 1820 });
      drawn = await artboard.evaluate(`(${SIN_IA})(${cell('/Sin IA es un modo/')})`);
    } finally {
      await renderer.close();
    }
    const opened = await openPart2(appearance);
    try {
      const app = await opened.browser.execute(`return (${SIN_IA})(document.querySelector('aside[aria-label="Panel"]'))`);
      const d = new Differences(`the panel with no AI does not match ${board}`);
      for (const key of ['title', 'body', 'tile', 'gaps']) d.equal(`the ${key}`, app[key], drawn[key]);
      d.near('the height of «Conectar»', app.connect, drawn.connect, 0.5);
      const red = await opened.browser.execute(() => {
        const panel = document.querySelector('aside[aria-label="Panel"]');
        return [...panel.querySelectorAll('*')].some((e) => /danger|error/i.test(`${e.localName} ${e.getAttribute('tone') ?? ''} ${e.className}`));
      });
      d.equal('no red in the panel', red, false);
      d.assertNone();
    } finally {
      await opened.close();
    }
  });

  test(`shell-3 · in the ${appearance.toLowerCase()} appearance the notice of a published part is one line and matches ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 1820 });
      drawn = await artboard.evaluate(`(${LOCK})(${cell('/Parte publicada/')})`);
    } finally {
      await renderer.close();
    }
    const opened = await openPart2(appearance);
    try {
      // Part 1 of the prepared work is published: its text is protected and says so in one line.
      await openBranch(opened.browser, 'Parte (I)');
      await eventually(() => page(opened.browser, 'find', 'Editar igualmente', 'editor'), (hits) => hits.length > 0, { message: 'the notice of the published part' });
      const app = await opened.browser.execute(`return (${LOCK})(document.querySelector('main.pane'))`);
      const d = new Differences(`the notice of a published part does not match ${board}`);
      for (const key of ['row', 'text', 'link', 'glyph']) d.equal(`the ${key}`, app[key], drawn[key]);
      d.near('the height of the line', app.height, drawn.height, 1.5);
      d.assertNone();
    } finally {
      await opened.close();
    }
  });

  test(`shell-4 · in the ${appearance.toLowerCase()} appearance Salud opens upward from the status bar in plain words and matches ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 1820 });
      drawn = await artboard.evaluate(`(${HEALTH})(${cell('/Salud se abre/')})`);
    } finally {
      await renderer.close();
    }
    // Corrected for the 13 December Salud (REVISION2 S14, «Si todo está bien, no se ve nada» in EstadosMarco): a work that never
    // had documents is not missing them, so Tidewater alone is clean and shows no dot. Two roots that share the alias «Nora», as
    // the drawing's second row says, are what asks to be put right here.
    const opened = await openPart2(appearance, { prepare: sharedAlias });
    try {
      await eventually(() => page(opened.browser, 'find', 'Salud: revisar', 'statusBar'), (hits) => hits.length > 0, { message: 'the dot of Salud, shown because something asks to be put right' });
      await page(opened.browser, 'click', 'Salud: revisar', 'statusBar');
      await eventually(() => opened.browser.execute(() => Boolean(document.querySelector('#project-health-details:popover-open'))), Boolean, { message: 'the popover of Salud' });
      const app = await opened.browser.execute(`return (${HEALTH})(document.body)`);
      const d = new Differences(`Salud does not match ${board}`);
      for (const key of ['frame', 'eyebrow', 'row', 'dot', 'note']) d.equal(`the ${key}`, app[key], drawn[key]);
      d.near('the popover above the status bar', app.aboveBar, drawn.aboveBar, 1);
      d.near('the popover from the left', app.fromLeft, drawn.fromLeft, 0.5);
      d.equal('plain words: no paths, no counters', app.plain, true);
      d.ok('the popover opens above the bar', app.aboveBar > 0, String(app.aboveBar));
      d.assertNone();
    } finally {
      await opened.close();
    }
  });

  test(`shell-5 · in the ${appearance.toLowerCase()} appearance the delete dialog shows the window under a veil at 22 % and is red only on Eliminar, as ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 1820 });
      drawn = await artboard.evaluate(`(function (root) { ${HELPERS}
        const veil = walk(root).find((e) => /rgba\\(var\\(--vv-scrim-rgb\\), 0\\.22\\)/.test(e.getAttribute('style') || ''));
        const buttons = walk(root).filter((e) => e.localName === 'ki-button' && shown(e));
        const color = (b) => getComputedStyle(b.shadowRoot.querySelector('button') || b).backgroundColor;
        return { veil: getComputedStyle(veil).backgroundColor, eliminar: color(buttons.find((b) => b.textContent.trim() === 'Eliminar')), cancelar: color(buttons.find((b) => b.textContent.trim() === 'Cancelar')) };
      })(${cell('/Eliminar sin perder/')})`);
    } finally {
      await renderer.close();
    }
    const opened = await openPart2(appearance);
    try {
      await openBranchMenu(opened.browser, PART_2_ID);
      await chooseFromBranchMenu(opened.browser, 'delete');
      await eventually(() => page(opened.browser, 'find', 'Eliminar', 'dialog'), (hits) => hits.length > 0, { message: 'the delete dialog' });
      const app = await opened.browser.execute(`return (function () {
        const dialog = document.querySelector('dialog[data-branch-dialog]');
        const buttons = [...dialog.querySelectorAll('ki-button')];
        const color = (b) => getComputedStyle(b.shadowRoot.querySelector('button') || b).backgroundColor;
        return { veil: getComputedStyle(dialog, '::backdrop').backgroundColor, eliminar: color(buttons.find((b) => b.textContent.trim() === 'Eliminar')), cancelar: color(buttons.find((b) => b.textContent.trim() === 'Cancelar')) };
      })()`);
      assert.deepEqual(app, drawn, `the veil and the buttons of the delete dialog: ${JSON.stringify({ app, drawn })}`);
    } finally {
      await opened.close();
    }
  });
}
