// gdd:docview-1 — The Semilla opens in its Vista, as DocSemilla draws it: its season, title and premise, its question, the two
// people, its decisions as cards (decided, kept for the end, proposed) and «Sin clasificar»; no reading time, no «Punto de vista», no
// Preparar card, and the panel closed (P5, P19).
// gdd:docview-2 — «Texto» shows the editor with the document's text and no Markdown symbols; the choice is kept for that
// document while the app runs, and another document still opens in its Vista.
// gdd:docview-3 — A double click on a card opens its paragraph in place; Escape, or a click outside, saves it, and the file
// holds exactly the new paragraph with every other byte as it was.
// gdd:docview-4 — «Decidir» rewrites only that paragraph's marker; «Descartar» asks first with the paragraph's exact text and
// then takes only that paragraph out of the file.
// gdd:docview-5 — A paragraph the Vista does not recognise stays as the author wrote it, under «Sin clasificar».
// gdd:docview-7 — The Guía de práctica opens from the space menu in its Vista, its text out of sight until «Texto».
//
// gdd:docview-8 — A decision whose marker says no day shows the day the marker first appeared in the file's versions («3 oct,
// del historial»).
// gdd:docview-9 — A paragraph among the two people that opens «En la temporada 1» is the sign between them; the people chip
// opens the first of the people; and the line about decisions that change stands at the foot.
//
// Each test prepares a work whose Semilla is written in the shapes the Vista recognises (invented text), starts the debug
// build on 19 December 2026, opens the Semilla from the lateral and reads the Vista and the file.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { removeSpace, text } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, openWork, page, type } from '../support/ui.mjs';
import { commitAt, launchAt } from '../support/resume.mjs';
import { DECISION, NOTE, PROPOSAL, PROPOSAL_DECIDED, SEED, ZEED_FILE, inView, seededSpace } from '../support/document-views.mjs';

const NOW = new Date(2026, 11, 19, 10, 0, 0);

/** Opens a document of the work from Raíces, as the author does, and waits for its Vista or its text. */
async function openDocument(browser, name) {
  await sleep(200);
  await page(browser, 'click', name, 'navigator');
}

const vistaOf = (browser, message, ok = (view) => view.view === 'vv-doc-zeed-view' && view.cards.length > 0) =>
  eventually(() => inView(browser, 'read'), ok, { message });

const fileHolds = (space, wanted, message) => eventually(() => text(space, ZEED_FILE), (source) => source === wanted, { timeout: 8000, message });

test('docview-1 · the Semilla opens in its Vista with its season, title, question, people and decision cards, and none of a part\'s chips', async () => {
  const space = seededSpace();
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await openDocument(browser, 'Semilla');
    const view = await vistaOf(browser, 'docview-1: the Semilla in its Vista');
    assert.deepEqual(view.toggle, { Vista: true, Texto: false }, 'docview-1: «Vista · Texto» does not start on Vista');
    assert.equal(view.proseShown, false, 'docview-1: the editor shows under the Vista');
    assert.ok(view.bar.startsWith('La obra · Semilla') && view.bar.includes('Actualizada el 3 oct'), `docview-1: the line on top reads "${view.bar}"`);
    assert.equal(view.season, 'Temporada 1');
    assert.equal(view.title, 'Mareas de tinta');
    assert.equal(view.premise, 'Nora guarda unas cartas que nadie debería leer, e Iris Calloway quiere leerlas y no se atreve.');
    assert.deepEqual(view.mentions, ['Nora', 'cartas', 'Iris Calloway'], 'docview-1: the premise does not draw its roots (two people and a secret) as mentions');
    assert.equal(view.question, '¿Leerá Iris Calloway las cartas?');
    assert.equal(view.answered, 'Se contesta en el episodio 9 · La última marea.');
    assert.deepEqual(view.people.map((person) => person.terms), [['Quiere', 'Le cuesta'], ['Quiere', 'Teme']]);
    assert.deepEqual(view.people.map((person) => person.says[0]), ['Que nadie lea las cartas.', 'Leerlas antes de que se pierdan.']);
    assert.deepEqual(
      view.cards.map((card) => [card.kind, card.title, card.foot]),
      [
        ['decided', 'Solo lo que dicen las cartas', 'Decidido · 3 oct, del historial'],
        ['decided', 'El faro marca el reloj', 'Decidido · 3 oct'],
        ['end', 'Se guarda para el final', 'Decidido · la IA no lo adelanta'],
        ['decided', 'La duda de Iris', 'Decidido · 9 oct'],
        ['proposed', 'Iris Calloway, más cerca del faro', 'Propuesta de la IA Descartar Decidir'],
      ],
    );
    assert.equal(view.cards[2].body, 'Que Iris Calloway queme las cartas delante de Nora.');
    assert.ok(view.sections.includes('Lo que has decidido 4 decididas · 1 propuesta'), `docview-1: the sections read ${JSON.stringify(view.sections)}`);
    assert.deepEqual(view.leads, ['Escaleta', 'Tono', '2 personajes']);
    assert.equal(view.swap, '', 'docview-1: a Semilla that says nothing of an earlier season draws no words between the two');
    assert.equal(view.watches, 'Si una decisión cambia, Vivarium busca en la obra lo que la contradice');
    // P5: a document of the work shows no reading time, no point of view and no Preparar card, and the panel opens closed.
    // «Preparar para la vista» (P19) may stand above «Sin clasificar»: the card a part shows is what must not.
    assert.ok(!/min de lectura|Punto de vista/.test(view.mainWords), 'docview-1: the Semilla shows a part\'s reading time or point of view');
    assert.equal(view.prepareCard, false, 'docview-1: the Semilla shows the Preparar card of a part');
    assert.equal(await page(browser, 'regionExists', 'panel'), false, 'docview-1: the panel is open beside the Semilla');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('docview-2 · «Texto» shows the editor with the text and no Markdown, the choice stays with the Semilla, and the Tono still opens in its Vista', async () => {
  const space = seededSpace();
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await openDocument(browser, 'Semilla');
    await vistaOf(browser, 'docview-2: the Semilla in its Vista');
    // From one Vista to another, the text that opens in the editor stays out of sight under the Vista.
    await openDocument(browser, 'Tono');
    await vistaOf(browser, 'docview-2: the Tono in its Vista first', (view) => view.view === 'vv-doc-tone-view');
    await sleep(500);
    assert.equal((await inView(browser, 'read')).proseShown, false, 'docview-2: the Tono\'s text shows under its Vista');
    await openDocument(browser, 'Semilla');
    await vistaOf(browser, 'docview-2: the Semilla in its Vista again');
    await sleep(500);
    assert.equal((await inView(browser, 'read')).proseShown, false, 'docview-2: the Semilla\'s text shows under its Vista');
    await page(browser, 'click', 'Texto', 'titleBar');
    const editor = await eventually(() => page(browser, 'editor'), (shown) => shown.exists && shown.text.includes('Solo lo que dicen las cartas'), { message: 'docview-2: the editor with the Semilla' });
    assert.ok(!editor.text.includes('**') && !editor.text.includes('#'), 'docview-2: the text shows Markdown symbols');
    assert.deepEqual((await inView(browser, 'read')).toggle, { Vista: false, Texto: true });
    await openDocument(browser, 'Tono');
    const tone = await vistaOf(browser, 'docview-2: the Tono in its Vista', (view) => view.view === 'vv-doc-tone-view');
    assert.deepEqual(tone.toggle, { Vista: true, Texto: false }, 'docview-2: the Tono took the Semilla\'s choice');
    await openDocument(browser, 'Semilla');
    await eventually(() => inView(browser, 'read'), (view) => view.proseShown && view.toggle && view.toggle.Texto, { message: 'docview-2: the Semilla back in its text' });
    await page(browser, 'click', 'Vista', 'titleBar');
    await vistaOf(browser, 'docview-2: the Semilla back in its Vista');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// Corrected for v1-spec.md, «Six gestures»: a press opens the paragraph and ↵ ends it; Esc now leaves it as it was.
test('docview-3 · a press edits a decision in place, and ↵ or a press outside saves exactly that paragraph', async () => {
  const space = seededSpace();
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await openDocument(browser, 'Semilla');
    await vistaOf(browser, 'docview-3: the Semilla in its Vista');
    await inView(browser, 'pressCard', 'Solo lo que dicen las cartas');
    await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'docview-3: the paragraph open in place' });
    const open = await inView(browser, 'read');
    assert.equal(open.editing[0], 'Solo lo que dicen las cartas (decidido). Lo demás lo cuenta el farero.', 'docview-3: the paragraph opens with other words, or with its Markdown');
    await inView(browser, 'caretAtEndOfInPlace');
    await type(browser, ' Y nada más.');
    await inView(browser, 'pressInPlace', 'Enter');
    const once = SEED.replace(DECISION, `${DECISION} Y nada más.`);
    await fileHolds(space, once, 'docview-3: zeed.md holding the paragraph edited in place, and nothing else changed');
    await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0 && view.cards[0].body === 'Lo demás lo cuenta el farero. Y nada más.', { message: 'docview-3: the card showing the new text' });

    await inView(browser, 'pressCard', 'La duda de Iris');
    await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'docview-3: the second paragraph open in place' });
    await inView(browser, 'caretAtEndOfInPlace');
    await type(browser, ' Luego no.');
    await inView(browser, 'clickOutside');
    const twice = once.replace('Al principio guarda cada carta que encuentra.', 'Al principio guarda cada carta que encuentra. Luego no.');
    await fileHolds(space, twice, 'docview-3: a press outside saving the second paragraph');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('docview-4 · «Decidir» rewrites only the proposal\'s marker, and «Descartar» asks with the exact text before it takes only that paragraph away', async () => {
  let space = seededSpace();
  let app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await openDocument(browser, 'Semilla');
    await vistaOf(browser, 'docview-4: the Semilla in its Vista');
    await inView(browser, 'pressOnCard', 'Iris Calloway, más cerca del faro', 'Decidir');
    await fileHolds(space, SEED.replace(PROPOSAL, PROPOSAL_DECIDED), 'docview-4: «Decidir» rewriting the marker of the proposal and nothing else');
    const decided = await eventually(() => inView(browser, 'read'), (view) => view.cards.every((card) => card.kind !== 'proposed'), { message: 'docview-4: the proposal drawn as decided' });
    assert.equal(decided.cards.at(-1).foot, 'Decidido · 19 dic');
  } finally {
    await app.close();
    removeSpace(space);
  }
  space = seededSpace();
  app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await openDocument(browser, 'Semilla');
    await vistaOf(browser, 'docview-4: the Semilla in its Vista again');
    await inView(browser, 'pressOnCard', 'Iris Calloway, más cerca del faro', 'Descartar');
    const asking = await eventually(() => inView(browser, 'read'), (view) => view.asking !== null, { message: 'docview-4: the question before discarding' });
    assert.ok(asking.asking.includes('Iris Calloway, más cerca del faro (propuesta). Que sea Iris Calloway quien le lleve a Nora la última carta.'), `docview-4: the question does not show the paragraph's exact text: ${asking.asking}`);
    assert.equal(await text(space, ZEED_FILE), SEED, 'docview-4: the paragraph left the file before the author confirmed');
    await inView(browser, 'pressOnCard', 'Iris Calloway, más cerca del faro', 'Descartar');
    await fileHolds(space, SEED.replace(`${PROPOSAL}\n\n`, ''), 'docview-4: «Descartar» taking only the proposal out of the file');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// Corrected for E62: the ending of the Vista is headed «Sin clasificar».
test('docview-5 · a paragraph the Vista does not recognise stays under «Sin clasificar», as the author wrote it', async () => {
  const space = seededSpace();
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await openDocument(browser, 'Semilla');
    const view = await vistaOf(browser, 'docview-5: the Semilla in its Vista');
    assert.ok(view.sections.some((section) => section.startsWith('Sin clasificar')), 'docview-5: the Vista has no «Sin clasificar»');
    assert.ok(view.notes.includes(NOTE), `docview-5: «Sin clasificar» does not hold the paragraph: ${JSON.stringify(view.notes)}`);
    assert.ok(view.notes.some((note) => note.includes('Hilo') && note.includes('Estado')), 'docview-5: the table is not under «Sin clasificar»');
    assert.ok(!view.cards.some((card) => (card.body ?? '').includes('Aquí queda')), 'docview-5: the paragraph is drawn as a card');
    assert.ok(!view.notes.some((note) => note.includes('**') || note.startsWith('#') || note.includes('| ---')), 'docview-5: «Sin clasificar» shows Markdown symbols');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('docview-7 · the practice guide opens in its Vista from the space menu, its text under «Sin clasificar» and its editor out of sight until «Texto»', async () => {
  const space = seededSpace();
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await chooseFromSpaceMenu(browser, 'Guía de práctica');
    await page(browser, 'click', 'Crear la guía', null);
    const view = await eventually(() => inView(browser, 'read'), (read) => read.view === 'vv-doc-guide-view' && read.notes.length > 0, { message: 'docview-7: the guide in its Vista' });
    assert.deepEqual(view.toggle, { Vista: true, Texto: false });
    assert.ok(view.notes.some((note) => note.startsWith('Ahora')), `docview-7: the guide's text is not under «Sin clasificar»: ${JSON.stringify(view.notes)}`);
    await sleep(500);
    assert.equal((await inView(browser, 'read')).proseShown, false, 'docview-7: the guide\'s text shows in the editor under its Vista');
    await page(browser, 'click', 'Texto', null);
    await eventually(() => inView(browser, 'read'), (read) => read.proseShown && read.view === null, { message: 'docview-7: the guide\'s text after «Texto»' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('docview-8 and docview-9 · a decision with no day says the day of the versions, the sign between the people says how they stood, and the people chip opens the people', async () => {
  const withSign = SEED.replace('**Iris Calloway.** La que pregunta', 'En la temporada 1 era al revés. Iris guardaba y Nora leía.\n\n**Iris Calloway.** La que pregunta');
  const space = seededSpace();
  writeFileSync(path.join(space, ZEED_FILE), withSign);
  commitAt(space, 'El signo entre las dos', new Date(2026, 9, 5, 10, 0, 0));
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await openDocument(browser, 'Semilla');
    const view = await vistaOf(browser, 'docview-8: the Semilla in its Vista');
    assert.equal(view.cards[0].foot, 'Decidido · 3 oct, del historial', 'docview-8: the day of the first version that has the decision decided');
    assert.equal(view.swap, 'En la temporada 1 era al revés', `docview-8: the sign between the two reads "${view.swap}"`);
    assert.ok(!view.notes.some((note) => note.includes('En la temporada 1')), 'docview-8: the sign is a note as well');
    await page(browser, 'click', '2 personajes', 'editor');
    await eventually(() => page(browser, 'editor'), (shown) => shown.exists && !shown.text.includes('Solo lo que dicen las cartas'), { message: 'docview-8: the people chip opens a root' });
    const { view: after } = await eventually(async () => ({ view: await inView(browser, 'read') }), ({ view: now }) => now.view !== 'vv-doc-zeed-view', { message: 'docview-8: the Semilla is left' });
    assert.notEqual(after.view, 'vv-doc-zeed-view');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
