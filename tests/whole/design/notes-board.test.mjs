// gdd:notebook-8 — The notes kept beside an episode's parts, opened from «Ir a la frase», match the design canvas
// «NotasEpisodio.dc.html» (and its Oscuro twin) at 1440×900: the page is the title and the line under it, with none of the
// state, check, point of view or publication that belong to a part. Each is rendered in WebKit and measured with the same
// page-side function as the app: where the title and the line sit and how they are set (widths of words are not compared:
// the drawing is rendered without the fonts the app ships).
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { WORK, inNotebook, openNotebook, openRow } from '../support/notebook.mjs';
import { eventually, page } from '../support/ui.mjs';

const MEASURE = `(function () {
  const round = (n) => Math.round(n * 10) / 10;
  const shown = (el) => el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  const walk = (root) => { const out = []; const stack = [root]; while (stack.length) { const n = stack.pop(); if (n.nodeType === 1) out.push(n); if (n.children) stack.push(...[...n.children].reverse()); } return out; };
  const own = (el) => [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join(' ').replace(/\\s+/g, ' ').trim();
  const main = walk(document.body).find((e) => e.localName === 'main' && shown(e));
  const at = main.getBoundingClientRect();
  const type = (el) => { const s = getComputedStyle(el); return [s.fontSize, s.fontWeight, s.color, String(Math.round(parseFloat(s.lineHeight) * 10) / 10), s.fontFamily.split(',')[0].replace(/["']/g, '')].join('|'); };
  const piece = (el) => { if (!el) return null; const r = el.getBoundingClientRect(); return { top: round(r.top - at.top), left: round(r.left - at.left), type: type(el) }; };
  const all = walk(main).filter(shown);
  const prose = all.find((e) => e.classList.contains('ProseMirror') || e.classList.contains('vv-prose'));
  const bar = [...walk(document.body).filter((e) => shown(e) && (e.localName === 'header' || main.contains(e)))].map((e) => own(e)).join(' | ');
  return {
    title: piece(all.find((e) => e.localName === 'h1' && !prose?.contains(e))),
    line: piece(all.find((e) => /^\\d+ min de lectura$/.test(own(e)))),
    chips: all.filter((e) => ['ki-badge', 'vv-point-of-view', 'vv-planned-date', 'vv-publication-state'].includes(e.localName)).map((e) => e.localName + ':' + e.textContent.trim().slice(0, 20)),
    part: /Borrador|Comprobar|Punto de vista|Marcar como publicada/.test(bar),
  };
})()`;

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`notebook-8 · in the ${appearance} appearance the notes of an episode match ${prefix}NotasEpisodio.dc.html: a title and its line, no chrome of a part`, async () => {
    const renderer = await artboardRenderer();
    try {
      const { page: drawing } = await renderer.render(`${prefix}NotasEpisodio`);
      await sleep(300);
      const drawn = await drawing.evaluate(MEASURE);
      await inNotebook(async ({ browser, space }) => {
        writeFileSync(path.join(space, WORK, 'branches/ep3-harvest-festival/notes.md'), 'Notas del episodio.\n\n> **Cambiado en el repaso:** Iris guardaba la marea de los martes en un cuaderno.\n');
        writeFileSync(path.join(space, WORK, 'notebook/decisions/la-marea.md'), '---\ntype: Decision\ntitle: La marea ya no se apunta\nx-vivarium-decided-on: "2026-12-12"\nx-vivarium-retired-phrases:\n  - la marea de los martes\nx-vivarium-state: decidida\n---\n\nIris ya no apunta las mareas.\n');
        await sizeViewport(browser, 1440, 900);
        await openNotebook(browser);
        // Decisiones.dc.html draws each decision as a row: opened where it is, «Ir a la frase» leads to the notes.
        await openRow(browser, 'La marea ya no se apunta');
        await eventually(() => browser.execute(() => {
          const button = [...document.querySelectorAll('main .row[data-open] ki-button')].find((item) => item.textContent.trim() === 'Ir a la frase');
          button?.click();
          return Boolean(button);
        }), Boolean, { message: 'the pending decision' });
        await eventually(() => page(browser, 'shownText', 'editor'), (text) => text.includes('la marea de los martes'), { message: 'the notes' });
        await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { message: 'the fonts' });
        await sleep(500);
        const shown = await browser.execute(`return ${MEASURE}`);
        const d = new Differences(`the notes of an episode in the ${appearance} appearance do not match ${prefix}NotasEpisodio.dc.html`);
        for (const name of ['title', 'line']) {
          d.ok(`${name} is shown in the app and in the drawing`, Boolean(shown[name]) && Boolean(drawn[name]));
          if (!shown[name] || !drawn[name]) continue;
          d.near(`${name}: top (drawn ${drawn[name].top})`, shown[name].top, drawn[name].top, 2);
          d.near(`${name}: left (drawn ${drawn[name].left})`, shown[name].left, drawn[name].left, 2);
          d.equal(`${name}: size, weight, color, leading and face`, shown[name].type, drawn[name].type);
        }
        d.near(`the line sits under the title as drawn`, shown.line.top - shown.title.top, drawn.line.top - drawn.title.top, 2);
        d.ok('no badge, point of view, due day or publication', shown.chips.length === 0, shown.chips.join(', '));
        d.ok('no state, check or publication in the bar or the page', !shown.part);
        d.assertNone();
        assert.deepEqual(drawn.chips, []);
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
