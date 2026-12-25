// gdd:outside-files-1, outside-files-2 — The notice of what changed outside Vivarium (E16) reads as CambiosFuera draws it
// and as each cell of CambiosFueraEstados draws it, in light and dark.
import { boards } from '../support/same-words.mjs';
import { CHAPTER_6, line, outside, press, root, waitForCard, withOpenPart } from '../support/outside-files.mjs';
import { text } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const CARD = 'vv-outside-card > *';
const opened = (appearance, work) => withOpenPart((context) => work(context), { appearance });

boards('E16 · changes made outside', opened, [
  { go: async ({ browser, space }) => {
    outside.write(space, CHAPTER_6, `${text(space, CHAPTER_6).trimEnd()}\n\nLa propia Nora.\n`);
    outside.replace(space, root('iris'), 'Iris enciende el faro.', 'Iris apaga el faro.');
    outside.write(space, 'tidewater/branches/ep3-harvest-festival/ch-06-nora/part-2.md', '---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: 2\n---\n\nEscrita fuera.\n');
    await waitForCard(browser);
  }, board: 'CambiosFuera', within: CARD, drawnWithin: '.cf', least: 4 },
  { board: 'CambiosFueraEstados', cell: 'Muchos', within: CARD, least: 1 },
  { go: async ({ browser }) => {
    await press(browser, 'Cerrar el aviso');
    await eventually(() => line(browser), Boolean, { message: 'the line it leaves' });
  }, board: 'CambiosFueraEstados', cell: 'Cerrado', within: CARD, least: 1 },
]);

boards('E16 · one file changed outside', opened, [
  { go: async ({ browser, space }) => {
    outside.replace(space, root('iris'), 'Iris enciende el faro.', 'Iris apaga el faro.');
    await waitForCard(browser);
  }, board: 'CambiosFueraEstados', cell: 'Un archivo', within: CARD, least: 1 },
]);
