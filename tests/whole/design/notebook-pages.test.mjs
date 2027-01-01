// gdd:notebook-10 — The pages of the Cuaderno look as their boards draw them, light and dark: Decisiones, Revisiones and Entregas
// (the month with a part chosen) and the states of Entregas (EntregasEstados), with their Oscuro twins.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { SETTINGS_FILE } from '../support/appearance.mjs';
import { notebookSpace, openNotebook, openRow, WORK, writeDecision } from '../support/notebook.mjs';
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
  const found = [...document.querySelectorAll(`${within} ki-button, ${within} button, ${within} ki-segment`)].find((item) => item.textContent.trim() === said);
  (found?.localName === 'ki-segment' ? found.shadowRoot.querySelector('button') : found)?.click();
  return Boolean(found);
}, scope, words), Boolean, { message: `«${words}»` });
/** Writes in the field of the day, as she does when she wants no mouse. */
const typeDay = (browser, words) => browser.execute((said) => {
  const field = document.querySelector('vv-delivery-when input');
  field.value = said;
  field.dispatchEvent(new Event('input', { bubbles: true }));
}, words);
const see = (browser, selector) => eventually(() => browser.execute((at) => Boolean(document.querySelector(at)), selector), Boolean, { message: selector });

/** What Revisiones draws of the words before and after: a mark that goes with the words, line by line, and ends where they end. */
const marks = ({ struck, added }, { css }) => Object.fromEntries([['before', struck], ['after', added]].flatMap(([name, words]) => [
  [`${name}: the box of the mark`, css(words, 'display')], [`${name}: its ground`, css(words, 'backgroundColor')], [`${name}: its corners`, css(words, 'borderTopLeftRadius')],
]));

boards('notebook-10 · Decisiones and Revisiones', inSpace(memorySpace), [
  { go: async ({ browser }) => { await openNotebook(browser, 'Decisiones'); await see(browser, 'li[data-standing="pending"]'); }, board: 'Decisiones', within: 'main', drawnWithin: 'main', least: 8 },
  // E114: the decision she pressed is read in the panel at the right.
  { go: ({ browser }) => openRow(browser, 'En 8 (I), Iris ya no le reprocha a Nora que solo venga cuando le conviene'), board: 'Decisiones', within: 'main .vv-side', drawnWithin: 'aside.cq-s', least: 4 },
  { go: async ({ browser }) => { await openNotebook(browser, 'Revisiones'); await openRow(browser, REVISIONS[0][2]); }, board: 'Revisiones', within: 'main .column', drawnWithin: 'main', least: 7 },
  // E114: the revision she pressed is read in the panel at the right, not inside its row.
  { go: async () => undefined, board: 'Revisiones', within: 'main .vv-side', drawnWithin: 'aside.cq-s', least: 6,
    measures: { app: { struck: '.both .vv-del p', added: '.both .vv-add p' }, drawn: { struck: '.cq-d .vv-del', added: '.cq-d .vv-add' }, read: marks } },
]);

test('notebook-10 · the field of a new decision has no grip, as Decisiones and Revisiones draw theirs, and grows with what she writes', () => inSpace(memorySpace)('light', async ({ browser }) => {
  await openNotebook(browser, 'Decisiones');
  const field = () => browser.execute(() => {
    const box = document.querySelector('vv-decision-new textarea');
    return { grip: getComputedStyle(box).resize, height: box.clientHeight, whole: box.scrollHeight === box.clientHeight };
  });
  await writeDecision(browser, 'Una línea.', false);
  const short = await field();
  assert.deepEqual(short, { grip: 'none', height: 44, whole: true }, 'two lines of 22');
  await writeDecision(browser, 'Iris no cuenta barcas.\n'.repeat(5), false);
  const long = await field();
  assert.ok(long.whole && long.height > short.height, JSON.stringify(long));
}));

/** The same notebook, of an author who reads at 200 %. */
function enlargedSpace() {
  const space = memorySpace();
  mkdirSync(path.join(space, path.dirname(SETTINGS_FILE)), { recursive: true });
  writeFileSync(path.join(space, SETTINGS_FILE), JSON.stringify({ text: { font: 'literata', width: 'medium', size: 36 } }));
  return space;
}

test('notebook-10 · at 200 % in the narrowest window the words of a new decision keep off the edges of their box, and the name of a decision has half of its row', () => inSpace(enlargedSpace)('light', async ({ browser }) => {
  await browser.setWindowRect(null, null, 960, 600);
  await eventually(() => browser.execute(() => getComputedStyle(document.documentElement).getPropertyValue('--vv-text-scale')), (scale) => scale === '2', { message: 'the text at twice its size' });
  await openNotebook(browser, 'Decisiones');
  await see(browser, 'li[data-standing="pending"]');
  const [air, state] = await browser.execute(() => {
    const box = document.querySelector('vv-decision-new .closed');
    const words = document.createRange();
    words.selectNodeContents(box);
    const row = document.querySelector('li[data-standing="pending"] .head');
    const wide = (element) => element.getBoundingClientRect().width;
    return [words.getBoundingClientRect().top - box.getBoundingClientRect().top, wide(row.querySelector('.state')) / wide(row)];
  });
  assert.ok(air >= 8, `${air} points over the words`);
  assert.ok(state < 0.51, `its state takes ${state} of the row`);
}));

/**
 * Takes the part of one day over another and leaves in the page a copy of what the pointer carries. WebDriver cannot drive a drag of the
 * system: the page's own events do.
 */
const dragOver = (browser, from, to) => browser.execute((from, to) => {
  const data = new DataTransfer();
  data.setDragImage = (image) => document.querySelector('vv-calendar').append(image.cloneNode(true));
  const fire = (selector, type) => document.querySelector(selector).dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: data }));
  fire(`[data-date="${from}"] .entry`, 'dragstart');
  fire(`[data-date="${to}"]`, 'dragover');
}, from, to);

/** The icon of a block that says there is nothing, and the space between its pieces. */
const quietBlock = ({ one, box }) => {
  const icon = getComputedStyle(one('ki-icon'));
  const [title, words] = [box('b'), one('b').nextElementSibling.getBoundingClientRect()];
  return { icon: `${one('ki-icon').name} ${icon.width} ${icon.color}`, 'under the icon': title.top - box('ki-icon').bottom, 'under the title': words.top - title.bottom };
};
/** The parts with no day, each a row to press: what is around each one, and the space under the name of the list. */
const undatedRows = (list) => `({ all, words }) => {
  const rows = all('button.vv-plain').slice(0, 2);
  const [first, second] = rows.map((row) => row.getBoundingClientRect());
  const line = getComputedStyle(rows[1]);
  return { rows: rows.length, 'under the name': first.top - words(${JSON.stringify(list)}).bottom, 'between two rows': second.top - first.bottom, 'over the words': line.paddingTop, line: line.borderTopWidth + ' ' + line.borderTopColor };
}`;

boards('notebook-10 · Entregas, the month and a part of it', inSpace(monthSpace), [
  // A part that is out says she marked it, and one that is not says who publishes it and where.
  { go: async ({ browser }) => { await openMonth(browser); await choose(browser, '2026-12-05'); }, board: 'Entregas', state: { sel: 9 }, within: 'vv-calendar .vv-side', drawnWithin: 'main .vv-side', least: 6, must: ['Marcada por ti'] },
  { go: ({ browser }) => choose(browser, '2026-12-15'), board: 'Entregas', within: 'vv-calendar', drawnWithin: 'main, aside', least: 12 },
  {
    board: 'Entregas', within: 'vv-calendar .vv-side', drawnWithin: 'main .vv-side', least: 8, must: ['La publicas tú, donde sueles publicar'],
    measure: ({ words }) => ({
      'under «Cuándo»': words('Martes 15 de diciembre').top - words('Cuándo').bottom,
      'over the actions': words('Dar por aprobada').top - words('La publicas tú, donde sueles publicar').bottom,
    }),
  },
  {
    go: ({ browser }) => pressIn(browser, 'vv-delivery-when', 'Cambiar'), board: 'Entregas', state: { mv: true }, within: 'vv-calendar', drawnWithin: 'main', least: 12, must: ['Cancelar'],
    measure: ({ all, one, words }) => ({
      'under the day': words('Pulsa el día en el calendario.').top - words('Martes 15 de diciembre').bottom,
      'the lines of the hint': getComputedStyle(all('.vv-side p.vv-meta').at(-1)).lineHeight,
      'a day it can go to': `${getComputedStyle(one('[data-mueve], [data-moving]')).borderTopStyle} ${all('[data-mueve], [data-moving]').length}`,
    }),
  },
  {
    // Entregas:81: the line comes with the list under it, and here every part has its day.
    go: async ({ browser }) => {
      await press(browser, 'vv-side ki-icon-button');
      await see(browser, 'vv-delivery-aside aside');
      assert.equal(await browser.execute(() => document.querySelector('vv-delivery-aside aside').lastElementChild.localName), 'p', 'nothing under how it works');
    },
  },
  { go: ({ browser }) => pointAt(browser, '[data-date="2026-12-20"] .entry'), board: 'EntregasEstados', cell: 'Al pasar por una entrega', within: '.vv-tip-card', least: 1 },
  { go: async ({ browser }) => { await pointAway(browser); await choose(browser, '2026-12-14'); }, board: 'EntregasEstados', cell: 'La fecha ya pasó', within: 'vv-delivery-past', least: 3 },
  {
    go: ({ browser }) => pressIn(browser, 'vv-delivery-past', 'Ya está publicada'), board: 'EntregasEstados', cell: 'Decir que ya está publicada', within: 'vv-delivery-published', least: 3, must: ['Cambiar'],
    measure: ({ words, box, one }) => ({
      'the field': box('.vv-ar-inp').height,
      'what it asks for': getComputedStyle(one('.vv-ar-inp'), one('input.vv-ar-inp') ? '::placeholder' : null).color,
      'under the question': box('.vv-ar-inp').top - words('¿Dónde la has publicado?').bottom,
      'under the field': words('Hoy, martes 15').top - box('.vv-ar-inp').bottom,
      'from the day to «Cambiar»': words('Cambiar').left - words('Hoy, martes 15').right,
      'under the day': words('Publicada').top - words('Hoy, martes 15').bottom,
    }),
  },
  {
    go: async ({ browser }) => { await choose(browser, '2026-12-15'); await pressIn(browser, 'vv-delivery-when', 'Cambiar'); await see(browser, 'vv-delivery-when input'); await typeDay(browser, 'vier'); },
    board: 'EntregasEstados', cell: 'Elegir la fecha escribiendo', within: 'vv-delivery-when', least: 3,
    measure: ({ box }) => ({ 'the field': box('.vv-ar-inp').height, 'under the field': box('.vv-pop').top - box('.vv-ar-inp').bottom }),
  },
  {
    go: async ({ browser }) => { await choose(browser, '2026-12-14'); await pressIn(browser, 'vv-delivery-when', 'Cambiar'); await press(browser, '[data-date="2026-12-22"] .number'); await see(browser, 'vv-delivery-question .choices'); },
    board: 'EntregasEstados', cell: 'Mover también lo que viene detrás', within: '.vv-side', least: 6,
    must: ['Mover solo esta', 'Las otras se quedan en el 19 y el 20', 'Mover las tres'],
    measure: ({ all, words }) => {
      const rings = all('.vv-ar-r > i');
      const [chosen, other] = rings.map((ring) => getComputedStyle(ring));
      return {
        answers: rings.length, chosen: `${chosen.width} ${chosen.borderTopWidth} ${chosen.borderTopColor}`, other: `${other.width} ${other.borderTopWidth} ${other.borderTopColor}`,
        'beside a ring': words('Mover solo esta').left - rings[0].getBoundingClientRect().right,
        'from one answer to the other': words('Mover las tres').top - words('Mover solo esta').top,
        'over the answers': words('Mover solo esta').top - words('Detrás van').bottom,
        'under the answers': words('Cancelar').top - words('Con los mismos días entre ellas').bottom,
      };
    },
  },
  {
    go: async ({ browser }) => { await pressIn(browser, 'vv-delivery-question', 'Cancelar'); await dragOver(browser, '2026-12-19', '2026-12-20'); },
    board: 'EntregasEstados', cell: 'Arrastrar a otro día', within: 'vv-calendar', least: 0,
    measure: ({ all, one }) => {
      const [held, day, carried, entry] = ['.eg-i[style*="opacity"], [data-dragged]', '.eg-d[data-mueve], [data-moving]', '[style*="rotate"], .carried', '[style*="rotate"] > .eg-i, .carried > .entry'].map((selector) => getComputedStyle(one(selector)));
      return {
        'the part in its day': held.opacity, 'days it is over': all('.eg-d[data-mueve], [data-moving]').length, 'the day under it': `${day.borderTopStyle} ${day.borderTopColor} ${day.backgroundColor}`,
        'what is carried': `${carried.transform} ${carried.boxShadow} ${carried.borderRadius} ${carried.backgroundColor}`, 'its ring': entry.boxShadow,
      };
    },
  },
  {
    go: async ({ browser }) => {
      await browser.execute(() => document.querySelector('vv-calendar > .carry').remove());
      await press(browser, 'vv-side ki-icon-button');
      await pressIn(browser, 'vv-calendar .modes', 'Lista');
      await see(browser, 'vv-calendar .list');
    },
    board: 'Entregas', state: { v: 'lista', sel: null }, within: 'vv-calendar .page', drawnWithin: 'main', least: 2,
    measure: ({ all, box }) => {
      const [first, second] = all('button').filter((button) => button.children.length === 4);
      const [row, next] = [first.getBoundingClientRect(), second.getBoundingClientRect()];
      const pieces = [...first.children];
      const [day, name, about, state] = pieces.map((piece) => piece.getBoundingClientRect().left - row.left);
      return {
        'under the head': row.top - box('h1').bottom, 'a row': row.height, 'to the next': next.top - row.top, line: getComputedStyle(second).borderTopColor,
        'to its day': day, 'to its name': name, 'to what it is about': about, 'to where it stands': state,
        look: pieces.map(getComputedStyle).map((css) => `${css.fontFamily.split(',')[0]} ${css.fontSize} ${css.fontWeight} ${css.color}`).join(' | '),
      };
    },
  },
]);

/** A day with more than three, a part she touched after approving it and two that wait for a day. */
function crowdedSpace() {
  const space = monthSpace();
  const folder = path.join(space, WORK, 'branches/ep3-harvest-festival/ch-05-iris');
  for (const order of [6, 7, 8]) {
    const fields = order === 6 ? 'x-vivarium-reopened: "2026-12-10"\n' : '';
    writeFileSync(path.join(folder, `part-${order}.md`), `---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: ${order}\nx-vivarium-planned: "2026-12-20"\n${fields}---\n\nUna parte más.\n`);
  }
  for (const order of [9, 10]) writeFileSync(path.join(folder, `part-${order}.md`), `---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: ${order}\n---\n\nUna parte más.\n`);
  return space;
}

boards('notebook-10 · Entregas, a day with many, the parts with no day and a month with nothing', inSpace(crowdedSpace), [
  {
    go: ({ browser }) => openMonth(browser), board: 'EntregasEstados', cell: 'Un día con muchas', within: '[data-date="2026-12-20"]', least: 1,
    measure: ({ all, words }) => {
      const [last, count] = [all('.eg-i, .entry').at(-1).getBoundingClientRect(), words('y 2 más')];
      return { 'from the edge of the entries to the count': count.left - last.left, 'under them': count.top - last.bottom };
    },
  },
  { board: 'Entregas', state: { sel: null }, within: 'vv-calendar .vv-side', drawnWithin: 'main .vv-side', least: 4, measure: undatedRows('Sin fecha') },
  {
    go: async ({ browser }) => { await press(browser, '[data-date="2026-12-22"] .number'); await see(browser, 'vv-side'); }, board: 'Entregas', state: { sel: null, dia: 22 },
    within: 'vv-calendar .vv-side', drawnWithin: 'main .vv-side', least: 4, must: ['Poner aquí'], measure: undatedRows('Poner aquí'),
  },
  {
    go: async ({ browser }) => { await press(browser, 'vv-side ki-icon-button'); await choose(browser, '2026-12-20'); await press(browser, '.entry', 'Capítulo 5 (VI)'); },
    board: 'EntregasEstados', cell: 'Aprobada, pero la has tocado', within: '.vv-side', least: 3, must: ['Ver qué cambió', 'Aprobar otra vez'],
    measure: ({ words }) => ({
      'under what it says': words('Ver qué cambió').top - words('La cambiaste después de aprobarla').bottom,
      'from the edge of what it says': words('Ver qué cambió').left - words('La cambiaste después de aprobarla').left,
      'between the two': words('Aprobar otra vez').left - words('Ver qué cambió').right,
      'one beside the other': words('Aprobar otra vez').top - words('Ver qué cambió').top,
    }),
  },
  { go: async ({ browser }) => { await press(browser, '.months ki-icon-button[aria-label], .months ki-icon-button:nth-of-type(2)'); await see(browser, 'vv-calendar .free'); }, board: 'EntregasEstados', cell: 'Nada previsto', within: 'vv-calendar .free', least: 1, measure: quietBlock },
]);

const allOut = () => {
  const space = makeStateSpace({ part1: { status: 'stable', published: '2026-12-05' }, part2: { status: 'stable', published: '2026-12-09' } });
  writeFileSync(path.join(space, WORK, 'outline.md'), '---\ntype: Outline\n---\n\nDos partes.\n');
  return space;
};
boards('notebook-10 · Entregas with nothing left to date', inSpace(allOut), [
  { go: async ({ browser }) => { await openView(browser, 'Calendario'); await see(browser, 'vv-delivery-aside'); }, board: 'EntregasEstados', cell: 'Todo publicado', within: '.vv-side', least: 3, measure: quietBlock },
  {
    board: 'EntregasEstados', cell: 'Todo publicado', within: '.vv-side', least: 3,
    measure: ({ one, words }) => ({ 'over «Ir a la Escaleta»': words('Ir a la Escaleta').top - one('b').nextElementSibling.getBoundingClientRect().bottom }),
  },
]);
