// gdd:presence-1 presence-4 — «Quién está en cada escena» looks as its two artboards draw it (Presencia, OscuroPresencia):
// the quiet line, the question before the check runs, the proposal's card, and the same check inside «Revisar», which took in «Comprobar» on 24 December 2026.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { BRANCH } from '../support/claude-review.mjs';
import { press } from '../support/canon.mjs';
import { PART_2 } from '../support/paths.mjs';
import { openRoot, showAllScenes } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { eventually, page } from '../support/ui.mjs';

const PART_1 = PART_2.replace('part-2', 'part-1');
const IRIS = 'roots/characters/iris-calloway.md';
const HAND = 'Ella le sujetó la mano';
const front = (order) => ['---', 'type: Branch', 'x-vivarium-level: part', 'status: draft', `x-vivarium-order: ${order}`, '---', '', ''].join('\n');
const PART_1_BODY = `${front(1)}Nora Vance esperaba en la cocina.\n`;
const PART_2_BODY = `${front(2)}Iris Calloway dejó el farol junto a la verja.\n\n* * *\n\nNora Vance volvió con la radio. ${HAND} y no la soltó.\n\n* * *\n\nIris Calloway y Nora Vance se miraron.\n`;
const PROPOSALS = [{ branch: BRANCH, scene: 1, root: IRIS, evidence: HAND }];
const prepare = (space) => {
  writeFileSync(path.join(space, PART_1), PART_1_BODY);
  writeFileSync(path.join(space, PART_2), PART_2_BODY);
};

// Each piece is read on the drawing and on the app: what the app must have comes from the drawing. The box of a block is
// compared by its height and by the width of its buttons (the columns around them differ), and every style it shows.
function measure(selector) {
  const root = document.querySelector(selector);
  if (!root) return null;
  const css = (element) => {
    const style = getComputedStyle(element);
    return [style.display, style.flexDirection, style.flexWrap, style.alignItems, style.columnGap, style.rowGap, style.paddingTop,
      style.paddingRight, style.paddingBottom, style.paddingLeft, style.backgroundColor, style.borderTopWidth, style.borderTopColor,
      style.borderTopLeftRadius, style.fontSize, style.lineHeight, style.fontWeight, style.color].join('|');
  };
  const walk = (element, depth) => {
    const own = [...element.childNodes].filter((node) => node.nodeType === 3).map((node) => node.data).join('').replace(/\s+/g, ' ').trim();
    const box = element.getBoundingClientRect();
    const button = element.localName === 'ki-button';
    return [
      `${'  '.repeat(depth)}${element.localName}${button ? `[${element.getAttribute('variant')},${element.getAttribute('size')}]` : ''} ${own}`,
      css(element), Math.round(box.height), button ? Math.round(box.width) : null,
      ...[...element.children].flatMap((child) => walk(child, depth + 1)),
    ];
  };
  return walk(root, 0);
}

const DRAWN = { line: '[data-d="relation"] [data-d="line"]', asking: '[data-d="relation"] [data-d="asking"]', card: '[data-d="relation"] [data-d="card"]', panelCard: '[data-d="panel"] [data-d="card"]' };
const RELATION = 'vv-root-together vv-presence-check';
const PANEL = 'vv-review-panel vv-presence-check';

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`presence-1, presence-4 · the check of who is present matches Presencia in ${appearance}`, () => inRootActions(async ({ browser, fake }) => {
    const renderer = await artboardRenderer();
    try {
      const board = (await renderer.render(`${prefix}Presencia`)).page;
      const drawn = Object.fromEntries(await Promise.all(Object.entries(DRAWN).map(async ([name, selector]) => [name, await board.evaluate(measure, selector)])));
      await sizeViewport(browser, 1440, 900);
      fake.write('presence.json', JSON.stringify(PROPOSALS));
      await openRoot(browser, 'Nora e Iris');
      await showAllScenes(browser);
      await eventually(() => browser.execute(() => document.querySelector('vv-root-together')?.textContent.includes('Comprobar con IA')), Boolean, { message: 'the check on the relation page' });
      const shown = {};
      shown.line = await browser.execute(measure, `${RELATION} .presence .line`);
      await press(browser, 'Comprobar con IA', RELATION);
      await eventually(() => browser.execute(() => document.querySelector('vv-root-together')?.textContent.includes('Leerá 3 escenas')), Boolean, { message: 'the question' });
      shown.asking = await browser.execute(measure, `${RELATION} .presence .line`);
      await press(browser, 'Comprobar', RELATION);
      await eventually(() => browser.execute((selector) => document.querySelectorAll(selector).length, `${RELATION} .card`), (count) => count === 1, { message: 'the card', timeout: 30_000 });
      shown.card = await browser.execute(measure, `${RELATION} .card`);
      // The same check in «Revisar», for the part in the editor: no «where» line, because the part is the place.
      await showAllScenes(browser);
  await browser.execute(() => [...document.querySelectorAll('vv-root-together .together-scene ki-button')].at(-1).click());
      await eventually(() => page(browser, 'shownText', 'editor'), (text) => text.includes('se miraron'), { message: 'the part in the editor' });
      await page(browser, 'click', 'Revisar', 'titleBar');
      await eventually(() => browser.execute((selector) => Boolean(document.querySelector(`${selector} .line`)), PANEL), Boolean, { message: 'the check in the panel' });
      const panelLine = await browser.execute(measure, `${PANEL} .presence`);
      await press(browser, 'Comprobar quién está', PANEL);
      await press(browser, 'Comprobar', PANEL);
      await eventually(() => browser.execute((selector) => document.querySelectorAll(selector).length, `${PANEL} .card`), (count) => count === 1, { message: 'the card in the panel', timeout: 30_000 });
      shown.panelCard = await browser.execute(measure, `${PANEL} .card`);

      // The relation page also draws the words of the line, the question and the card.
      for (const name of ['line', 'asking', 'card', 'panelCard']) {
        assert.ok(drawn[name], `the artboard draws ${name}`);
        assert.deepEqual(shown[name], drawn[name], `${name} in ${appearance}`);
      }
      // The panel offers the same line, with its own words.
      assert.ok(panelLine.some((entry) => String(entry).includes('Comprobar quién está')), 'the panel offers «Comprobar quién está»');
    } finally {
      await renderer.close();
    }
  }, { appearance, prepare, claude: { review: 'presence' } }));
}
