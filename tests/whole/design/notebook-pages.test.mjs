// gdd:notebook-10 — The pages of the Cuaderno look as their boards draw them, light and dark: Decisiones, Revisiones and Entregas
// (the month with a part chosen) and the states of Entregas (EntregasEstados), with their Oscuro twins.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { notebookSpace, openNotebook, openRow, WORK } from '../support/notebook.mjs';
import { makeStateSpace, withState } from '../support/publication.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openView, openWork } from '../support/ui.mjs';
import { pointAt, pointAway, press } from '../support/views.mjs';

/** The day Entregas.dc.html draws as today. */
const NOW = '2026-12-15T10:00:00Z';

const DECISIONS = [
  ['pendiente', '13', 'En 8 (I), Iris ya no le reprocha a Nora que solo venga cuando le conviene', 'x-vivarium-retired-phrases:\n  - contaba las barcas amarradas\n', 'Ese reproche se deja para el capítulo 10.'],
  ['gusta', '11', 'Nora todavía no le dice a Iris que le gusta', '', 'Se mantiene hasta 9 (II). La IA lo tiene en cuenta al proponer.'],
  ['dormida', '12', 'En 7 (II), Iris se queda dormida hablando con Nora', '', 'Sustituye a la llamada que cortaba Iris.'],
  ['retirada', '10', 'Las vísperas pasan a ser capítulos numerados', 'x-vivarium-retired-phrases:\n  - una frase que no está\n', 'El de la segunda red es ahora 12 (IV).'],
];
const REVISIONS = [
  ['despedida', '13', '8 (II): la despedida pierde una frase', 'part-1.md', 'La imagen de la verja ya decía lo mismo.'],
  ['banco', '13', '8 (I): la red queda entre los dos bancos', 'part-1.md', ''],
  ['farol', '11', '8 (III): el farol se queda encendido', 'part-2.md', ''],
];

function entry(space, folder, name, front, body) {
  const file = path.join(space, WORK, 'notebook', folder, `${name}.md`);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, `---\n${front}---\n\n${body}\n`);
}

/** The notebook with the entries the boards of Decisiones and Revisiones name. */
function memorySpace() {
  const space = notebookSpace();
  for (const [name, day, title, more, body] of DECISIONS) {
    const state = name === 'retirada' ? 'retirada' : 'decidida';
    entry(space, 'decisions', name, `type: Decision\ntitle: "${title}"\nx-vivarium-decided-on: "2026-12-${day}"\n${more}x-vivarium-state: ${state}\n`, body);
  }
  for (const [name, day, title, part, body] of REVISIONS) {
    const about = `x-vivarium-about: branches/ep3-harvest-festival/ch-05-iris/${part}\n`;
    entry(space, 'revisions', name, `type: Revision\ntitle: "${title}"\nx-vivarium-date: "2026-12-${day}"\n${about}x-vivarium-before: "Amarró la barca despacio, por alargar un rato más la tarde en el muelle."\nx-vivarium-after: "Amarró la barca despacio."\n`, body);
  }
  return space;
}

/** December 2026 as Entregas draws it: published parts behind, one draft today and planned ones ahead, one whose day went by. */
function monthSpace() {
  const space = makeStateSpace({ part1: { status: 'stable', published: '2026-12-05' }, part2: { status: 'draft', planned: '2026-12-15' } });
  const folder = path.join(space, WORK, 'branches/ep3-harvest-festival/ch-05-iris');
  const part = (order, status, { empty = false, ...fields }) => {
    const source = Buffer.from(`---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: ${order}\n---\n\n${empty ? '' : 'Una parte más.\n'}`);
    writeFileSync(path.join(folder, `part-${order}.md`), withState(source, status, fields));
  };
  part(3, 'draft', { planned: '2026-12-14' });
  part(4, 'approved', { planned: '2026-12-19' });
  // A part with nothing written yet: what the card over an entry says «Por escribir» of.
  part(5, 'draft', { planned: '2026-12-20', empty: true });
  return space;
}

const inSpace = (make) => async (appearance, work) => {
  const space = make();
  const app = await launchApp(space, { appearance, env: { VIVARIUM_DEBUG_NOW: NOW } });
  try {
    await openWork(app.browser);
    await work({ app, browser: app.browser, space });
  } finally {
    await app.close();
    removeSpace(space);
  }
};

const openMonth = async (browser) => {
  await openView(browser, 'Calendario');
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-calendar .entry[data-part]').length), (count) => count >= 4, { message: 'the parts of the month' });
};
/** One click on the part of `day` shows its detail at the right. */
const choose = async (browser, day) => {
  await press(browser, `vv-calendar [data-date="${day}"] .entry`);
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-delivery-detail'))), Boolean, { message: 'the detail of the part' });
};
const pressIn = (browser, scope, words) => eventually(() => browser.execute((within, said) => {
  const found = [...document.querySelectorAll(`${within} ki-button, ${within} button`)].find((item) => item.textContent.trim() === said);
  found?.click();
  return Boolean(found);
}, scope, words), Boolean, { message: `«${words}»` });
/** Writes in the field of the day, as she does when she wants no mouse. */
const typeDay = (browser, words) => browser.execute((said) => {
  const field = document.querySelector('vv-delivery-when input');
  field.value = said;
  field.dispatchEvent(new Event('input', { bubbles: true }));
}, words);
const see = (browser, selector) => eventually(() => browser.execute((at) => Boolean(document.querySelector(at)), selector), Boolean, { message: selector });

boards('notebook-10 · Decisiones and Revisiones', inSpace(memorySpace), [
  { go: async ({ browser }) => { await openNotebook(browser, 'Decisiones'); await see(browser, 'li[data-standing="pending"]'); }, board: 'Decisiones', within: 'main', drawnWithin: 'main', least: 8 },
  // E114: the decision she pressed is read in the panel at the right.
  { go: ({ browser }) => openRow(browser, 'En 8 (I), Iris ya no le reprocha a Nora que solo venga cuando le conviene'), board: 'Decisiones', within: 'main .vv-side', drawnWithin: 'aside.cq-s', least: 4 },
  { go: async ({ browser }) => { await openNotebook(browser, 'Revisiones'); await openRow(browser, REVISIONS[0][2]); }, board: 'Revisiones', within: 'main .column', drawnWithin: 'main', least: 7 },
  // E114: the revision she pressed is read in the panel at the right, not inside its row.
  { go: async () => undefined, board: 'Revisiones', within: 'main .vv-side', drawnWithin: 'aside.cq-s', least: 6 },
]);

boards('notebook-10 · Entregas, the month and a part of it', inSpace(monthSpace), [
  { go: async ({ browser }) => { await openMonth(browser); await choose(browser, '2026-12-15'); }, board: 'Entregas', within: 'vv-calendar', drawnWithin: 'main, aside', least: 12 },
  { go: async ({ browser }) => { await press(browser, 'vv-side ki-icon-button'); await pointAt(browser, '[data-date="2026-12-20"] .entry'); }, board: 'EntregasEstados', cell: 'Al pasar por una entrega', within: '.vv-tip-card', least: 1 },
  { go: async ({ browser }) => { await pointAway(browser); await choose(browser, '2026-12-14'); }, board: 'EntregasEstados', cell: 'La fecha ya pasó', within: 'vv-delivery-past', least: 3 },
  { go: ({ browser }) => pressIn(browser, 'vv-delivery-past', 'Ya está publicada'), board: 'EntregasEstados', cell: 'Decir que ya está publicada', within: 'vv-delivery-published', least: 3 },
  { go: async ({ browser }) => { await choose(browser, '2026-12-15'); await pressIn(browser, 'vv-delivery-when', 'Cambiar'); await see(browser, 'vv-delivery-when input'); await typeDay(browser, 'vier'); }, board: 'EntregasEstados', cell: 'Elegir la fecha escribiendo', within: 'vv-delivery-when', least: 3 },
]);

/** A day with more than three, a part she touched after approving it, and the three planned ahead whose order a move would change. */
function crowdedSpace() {
  const space = monthSpace();
  const folder = path.join(space, WORK, 'branches/ep3-harvest-festival/ch-05-iris');
  for (const order of [6, 7, 8]) {
    const fields = order === 6 ? 'x-vivarium-reopened: "2026-12-10"\n' : '';
    writeFileSync(path.join(folder, `part-${order}.md`), `---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: ${order}\nx-vivarium-planned: "2026-12-20"\n${fields}---\n\nUna parte más.\n`);
  }
  return space;
}

boards('notebook-10 · Entregas, a day with many, a move that changes the order and a month with nothing', inSpace(crowdedSpace), [
  { go: ({ browser }) => openMonth(browser), board: 'EntregasEstados', cell: 'Un día con muchas', within: '[data-date="2026-12-20"]', least: 1 },
  { go: async ({ browser }) => { await choose(browser, '2026-12-14'); await pressIn(browser, 'vv-delivery-when', 'Cambiar'); await press(browser, '[data-date="2026-12-22"] .number'); await see(browser, 'vv-delivery-question .choices'); }, board: 'EntregasEstados', cell: 'Mover también lo que viene detrás', within: '.vv-side', least: 3 },
  { go: async ({ browser }) => { await pressIn(browser, 'vv-delivery-question', 'Cancelar'); await press(browser, 'vv-side ki-icon-button'); await choose(browser, '2026-12-20'); await press(browser, '.entry', 'Capítulo 5 (VI)'); }, board: 'EntregasEstados', cell: 'Aprobada, pero la has tocado', within: '.vv-side', least: 3 },
  { go: async ({ browser }) => { await press(browser, '.months ki-icon-button[aria-label], .months ki-icon-button:nth-of-type(2)'); await see(browser, 'vv-calendar .free'); }, board: 'EntregasEstados', cell: 'Nada previsto', within: 'vv-calendar .free', least: 1 },
]);

const allOut = () => {
  const space = makeStateSpace({ part1: { status: 'stable', published: '2026-12-05' }, part2: { status: 'stable', published: '2026-12-09' } });
  writeFileSync(path.join(space, WORK, 'outline.md'), '---\ntype: Outline\n---\n\nDos partes.\n');
  return space;
};
boards('notebook-10 · Entregas with nothing left to date', inSpace(allOut), [
  { go: async ({ browser }) => { await openView(browser, 'Calendario'); await see(browser, 'vv-delivery-aside'); }, board: 'EntregasEstados', cell: 'Todo publicado', within: '.vv-side', least: 3 },
]);
