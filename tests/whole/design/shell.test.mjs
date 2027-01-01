// gdd:shell-1 … shell-4 — The five fixed zones of the workspace match the boards of 24 December, light and dark, at 1440×900:
// the title bar (PropBarra), the sidebar (PropLateral) and the status bar (PropEstado and PropEstados), compared by the words
// both say, on the writing screen with no AI that draws the three of them (SinIA). The writing screen itself is SinIA's too.
// The sizes of the regions are measured by regions.test.mjs.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { openPart2 } from '../support/design-page.mjs';
import { boards } from '../support/same-words.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page } from '../support/ui.mjs';
import { FILES, WORK } from '../support/work-documents.mjs';

/** The four documents of the tree, which the sidebar draws above its tabs, and a second draft, which the board draws closed. */
const documents = (space) => {
  for (const [file, text] of Object.entries(FILES)) writeFileSync(path.join(space, WORK, file), text);
  const third = '---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 3\n---\n\nNora cierra la puerta.\n';
  writeFileSync(path.join(space, WORK, 'branches/ep3-harvest-festival/ch-05-iris/part-3.md'), third);
};

const withPart = async (appearance, work) => {
  const opened = await openPart2(appearance, { prepare: documents });
  try {
    // The board has part (III) open.
    await openBranch(opened.browser, 'Parte (III)');
    await work(opened);
  } finally {
    await opened.close();
  }
};

/** What is not a look: the heading of a group of the sidebar stays while its rows scroll, and the AI state has its mark. */
const fixedPieces = async ({ browser }) => {
  const found = await browser.execute(() => {
    const mark = document.querySelector('footer svg.vv-copa')?.getBoundingClientRect();
    const head = document.querySelector('nav[aria-label="Navegador del árbol"] .vv-side-h:not([hidden])');
    const list = [...document.querySelectorAll('nav[aria-label="Navegador del árbol"] .vv-side-h')].find((item) => item.textContent.includes('Episodios'));
    return { mark: mark ? [mark.width, mark.height] : null, sticky: list ? getComputedStyle(list).position : head && getComputedStyle(head).position };
  });
  assert.deepEqual(found, { mark: [15, 15], sticky: 'sticky' });
};

const NAV = 'nav[aria-label="Navegador del árbol"]';

/** What stands at the two ends of the status bar (PropEstado:22, 39). */
const barEnds = ({ one, box, words }) => {
  const mic = getComputedStyle(one('ki-icon[name="mic"]'));
  return {
    microphone: `${mic.width} ${mic.color}`, 'to its keys': box('.vv-kbd').left - box('ki-icon[name="mic"]').right,
    'saved, to its word': words('Guardado').left - box('ki-icon[name="check"]').right,
  };
};

boards('shell-1 · the bar, the sidebar, the status bar and the panel with no AI', withPart, [
  {
    // PropBarra:36-42: one line, after the views, and what publishes the part right after «Borrador».
    board: 'SinIA', within: 'header', drawnWithin: 'header', least: 5,
    measure: ({ all, words }) => ({ lines: all('.pb-sep, .sep').length, 'after «Borrador»': words('Marcar como publicada').left - words('Borrador').right }),
  },
  { board: 'SinIA', within: NAV, drawnWithin: 'nav[aria-label="Lateral del árbol"]', least: 14 },
  { board: 'SinIA', within: 'footer', drawnWithin: 'footer', least: 3, measure: barEnds },
  { board: 'SinIA', within: 'aside[aria-label="Panel"]', drawnWithin: 'aside[aria-label="Panel"]', least: 2 },
  { go: fixedPieces },
]);

const withClaude = async (appearance, work) => {
  const space = makeSpace();
  const fake = fakeClaude();
  const app = await launchApp(space, { appearance, env: fake.env });
  try {
    await openWork(app.browser);
    await expandAll(app.browser);
    await openBranch(app.browser, 'Parte (II)');
    await eventually(() => page(app.browser, 'find', 'Claude · listo', 'statusBar'), (hits) => hits.length > 0, { message: 'Claude ready' });
    await work({ browser: app.browser });
  } finally {
    await app.close();
    fake.close();
    removeSpace(space);
  }
};

boards('shell-4 · the status bar with Claude connected', withClaude, [
  { board: 'Main', within: 'footer', drawnWithin: 'footer', least: 3, measure: barEnds },
]);
