// gdd:versions-3 and gdd:versions-4 — The Versions panel and the read-only view of a version look as Versiones.dc.html (and its Oscuro
// twin) draws them: the panel lists «Ahora» and the versions of the open branch, and the chosen one is read with no way to write on it.
import assert from 'node:assert/strict';
import { reviewComment, seedComments } from '../support/review-comments.mjs';
import { boards } from '../support/same-words.mjs';
import { bytes, removeSpace, splitBranch } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page } from '../support/ui.mjs';
import {
  AUTOMATIC, PART_2, chooseRow, chooseVersionsTab, launchVersions, moment, panelRows, prepareDrawnSpace, versionsPage,
} from '../support/versions.mjs';

/** Wednesday 9 December 2026 at 15:10: the moment the drawing's "Hoy, 15:10" is. */
const NOW = moment(2026, 12, 9, 15, 10);
const QUOTE = 'El muelle olía a sal y a gasóleo';

const marks = () => [...document.querySelectorAll('main .vv-leaf')].filter((mark) => mark.getClientRects().length > 0).map((mark) => mark.textContent);

const inPart = async (appearance, work) => {
  const space = prepareDrawnSpace(NOW);
  // Comments-8 highlights the live text; versions-4 shows a separate read-only view.
  seedComments(space, [reviewComment(splitBranch(bytes(space, PART_2)).body, QUOTE)]);
  const app = await launchVersions(space, { now: NOW, appearance });
  try {
    await openWork(app.browser);
    await expandAll(app.browser);
    await openBranch(app.browser, 'Parte (II)');
    await work({ app, browser: app.browser, space });
  } finally {
    await app.close();
    removeSpace(space);
  }
};

const read = async ({ browser }) => {
  await eventually(() => browser.execute(marks), (found) => found.includes(QUOTE), { message: 'the comment highlight on the live text' });
  await chooseVersionsTab(browser);
  await eventually(() => panelRows(browser), (rows) => rows.length === 5, { timeout: 10_000, message: 'the panel listing "Ahora" and the four versions of part 2' });
  await chooseRow(browser, AUTOMATIC);
  await eventually(() => versionsPage(browser, 'reading'), (shown) => shown !== null, { timeout: 8000, message: 'the read-only view of the version' });
};

const stayQuiet = async ({ browser }) => {
  assert.deepEqual(await browser.execute(marks), [], 'the version preview shows live comment highlights');
  // The versions take the panel for a while: no tabs over them, and nothing of git's on the screen.
  const tabs = await browser.execute(() => [...document.querySelectorAll('aside [role="tab"]')].filter((tab) => tab.getClientRects().length > 0).length);
  assert.equal(tabs, 0, 'tabs over the versions');
  const screen = await page(browser, 'shownWords', null);
  for (const word of ['commit', 'hash']) assert.ok(!screen.some((shown) => new RegExp(word, 'i').test(shown)), `the screen shows the word "${word}"`);
  assert.ok(!screen.some((shown) => /^[0-9a-f]{7,64}$/.test(shown)), 'the screen shows a hash of a version');
  await page(browser, 'click', 'Volver a ahora', 'editor');
  await eventually(() => browser.execute(marks), (found) => found.includes(QUOTE), { message: 'the comment highlight after returning to the live text' });
};

boards('versions-3 · the panel and the read-only view of a version', inPart, [
  {
    go: read, board: 'Versiones', within: 'main, aside', drawnWithin: 'main, aside', least: 9,
    must: ['Versiones', 'Ahora', 'Volver a ahora', 'Recuperar esta versión', 'Recuperar no borra nada: crea una versión nueva con este texto.'],
  },
  {
    board: 'Versiones', within: 'aside', drawnWithin: 'aside', least: 7,
    measure: ({ all, one, words }) => {
      const [icon, head] = [getComputedStyle(one('ki-icon[name="history"]')), getComputedStyle(one('ki-icon[name="history"]').parentElement)];
      return {
        icon: `${icon.width} ${icon.color}`, 'the line under the head': `${head.borderBottomWidth} ${head.borderBottomColor}`, 'the ways out': all('ki-icon-button').map((button) => button.label).join(' | '),
        'the head': parseFloat(head.height), 'beside the icon': words('Versiones').left - one('ki-icon[name="history"]').getBoundingClientRect().right,
        'under the head': words('Versiones de esta rama').top - words('Versiones').bottom,
        'the mark of the chosen one': getComputedStyle(all('ki-list-item').find((item) => item.selected).shadowRoot.querySelector('[part="indicator"]')).borderTopColor,
      };
    },
  },
  {
    // PropBarra with acciones="version" (:36, :92-100): the views and the «⋯», and nothing that would act on the part as it is now.
    board: 'Versiones', within: 'header', drawnWithin: 'header', least: 3,
    measure: ({ all }) => ({ actions: all('ki-button').map((button) => button.textContent.trim()).join(' | '), lines: all('.pb-sep, .sep').length }),
  },
  { go: stayQuiet },
]);
