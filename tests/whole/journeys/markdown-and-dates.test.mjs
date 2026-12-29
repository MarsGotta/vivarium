// gdd:design-docs-md — Markdown is read wherever the app shows a text of the author's or of the team's: no `**`, `#`, `[]()` or
// backtick reaches a list, a card, a panel or a note, and no day is written `2026-12-13`: the days are said in short Spanish
// («13 dic 2026»). Only the editor's own prose is left out: it is the author's text, drawn with its headings and emphasis.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { git, makeSpace, removeSpace, giveViews } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, expandAll, openBranch, openWork, page, openVistas } from '../support/ui.mjs';

const MD = '**Quién:** Nora, *con prisa*. Ver [la Parte (I)](branches/ep3-harvest-festival/ch-05-iris/part-1.md). Anotado el 2026-12-13.';
const RAW = /\*\*|(^|\s)#{1,6}\s|\]\(|`|\b\d{4}-\d{2}-\d{2}\b/;

function markedSpace() {
  const space = makeSpace({ additions: [['notebook/tidewater', 'tidewater'], ['roots', 'tidewater/roots']] });
  const put = (rel, text) => {
    mkdirSync(path.dirname(path.join(space, rel)), { recursive: true });
    writeFileSync(path.join(space, rel), text);
  };
  const front = (type) => `---\ntype: ${type}\n---\n\n`;
  put('tidewater/where-we-are.md', `${front('State')}## Dónde estamos\n\n${MD}\n\n- **Se detiene.** Primera viñeta\n- Segunda con \`código\`\n`);
  put('tidewater/outline.md', `${front('Outline')}## Capítulo 5\n\n${MD}\n`);
  put('tidewater/notebook/decisions/nora-ya-no-cuenta-barcas.md', `---\ntype: Decision\ntitle: Nora ya no cuenta barcas\nx-vivarium-decided-on: "2026-12-11"\nx-vivarium-decided-by: La autora\nx-vivarium-decision: Nora mira el mar.\nx-vivarium-replaces: Nora contaba las barcas.\nx-vivarium-state: decidida\n---\n\n${MD}\n`);
  put('tidewater/notebook/revisions/parte-1-rehecha-por-densidad.md', `---\ntype: Revision\ntitle: Parte (I) rehecha\nx-vivarium-date: "2026-12-08"\nx-vivarium-about: branches/ep3-harvest-festival/ch-05-iris/part-1.md\n---\n\n${MD}\n`);
  put('tidewater/notebook/knowledge/iris-no-sabe.md', `---\ntype: Knowledge\ntitle: Iris no sabe\nx-vivarium-date: "2026-12-08"\n---\n\n${MD}\n`);
  // E161: every view of «Vistas» has something to show.
  giveViews(space);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Markdown everywhere');
  return space;
}

/** Every word on screen outside the editor's prose, shadow roots included. */
const outsideTheEditor = (browser) => browser.execute(() => {
  const out = [];
  const visit = (node) => {
    if (node.nodeType === 3) {
      const text = node.data.replace(/\s+/g, ' ').trim();
      if (text && node.parentElement?.getClientRects().length) out.push(text);
      return;
    }
    if (node.nodeType !== 1 || ['SCRIPT', 'STYLE', 'TEMPLATE'].includes(node.tagName) || node.classList?.contains('ProseMirror')) return;
    for (const label of ['aria-label', 'title', 'label']) {
      const value = node.getAttribute?.(label);
      if (value) out.push(value);
    }
    if (node.shadowRoot) node.shadowRoot.childNodes.forEach(visit);
    node.childNodes.forEach(visit);
  };
  visit(document.body);
  return out;
});

test('design-docs-md · no screen shows a Markdown mark or an ISO day outside the editor', async () => {
  const space = markedSpace();
  const app = await launchApp(space, {});
  const { browser } = app;
  const leaks = {};
  const scan = async (name) => {
    await sleep(700);
    // The empty Cronología teaches the syntax of a date line to write in a plan («**Cuándo.** …»): that is the example, not a leak.
    const bad = (await outsideTheEditor(browser)).filter((text) => RAW.test(text) && !text.startsWith('Escribe «**Cuándo.**'));
    if (bad.length) leaks[name] = bad;
  };
  const visit = async (region, label) => {
    await page(browser, 'click', label, region);
    await scan(label);
  };
  try {
    await sizeViewport(browser, 1440, 900);
    await openWork(browser);
    await scan('Dónde estamos al volver');
    await openVistas(browser);
    for (const label of ['Cronología', 'Descubrimientos']) await visit('navigator', label);
    await page(browser, 'click', 'Cuaderno', 'navigator');
    for (const label of ['Decisiones', 'Revisiones', 'Calendario', 'Dónde estamos', 'Escaleta']) await visit('navigator', label);
    for (const label of ['Mapa', 'Métricas']) await visit('titleBar', label);
    await page(browser, 'click', 'Ramas', 'navigator');
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)');
    await scan('Parte (II) con Preparar plegado');
    await page(browser, 'click', 'Preparar', 'editor');
    await scan('Preparar desplegado');
    await chooseFromSpaceMenu(browser, 'Guía de práctica');
    await page(browser, 'click', 'Crear la guía');
    await scan('Guía de práctica');
    await page(browser, 'click', 'Atrás', 'titleBar');
    await chooseFromSpaceMenu(browser, 'Tu voz');
    await scan('Tu voz');
    await page(browser, 'click', 'Atrás', 'titleBar');
    await chooseFromSpaceMenu(browser, 'Biblioteca');
    await eventually(() => page(browser, 'find', 'Tidewater', 'library'), (hits) => hits.length > 0, { message: 'the library' });
    await scan('la biblioteca');
  } finally {
    await app.close();
    removeSpace(space);
  }
  assert.deepEqual(leaks, {}, `a Markdown mark or an ISO day reached the screen: ${JSON.stringify(leaks)}`);
});
