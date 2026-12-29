// gdd:roots-8 — The relation page (Relacion) is drawn as its board draws it, in light and dark, by the words both say: the two
// people joined by their label and «El dibujo». The table of QuienSabe gave way to «Descubrimientos» (E142, E170), checked in
// discoveries.test.mjs.
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { sizeViewport } from '../support/design-page.mjs';
import { ROOTS, openRoot } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { boards } from '../support/same-words.mjs';
import { eventually } from '../support/ui.mjs';

/** The relation of the fixture with a summary and its drawing, as an author writes them. */
function withDrawing(space) {
  const file = path.join(space, ROOTS, 'relationships', 'nora-iris.md');
  const source = readFileSync(file, 'utf8');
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
  { go: relation, board: 'Relacion', within: 'main', drawnWithin: 'main', least: 11 },
]);

