// gdd:shell-6 — The modes Raíces and Cuaderno of the sidebar match PropLateral, light and dark, as the boards that open in
// those modes draw it (Raiz and Decisiones). The mode Ramas is compared with the rest of the shell in shell.test.mjs.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { ROOTS } from '../support/roots.mjs';
import { boards } from '../support/same-words.mjs';
import { segmentWords } from '../support/segments.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';
import { FILES, WORK } from '../support/work-documents.mjs';

const NAV = 'nav[aria-label="Navegador del árbol"]';
const DRAWN = 'nav[aria-label="Lateral del árbol"]';

/** A tree with its documents and its roots, as the boards draw the sidebar. */
const withRoots = async (appearance, work) => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  for (const [file, text] of Object.entries(FILES)) writeFileSync(path.join(space, WORK, file), text);
  const app = await launchApp(space, { appearance });
  try {
    await openWork(app.browser);
    await work({ browser: app.browser });
  } finally {
    await app.close();
    removeSpace(space);
  }
};

/** Shows the help of one button of a heading, and says how its sentence is set in the bubble and whether it all fits. */
async function bubbleOf(browser, at) {
  await browser.execute((nth) => [...document.querySelectorAll('nav .tree-head ki-tooltip')][nth].dispatchEvent(new PointerEvent('pointerenter')), at);
  return eventually(() => browser.execute((nth) => {
    const bubble = [...document.querySelectorAll('nav .tree-head ki-tooltip')][nth].shadowRoot.querySelector('[part~="tooltip"]');
    const css = getComputedStyle(bubble);
    return css.visibility === 'visible' && bubble.clientWidth > 0
      ? { whole: wordsInside(bubble), space: css.whiteSpace, case: css.textTransform, spacing: css.letterSpacing } : null;

    /** Whether every line of what the bubble says stands within it. */
    function wordsInside(box) {
      const edge = box.getBoundingClientRect();
      const lines = (node) => {
        if (node.localName === 'slot') return node.assignedNodes().flatMap(lines);
        if (node.nodeType !== Node.TEXT_NODE) return [...node.childNodes].flatMap(lines);
        const range = document.createRange();
        range.selectNodeContents(node);
        return node.data.trim() ? [...range.getClientRects()] : [];
      };
      const said = lines(box);
      return said.length > 0 && said.every((line) => line.left >= edge.left - 1 && line.right <= edge.right + 1);
    }
  }, at), Boolean, { message: 'the bubble' });
}

test('shell-6 · at 960×600 with the panel open, the words of the lateral’s ways are whole', () => withRoots('light', async ({ browser }) => {
  await sizeViewport(browser, 960, 600);
  // Below 1200 points the panel folds by itself; the author opens it beside the lateral.
  await page(browser, 'click', 'Mostrar el panel (⌥⌘0)', 'titleBar');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-panel aside')?.checkVisibility())), Boolean, { message: 'the panel' });
  const { widths, cut, out } = await browser.execute(segmentWords, 'vv-navigator');
  assert.deepEqual({ ways: widths.length, cut, out }, { ways: 3, cut: [], out: [] });
}));

// PropLateral draws a ki-tooltip that holds a whole sentence beside the heading of the tree: it wraps inside its bubble.
test('shell-6 · the help of the heading of the tree reads whole, as a sentence', () => withRoots('light', async ({ browser }) => {
  await sizeViewport(browser, 1440, 900);
  await eventually(() => browser.execute(() => document.querySelectorAll('nav .tree-head ki-tooltip').length), (count) => count === 2, { message: 'the «?» and the «+»' });
  const read = { whole: true, space: 'normal', case: 'none', spacing: 'normal' };
  assert.deepEqual([await bubbleOf(browser, 0), await bubbleOf(browser, 1)], [read, read]);
}));

/** The mode, and in it the page the board has open, as the author opens it. */
const mode = (name, entry) => async ({ browser }) => {
  await page(browser, 'click', name, 'navigator');
  await eventually(() => page(browser, 'find', entry, 'navigator'), (hits) => hits.length > 0, { message: `the mode ${name}` });
  await page(browser, 'click', entry, 'navigator');
  await eventually(() => browser.execute((at, wanted) => [...document.querySelectorAll(`${at} [aria-current="page"]`)].some((item) => item.textContent.trim().startsWith(wanted)), NAV, entry), Boolean, { message: `${entry} marked` });
};

/** The boards copied here are from before E167: they draw «Vistas» as a heading of Raíces; it is now a line of the Árbol that folds. */
const but = { Vistas: 'a line that folds since E167' };

boards('shell-6 · the modes Raíces and Cuaderno of the sidebar', withRoots, [
  { go: mode('Raíces', 'Nora Vance'), board: 'Raiz', within: NAV, drawnWithin: DRAWN, least: 20, but },
  { go: mode('Cuaderno', 'Decisiones'), board: 'Decisiones', within: NAV, drawnWithin: DRAWN, least: 12, but },
]);

/** The room between each shown row of a list and the next one. */
function roomBetween(selector) {
  const boxes = [...document.querySelectorAll(selector)].filter((row) => row.checkVisibility()).map((row) => row.getBoundingClientRect());
  return [...new Set(boxes.slice(1).map((box, at) => Math.round(box.top - boxes[at].bottom)))];
}

// PropLateral draws one gap under each row of Ramas, whether or not the part it names has scenes to list.
test('shell-6 · the rows of Ramas stand as close as PropLateral draws them', async () => {
  const renderer = await artboardRenderer();
  try {
    const drawn = await (await renderer.render('PropLateral')).page.evaluate(roomBetween, '.pl-scroll a.vv-row');
    await withRoots('light', async ({ browser }) => {
      await sizeViewport(browser, 1440, 900);
      await eventually(() => browser.execute(() => document.querySelectorAll('nav .tree .vv-row').length), (rows) => rows > 2, { message: 'the branches' });
      assert.deepEqual(await browser.execute(roomBetween, `${NAV} .tree .vv-row`), drawn);
    });
  } finally {
    await renderer.close();
  }
});

// PropEstados, «El lateral al desplazar»: a soft shadow under the headings that stay on top. The dark window adds a light edge,
// and only the lowest of them draws it: under one that another covers, the edge showed as two stray dashes at its round corners.
for (const tab of ['Ramas', 'Raíces']) {
  test(`PropEstados · in dark, only the lowest heading that stays on top of ${tab} draws an edge`, () => withRoots('dark', async ({ browser }) => {
    await sizeViewport(browser, 1440, 420);
    if (tab === 'Raíces') await page(browser, 'click', tab, 'navigator');
    const stuck = await eventually(() => browser.execute(() => {
      const list = document.querySelector('nav .scroll');
      // A little way down: the tab's heading and the first one under it stay, one on the other.
      list.scrollTop = 30;
      return [...list.querySelectorAll('[data-stuck]:not(ki-input)')]
        .sort((one, other) => one.getBoundingClientRect().top - other.getBoundingClientRect().top)
        .map((head) => ({ edge: /0px 1px 0px 0px/.test(getComputedStyle(head).boxShadow), corner: head.matches('.vv-row') ? getComputedStyle(head).borderTopLeftRadius : '0px' }));
    }), (heads) => heads.length >= 2, { message: 'two headings on top' });
    assert.deepEqual(stuck, stuck.map((_, at) => ({ edge: at === stuck.length - 1, corner: '0px' })));
  }));
}
