// gdd:roots-8 — The relation page (Relacion) and Raíces › Quién sabe qué (QuienSabe) are drawn as their boards draw them, in light
// and dark, by the words both say: the two people joined by their label, «El dibujo», and the table of who knows each secret.
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { sizeViewport } from '../support/design-page.mjs';
import { inNotebook } from '../support/notebook.mjs';
import { ROOTS, openRoot } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { boards } from '../support/same-words.mjs';
import { eventually, openView } from '../support/ui.mjs';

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
const knowledgeApp = (appearance, work) => inNotebook(({ browser }) => sized(browser, work), { appearance });

const relation = async ({ browser }) => {
  await openRoot(browser, 'Nora e Iris');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('.root-prose table'))), Boolean, { message: 'the drawing' });
};

const knowledge = async ({ browser }) => {
  await openView(browser, 'Quién sabe qué');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-knows-cross'))), Boolean, { message: 'the secrets listed' });
};

/** A cross opens beside the table, with what the character knows of that secret at that moment. */
const aCross = async ({ browser }) => {
  await browser.execute(() => (document.querySelector('vv-knows-cross button .vv-sabe[data-s="si"]')?.closest('button') ?? document.querySelector('vv-knows-cross button')).click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-knows-detail'))), Boolean, { message: 'the cross beside the table' });
};

const PRESSED = 'the pressed choice is what the character knows: the board chose a suspicion, this cross is known';

boards('roots-8 · the relation page', relationApp, [
  { go: relation, board: 'Relacion', within: 'main', drawnWithin: 'main', least: 11 },
]);

boards('roots-8 · Quién sabe qué', knowledgeApp, [
  { go: knowledge, board: 'QuienSabe', within: 'main', drawnWithin: 'main', least: 8 },
  { go: aCross, board: 'QuienSabe', within: 'vv-knows-detail aside', drawnWithin: 'aside[aria-label="Theo y Las cartas"]', least: 6,
    but: { 'Lo sabe': PRESSED, 'Lo sospecha': PRESSED } },
]);
