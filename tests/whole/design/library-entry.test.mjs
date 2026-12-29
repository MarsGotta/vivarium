// gdd:library-9 — The question about versions matches its cell of EstadosBiblioteca, light and dark, and the card's «Próxima entrega
// prevista» reads as the card's other lines. No board of 24 December draws that line; the header's «Guía de práctica» is compared
// with the whole library in library-trees.test.mjs.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { seedDate } from '../support/appearance.mjs';
import { NOW_GUIDE, waitForVersionsCard, writeGuide } from '../support/library-entry.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { boards } from '../support/same-words.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

/** A space with no repository, so the library asks about versions, and a part with a planned date. */
const unversioned = async (appearance, work) => {
  const space = makeSpace({ gitRepo: false });
  writeGuide(space, NOW_GUIDE);
  writeFileSync(path.join(space, CHAPTER_5, 'part-3.md'), readFileSync(path.join(space, PART_2), 'utf8').replace('x-vivarium-order: 2', 'x-vivarium-order: 3'));
  seedDate(space, '2031-12-12');
  seedDate(space, '2020-12-05', `${CHAPTER_5}/part-3.md`);
  const app = await launchApp(space, { appearance });
  try {
    await waitForLibrary(app.browser);
    await waitForVersionsCard(app.browser);
    await work({ browser: app.browser });
  } finally {
    await app.close();
    removeSpace(space);
  }
};

const delivery = async ({ browser }) => {
  const found = await eventually(() => browser.execute(() => {
    const line = document.querySelector('vv-tree-card .featured .delivery');
    if (!line) return null;
    const look = (el) => { const css = getComputedStyle(el); return [css.fontSize, css.fontWeight, css.color].join('|'); };
    return { text: line.textContent.trim(), line: look(line), others: look(line.parentElement.querySelector('.line')) };
  }), Boolean, { message: 'the card\'s next delivery' });
  assert.match(found.text, /^Próxima entrega prevista: /);
  assert.equal(found.line, found.others, 'the line of the next delivery reads as the other lines of the card');
};

// The folder's own name stands where the board writes «lia-montero», so the question's heading is not one of the shared words.
boards('library-9 · the question about versions and the next delivery', unversioned, [
  // The board in design/ still names git in the question; the canvas of 28 December does not, so only the two buttons are shared.
  { board: 'EstadosBiblioteca', cell: 'Primera vez · dónde viven los árboles', within: 'vv-library .versions', least: 2 },
  { go: delivery },
]);
