// gdd:roots-8 — The relation page (Relacion) is drawn as its board draws it, in light and dark, by the words both say: the two
// people joined by their label and «El dibujo». The table of QuienSabe gave way to «Descubrimientos» (E142, E170), checked in
// discoveries.test.mjs.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { sizeViewport } from '../support/design-page.mjs';
import { PART_2 } from '../support/paths.mjs';
import { ROOTS, openRoot } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { boards, piece } from '../support/same-words.mjs';
import { eventually } from '../support/ui.mjs';

/** How each of the two lives it, which the page draws as a grid of its own (Relacion draws one, «El dibujo»). */
const LIVED = 'x-vivarium-properties:\n  - name: Lo que siente\n    holds: text-per-root\n    values:\n'
  + '      - of: ../characters/nora-vance.md\n        value: Cuidado\n      - of: ../characters/iris-calloway.md\n        value: Prisa\n';

/** The relation of the fixture with a summary, how each one lives it and its drawing, as an author writes them. */
function withDrawing(space) {
  const file = path.join(space, ROOTS, 'relationships', 'nora-iris.md');
  const source = readFileSync(file, 'utf8').replace('x-vivarium-alias: [Ellas dos]\n', `x-vivarium-alias: [Ellas dos]\n${LIVED}`);
  // The two meet in one scene, so the page draws where they are together.
  appendFileSync(path.join(space, PART_2), '\n\nNora Vance esperaba a Iris Calloway en la cocina.\n');
  writeFileSync(file, `${source.trimEnd()}\n\n## El dibujo\n\n|  | Nora | Iris |\n| --- | --- | --- |\n| Lo que siente | Quiere contarlo y no sabe cómo | Paciencia, y ganas de saber |\n| Su frontera | No contarlo en el puerto | No ser un rumor delante de otros |\n`);
}

const sized = async (browser, work) => {
  await sizeViewport(browser, 1440, 900);
  await work({ browser });
};

const relationApp = (appearance, work) => inRootActions(({ browser }) => sized(browser, work), { appearance, prepare: withDrawing });
const relation = async ({ browser }) => {
  await openRoot(browser, 'Nora e Iris');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('.root-prose table'))), Boolean, { message: 'the drawing' });
};

boards('roots-8 · the relation page', relationApp, [
  { go: relation, board: 'Relacion', within: 'main', drawnWithin: 'main', least: 11, pieces: [
    piece('the grid of how each lives it', 'vv-relation-grid .grid', 'main .pr-grid', ['background-color']),
    piece('its heading', 'vv-relation-grid h2', 'main h2', ['margin-bottom']),
    piece('a header cell of that grid, with one line above it, the card\'s', 'vv-relation-grid .head', 'main .pr-grid > .pr-h', ['border-top-width']),
    piece('«El dibujo», the whole column wide', '.root-prose table', 'main .pr-grid', ['.offsetWidth']),
    piece('its first column', '.root-prose table th:first-child', 'main .pr-grid > .pr-h', ['.offsetWidth']),
    // The app's «+ Fila» stands with its table, so the heading is 28 under the whole of that block.
    piece('«Juntas» under the drawing', '.together-heading', 'main .pr-grid + h2', ['under'], ['.root-prose .ProseMirror > .vv-table', 'main .pr-grid']),
  ] },
]);


// The two of the fixture as it is never meet: the line that says so has no heading to set it apart from the text above.
test('relations-9 · the line of two who never met stands 16 under the text above it', () => inRootActions(({ browser }) => sized(browser, async () => {
  await openRoot(browser, 'Nora e Iris');
  const gap = await eventually(() => browser.execute(() => {
    const section = document.querySelector('vv-root-together');
    const line = section?.textContent.includes('Aún no coinciden') && section.querySelector('p');
    return line ? Math.round(line.getBoundingClientRect().top - section.previousElementSibling.getBoundingClientRect().bottom) : null;
  }), (found) => found !== null, { message: 'the line of a pair that never met' });
  assert.equal(gap, 16);
})));
