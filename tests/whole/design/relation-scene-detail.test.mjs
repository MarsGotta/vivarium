// gdd:relations-7 who-knows-1 — polish 5 (roots): the detail of a scene of a relation, the old notes of Quién sabe qué with their
// «Quién» and «Quitar», and the question before taking one out are drawn as EstadosEscena draws them, in light and dark.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { notebookSpace, WORK } from '../support/notebook.mjs';
import { openRoot } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { git, removeSpace } from '../support/space.mjs';
import { eventually, openView, openWork } from '../support/ui.mjs';
import { PART_2 } from '../support/paths.mjs';

const PART_1 = PART_2.replace('part-2', 'part-1');
/** The detail card, its rows and the button that opens it: on the board and in the app, by the same facts. */
function measureDetail(board) {
  const own = (element) => (element ? getComputedStyle(element) : null);
  const root = board ? document.querySelector('#st-scene') : document.querySelector('vv-together-latest');
  const card = root.querySelector('.scene-detail');
  const title = card.querySelector('.detail-title') ?? card.querySelector('span[style*="600"]');
  const who = card.querySelector('.detail-who');
  const name = who.firstElementChild;
  const toggle = root.querySelector('ki-icon-button');
  const button = who.querySelector('ki-button');
  const c = own(card);
  return {
    card: [c.borderTopLeftRadius, c.borderTopWidth, c.backgroundColor, c.paddingTop, c.paddingLeft, c.fontSize].join('|'),
    title: [own(title).fontWeight, own(title).fontSize].join('|'),
    who: [own(who).gridTemplateColumns.split(' ')[0], own(name).color].join('|'),
    button: [button.getAttribute('size'), button.getAttribute('variant')].join('|'),
    toggle: [toggle.getAttribute('size'), toggle.getAttribute('variant'), toggle.getAttribute('label')].join('|'),
    open: [(card.querySelector('.detail-link') ?? card.querySelector('a[href]')).textContent.trim(), own(card.querySelector('.detail-link') ?? card.querySelector('a[href]')).color].join('|'),
    says: button.textContent.trim(),
  };
}

/** The old notes: the filter, who and until when under a title, and the two quiet buttons at the end. */
function measureNotes(board) {
  const own = (element) => (element ? getComputedStyle(element) : null);
  const root = board ? document.querySelector('#st-notes') : document.querySelector('vv-who-knows .notes');
  // The row that says who and has no retired phrases: «Nora ya lo sabe».
  const item = [...root.querySelectorAll('ul li')].find((row) => row.textContent.includes('Nora ya lo sabe'));
  const filter = root.querySelector('ki-select');
  const line = item.querySelector('.vv-meta');
  const actions = [...item.querySelector('.note-actions').querySelectorAll('ki-button')].map((button) => `${button.textContent.trim()}:${button.getAttribute('size')}:${button.getAttribute('variant')}`);
  return {
    filter: [filter.getAttribute('label'), filter.getAttribute('size')].join('|'),
    item: [own(item).display, own(item).paddingTop, own(item).borderTopWidth, own(item).fontSize].join('|'),
    line: [line.textContent.trim(), own(line).color].join('|'),
    actions: actions.join(','),
  };
}

function compare(app, drawing, description) {
  const differences = new Differences(description);
  for (const [name, expected] of Object.entries(drawing)) differences.equal(name, app[name], expected);
  differences.assertNone();
}

const PART_2_BODY = ['---', 'type: Branch', 'x-vivarium-level: part', 'status: draft', 'x-vivarium-order: 2', '---', '', 'Iris caminaba sola por el muelle.', '', '* * *', '', 'Más tarde, Nora volvió con la radio y Iris Calloway la miró.', ''].join('\n');
const PART_1_BODY = ['---', 'type: Branch', 'x-vivarium-level: part', 'status: draft', 'x-vivarium-order: 1', '---', '', 'Iris Calloway dejó el farol junto a la verja y Nora la esperaba en la cocina.', ''].join('\n');
const prepare = (space) => {
  writeFileSync(path.join(space, PART_1), PART_1_BODY);
  writeFileSync(path.join(space, PART_2), PART_2_BODY);
};

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`relations-7 · the detail of a scene matches its drawing in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const board = await renderer.render(`${prefix}EstadosEscena`, { height: 1180 });
      const drawn = await board.page.evaluate(measureDetail, true);
      await inRootActions(async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        await openRoot(browser, 'Nora e Iris');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-together-latest .scene-detail-toggle'))), Boolean, { message: 'the latest scenes' });
        // Relacion draws «Juntas a lo largo de la historia» 28 under what comes before it: here, the paragraph of the text.
        const gap = await browser.execute(() => Math.round(document.querySelector('.together-heading').getBoundingClientRect().top
          - document.querySelector('.root-prose .ProseMirror > p').getBoundingClientRect().bottom));
        assert.equal(gap, 28);
        await browser.execute(() => document.querySelector('vv-together-latest .scene-detail-toggle').click());
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-together-latest vv-scene-detail .scene-detail'))), Boolean, { message: 'the detail' });
        compare(await browser.execute(measureDetail, false), drawn, 'The detail of a scene');
      }, { appearance, prepare });
    } finally {
      await renderer.close();
    }
  });
}

async function inNotes(appearance, run) {
  const space = notebookSpace();
  const note = (title, who) => `---\ntype: Knowledge\ntitle: ${title}\nx-vivarium-date: "2026-12-02"\nx-vivarium-who: ${who}\nx-vivarium-until: episodio 6\n---\n\n${title}.\n`;
  writeFileSync(path.join(space, `${WORK}/notebook/knowledge/iris-no-sabe.md`), note('Iris no sabe de la carta', 'Iris'));
  writeFileSync(path.join(space, `${WORK}/notebook/knowledge/nora-ya-lo-sabe.md`), note('Nora ya lo sabe', 'Nora'));
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Notes');
  const app = await launchApp(space, { appearance });
  try {
    await openWork(app.browser);
    await sizeViewport(app.browser, 1440, 900);
    return await run(app.browser);
  } finally {
    try {
      await app.close();
    } finally {
      removeSpace(space);
    }
  }
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`who-knows-1 · the old notes with their filter, who and Quitar match their drawing in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const board = await renderer.render(`${prefix}EstadosEscena`, { height: 1180 });
      const drawn = await board.page.evaluate(measureNotes, true);
      await inNotes(appearance, async (browser) => {
        await openView(browser, 'Descubrimientos');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-who-knows .note-list li .note-actions'))), Boolean, { message: 'the old notes' });
        compare(await browser.execute(measureNotes, false), drawn, 'The old notes');
      });
    } finally {
      await renderer.close();
    }
  });
}
