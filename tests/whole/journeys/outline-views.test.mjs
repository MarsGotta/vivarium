// gdd:outline-view-1 outline-view-2 outline-view-3 outline-view-4 outline-view-5 outline-view-6 outline-view-7 outline-view-8 outline-view-9 outline-view-10 outline-view-11
// The Escaleta as a view (P19, DocEscaleta, DocEscaletaTablero and DocEscaletaEspecies): the Recorrido draws the work's
// stations with what stands under each, the Tablero a column per station whose parts move through the tree's own move after
// Vivarium says whether the move breaks the story's chronology, and the kit (or the author, in Ajustes) names the outline.
// Each test prepares Tidewater with the fixture "fixtures/outline-views" (invented text), starts the debug build on
// 19 December 2026 and reads what the author sees and what is on disk.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { commitAt, launchAt } from '../support/resume.mjs';
import { goToSection } from '../support/settings.mjs';
import { typeIn } from '../support/new-tree.mjs';
import { bytes, listFolder, removeSpace, snapshotDiff, splitBranch } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, openView, page } from '../support/ui.mjs';
import { text } from '../support/space.mjs';
import { DATED, EP4, NOW, OUTLINE, RESUMED, WORK, authorFiles, inOutline, openOutline, poemsSpace, serialSpace } from '../support/outline-views.mjs';

const BRANCHES = `${WORK}/branches/`;
const id = (file) => file.slice(BRANCHES.length - 'branches/'.length);

/** Runs `run` with the app on the serial, whatever the outcome. */
async function withOutline(run, space = serialSpace()) {
  const app = await launchAt(space, NOW);
  try {
    await run(app.browser, space);
  } finally {
    await app.close();
    removeSpace(space);
  }
}

const recorrido = (browser, ok, message) => eventually(() => inOutline(browser, 'recorrido'), (view) => view !== null && ok(view), { message });
const board = (browser, ok, message) => eventually(() => inOutline(browser, 'board'), (view) => view !== null && ok(view), { message });

async function openBoard(browser) {
  await inOutline(browser, 'press', 'Mover partes en el Tablero');
  return board(browser, (view) => view.columns.length === 4, 'the Tablero with its four columns');
}

test('outline-view-1 · the Recorrido shows the stations, «Estás aquí», the chapters by point of view and the parts by state, writing nothing', async () => {
  await withOutline(async (browser, space) => {
    const before = authorFiles(space);
    const view = await openOutline(browser);
    assert.equal(view.title, 'Escaleta');
    assert.equal(view.premise, 'Tidewater cuenta cómo Nora recupera Las cartas mientras el pueblo prepara La subasta.');
    // DocEscaleta, redrawn on 25 December, writes the names of the sentence with no mark.
    assert.deepEqual(view.mentions, [], 'outline-view-1: a name of the sentence is marked');
    // E74, DocEscaleta: the head keeps what is published; the eyebrow and the three counts are gone.
    assert.equal(view.published, 'Publicado 8 de 13 partes');
    assert.equal(view.stopsLabel, 'Episodios por fecha de la historia');
    assert.deepEqual(view.stations.map((station) => [station.name, station.day, station.state, station.here]), [
      ['Primera marea', '3 oct', 'pub', false],
      ['El pregón', '6 oct', 'pub', false],
      ['La fiesta', '11 oct', 'bor', true],
      ['El temporal', '20 oct', 'no', false],
    ], 'outline-view-1: the stations, left to right by the story\'s date, with «Estás aquí» on the one being written');
    assert.deepEqual(view.groups.cells, [
      [['1 · N', '1'], ['2 · I', '2']],
      [['3 · N', '1'], ['4 · I', '2']],
      [['5 · I', '2'], ['6 · N', '1']],
      [['7 · I', '2']],
    ], 'outline-view-1: the chapters in the tone of who tells them');
    assert.deepEqual(view.eves.cells, ['Marta', 'Tomás', 'sin decidir', ''], 'outline-view-1: who tells each eve');
    assert.equal(view.units.label, 'Partes');
    assert.deepEqual(view.units.cells.map((cell) => cell.map(([, state]) => state)), [
      ['pub', 'pub', 'pub', 'pub'],
      ['pub', 'pub', 'pub'],
      ['no', 'pub', 'bor', 'bor', 'no'],
      ['no'],
    ], 'outline-view-1: the parts by state, by shape');
    assert.deepEqual(view.units.cells[2].map(([title]) => title.split(' · ')[0]), ['Víspera', '5 (I)', '5 (II)', '5 (III)', '6 (I)']);
    assert.equal(view.open, 'Episodio 3 · La fiesta 11 oct · 5 partes');
    const current = view.strip.find((card) => card.current);
    assert.deepEqual([current?.title, current?.pov, current?.line, current?.foot], ['5 (II)', 'Iris', 'Nora e Iris caminan por el muelle.', 'Borrador']);
    assert.ok(view.notes.some((note) => note.startsWith('Una nota que la vista no reconoce')), 'outline-view-1: what the view does not draw stays under «Sin clasificar»');
    await sleep(800);
    assert.equal(snapshotDiff(before, authorFiles(space)), '', 'outline-view-1: drawing the Recorrido changed a file');
  });
});

test('outline-view-2 · the author picks which threads the Recorrido draws, and a key says what is kept for the end', async () => {
  await withOutline(async (browser) => {
    const view = await openOutline(browser);
    // E74, DocEscaleta: each thread has a chip that hides it and shows it again; the menu is gone.
    assert.deepEqual(view.chips.filter(([, on]) => on === 'true').map(([name]) => name), ['Nora', 'Las cartas', 'La subasta', 'Iris']);
    assert.deepEqual(view.lines.map((line) => line.name), ['Nora', 'Las cartas', 'La subasta', 'Iris']);
    assert.deepEqual(view.lines.find((line) => line.name === 'Iris').marks, ['2', '2', '2', 'key'], 'outline-view-2: Iris all along, with the key at the end');
    assert.deepEqual(view.lines.find((line) => line.name === 'La subasta').marks, ['', '2', '2', '']);
    await inOutline(browser, 'pickLine', 'Marta');
    await inOutline(browser, 'pickLine', 'Nora');
    const picked = await recorrido(browser, (now) => now.lines.some((line) => line.name === 'Marta'), 'outline-view-2: Marta drawn');
    assert.deepEqual(picked.lines.map((line) => line.name), ['Las cartas', 'La subasta', 'Iris', 'Marta']);
    assert.equal(picked.chips.find(([name]) => name === 'Nora')[1], 'false');
  });
});

test('outline-view-3 · a station opens its parts below the Recorrido, and its reading rules fold', async () => {
  await withOutline(async (browser) => {
    await openOutline(browser);
    await inOutline(browser, 'station', 'branches/ep2-the-crier/branch.md');
    const view = await recorrido(browser, (now) => now.open?.startsWith('Episodio 2'), 'outline-view-3: episode 2 open below');
    assert.equal(view.open, 'Episodio 2 · El pregón 6 oct · 3 partes');
    assert.deepEqual(view.strip.map((card) => [card.title, card.pov, card.line, card.foot]), [
      ['Víspera', 'Tomás', 'Tomás lee el pregón de La subasta en la plaza.', 'Publicada'],
      ['3 (I)', 'Nora', 'Nora oye hablar de La subasta.', 'Publicada'],
      ['4 (I)', 'Iris', 'Iris esconde Las cartas en el faro.', 'Publicada'],
    ]);
    assert.equal(view.rulesButton, 'Cómo leerla · 3 reglas');
    assert.deepEqual(view.rules, []);
    await inOutline(browser, 'press', 'Cómo leerla');
    const unfolded = await recorrido(browser, (now) => now.rules.length === 3, 'outline-view-3: the three rules');
    assert.ok(unfolded.rules[0].startsWith('El centro son Nora e Iris. Cada capítulo'), unfolded.rules[0]);
  });
});

test('outline-view-4 · the Tablero shows a column per station, its cards with who tells them, and hides the published on request', async () => {
  await withOutline(async (browser) => {
    await openOutline(browser);
    const view = await openBoard(browser);
    // E74, DocEscaletaTablero: «Tablero» heads it, «Color por» is gone and a card says who narrates it.
    assert.equal(view.title, 'Tablero');
    assert.equal(view.hint, 'Arrastra para cambiar de sitio lo que no has publicado. Pulsa una tarjeta para editarla.');
    assert.deepEqual(view.columns.map((column) => column.head), [
      '1 Primera marea 4 partes',
      '2 El pregón 3 partes',
      '3 La fiesta 5 partes',
      '4 El temporal 1 parte',
    ]);
    assert.ok(view.columns.every((column) => column.add === 'Añadir parte'));
    // DocEscaletaTablero, redrawn on 25 December: a card's name says who tells it, with no caption over it and no initials under it.
    assert.ok(view.columns.every((column) => column.caps.length === 0), 'outline-view-4: a caption repeats what the cards say');
    assert.deepEqual(view.columns[0].cards.map((card) => [card.title, card.line, card.tone]), [
      ['Víspera · Marta', 'Marta barre el muelle y ve llegar a Nora.', '3'],
      ['1 (I) · Nora', 'Nora vuelve al puerto sin Las cartas.', '1'],
      ['1 (II) · Nora', 'Nadie sale a recibirla.', '1'],
      ['2 (I) · Iris', 'Iris la ve llegar desde el faro.', '2'],
    ]);
    assert.equal(view.columns[2].cards[0].line, 'Sin resumen todavía.');
    assert.deepEqual(view.columns[2].cards.map((card) => card.draggable), ['true', 'false', 'true', 'true', 'true'], 'outline-view-4: a published part does not move');
    await inOutline(browser, 'press', 'Ocultar publicadas');
    // P19 (v1-spec.md): «"Hide published" leaves only what is missing».
    const hidden = await board(browser, (now) => now.columns.length === 2, 'outline-view-4: the published episodes hidden');
    assert.deepEqual(hidden.columns.map((column) => column.head), ['3 La fiesta 5 partes', '4 El temporal 1 parte']);
    assert.deepEqual(hidden.columns[0].cards.map((card) => card.title.split(' · ')[0]), ['Víspera', '5 (II)', '5 (III)', '6 (I)']);
  });
});

const front = (space, file, key) => readFileSync(path.join(space, file), 'utf8').match(new RegExp(`^${key}: (.*)$`, 'm'))?.[1] ?? null;

test('a card of the Tablero and a part of the strip are named groups, so a screen reader says which one has the keyboard', async () => {
  await withOutline(async (browser) => {
    const named = (selector) => browser.execute((target) => [...document.querySelectorAll(target)]
      .filter((el) => el.tabIndex === 0).map((el) => [el.getAttribute('role'), el.getAttribute('aria-label')?.trim() === el.querySelector('h3, b')?.textContent.trim()]), selector);
    await openOutline(browser);
    const strip = await eventually(() => named('.de-part'), (found) => found.length > 0, { message: 'the parts of the strip' });
    assert.ok(strip.every(([role, same]) => role === 'group' && same), JSON.stringify(strip));
    await inOutline(browser, 'press', 'Mover partes en el Tablero');
    const cards = await eventually(() => named('.dt-card'), (found) => found.length > 0, { message: 'the cards of the Tablero' });
    assert.ok(cards.every(([role, same]) => role === 'group' && same), JSON.stringify(cards));
  });
});

test('outline-view-5 · a drag that keeps the chronology moves the part at once', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    await openBoard(browser);
    await inOutline(browser, 'drag', id(DATED), id(RESUMED), 'before');
    await eventually(() => Number(front(space, DATED, 'x-vivarium-order')) < Number(front(space, RESUMED, 'x-vivarium-order')), Boolean,
      { timeout: 10_000, message: 'outline-view-5: part (III) before part (II) on disk' });
    const view = await board(browser, (now) => now.columns[2].cards[2]?.id === id(DATED), 'outline-view-5: the card moved on the Tablero');
    assert.equal(view.asking, null, 'outline-view-5: a move that keeps the chronology asks nothing');
  });
});

test('outline-view-6 · E74 a drag that breaks the order of the days moves at once and asks once; «Deshacer» puts back the bytes and «Listo» keeps the jump back', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    await openBoard(browser);
    const before = authorFiles(space);
    const episode4 = `${id(EP4)}/branch.md`;
    await inOutline(browser, 'drag', id(DATED), episode4);
    // EscaletaEstados, «Rompe el orden de los días»: it asks on dropping and never stops the move.
    const asked = await board(browser, (now) => now.asking !== null, 'outline-view-6: the question about the date');
    assert.match(asked.asking, /ocurre el 12 de octubre/);
    assert.match(asked.asking, /Cambiar también su fecha.*Es un salto atrás/);
    assert.equal(existsSync(path.join(space, DATED)), false, 'outline-view-6: the part had already moved');
    await inOutline(browser, 'answer', 'undo');
    await eventually(() => snapshotDiff(before, authorFiles(space)), (diff) => diff === '', { timeout: 10_000, message: 'outline-view-6: «Deshacer» puts back the bytes' });
    await board(browser, (now) => now.asking === null && now.columns[2].cards.length === 5, 'outline-view-6: the board as it was');
    await inOutline(browser, 'drag', id(DATED), episode4);
    await board(browser, (now) => now.asking !== null, 'outline-view-6: the question again');
    await inOutline(browser, 'answer', 'confirm');
    const moved = await board(browser, (now) => now.asking === null && now.columns[3].cards.length === 2, 'outline-view-6: the part in the last column');
    assert.equal(moved.failed, null);
    await eventually(() => readFileSync(path.join(space, OUTLINE), 'utf8'), Boolean, { message: 'outline-view-6: the outline is there' });
    assert.equal(existsSync(path.join(space, DATED)), false, 'outline-view-6: the part left chapter 5');
  });
});

test('outline-view-6 · a card let go on the name of a chapter with nothing in it, which stands only while one is dragged, goes into it', async () => {
  const space = serialSpace();
  const chapter = `${EP4}/ch-07-iris`;
  rmSync(path.join(space, chapter, 'part-1.md'));
  commitAt(space, 'El capítulo por escribir', new Date(2026, 11, 18, 21, 0, 0));
  await withOutline(async (browser) => {
    await openOutline(browser);
    assert.deepEqual((await openBoard(browser)).columns[3].caps, [], 'no name stands while nothing is dragged');
    const words = splitBranch(bytes(space, DATED)).body;
    await inOutline(browser, 'drag', id(DATED), `${id(chapter)}/branch.md`);
    await board(browser, (now) => now.asking !== null, 'outline-view-6: the question about the date');
    // «Listo» with what is chosen beforehand: the part takes the day of where it went, and keeps every other word.
    await inOutline(browser, 'answer', 'confirm');
    await board(browser, (now) => now.asking === null && now.columns[3].cards.length === 1, 'outline-view-6: the part in the chapter');
    const dated = words.replace('domingo 12 de octubre', 'lunes 20 de octubre');
    const landed = () => listFolder(space, chapter).filter((name) => name !== 'branch.md').map((name) => splitBranch(bytes(space, `${chapter}/${name}`)).body);
    await eventually(landed, (bodies) => bodies.length === 1 && bodies[0] === dated, { message: 'outline-view-6: the part and its words in the chapter' });
    assert.equal(existsSync(path.join(space, DATED)), false, 'outline-view-6: the part left chapter 5');
  }, space);
});

test('outline-view-7 · ⌥↓ on a part\'s card moves it as in the navigator, with no question when it keeps the chronology', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    await openBoard(browser);
    await inOutline(browser, 'altArrow', id(RESUMED), 'ArrowDown');
    await eventually(() => Number(front(space, RESUMED, 'x-vivarium-order')) > Number(front(space, DATED, 'x-vivarium-order')), Boolean,
      { timeout: 10_000, message: 'outline-view-7: part (II) after part (III) on disk' });
    assert.equal((await inOutline(browser, 'board')).asking, null);
  });
});

test('outline-view-8 · a book of poems shows its «Índice» with its own lines and no point of view', async () => {
  await withOutline(async (browser) => {
    const view = await openOutline(browser, { work: 'Casa de sal', name: 'Índice' });
    assert.equal(view.title, 'Índice');
    assert.equal(view.stopsLabel, 'Colecciones en orden de lectura');
    assert.ok(view.legend.startsWith('terminado en revisión por escribir'), view.legend);
    assert.equal(view.groups, null, 'outline-view-8: no chapters');
    assert.equal(view.eves, null, 'outline-view-8: no eves');
    assert.deepEqual(view.stations.map((station) => [station.name, station.state]), [['Las cajas', 'pub'], ['El hielo', 'bor']]);
    assert.deepEqual(view.lines.map((line) => [line.name, line.marks]), [['La ventana', ['2', '']], ['El frío', ['', '2']]]);
    assert.equal(view.units.label, 'Poemas');
    assert.ok(view.strip.length > 0 && view.strip.every((poem) => poem.pov === null), 'outline-view-8: a poem says who tells it');
  }, poemsSpace());
});

/** The book of poems turned into short texts whose author renamed a level, which gives the work a `species.md` of its own. */
function shortTextsSpace() {
  const space = poemsSpace();
  const work = path.join(space, 'casa-de-sal');
  const rewrite = (file, from, to) => writeFileSync(path.join(work, file), readFileSync(path.join(work, file), 'utf8').replace(from, to));
  rewrite('index.md', 'x-vivarium-kit: poetry', 'x-vivarium-kit: short-prose');
  for (const file of ['branches/cajas/branch.md', 'branches/hielo/branch.md']) rewrite(file, 'level: coleccion', 'level: seccion');
  for (const file of ['cajas/primero', 'cajas/segundo', 'hielo/tercero', 'hielo/cuarto']) rewrite(`branches/${file}.md`, 'level: poema', 'level: texto');
  const level = (id, singular, plural, gender) => `{ id: ${id}, singular: ${singular}, plural: ${plural}, gender: ${gender}, numbered: true }`;
  writeFileSync(path.join(work, 'species.md'), `---\ntype: Species\ntitle: Texto breve\nx-vivarium-species: short-prose\nx-vivarium-levels: [${level('seccion', 'Sección', 'Secciones', 'feminine')}, ${level('texto', 'Relato', 'Relatos', 'masculine')}]\n---\n`);
  commitAt(space, 'Relatos', new Date(2026, 11, 18, 21, 0, 0));
  return space;
}

/** Opens the first card of the Tablero and says whether it offers who tells it. */
async function offersTeller(browser) {
  await openOutline(browser, { work: 'Casa de sal', name: 'Índice' });
  // A work of poems or of short texts goes to its Tablero from the title bar, as any other.
  await eventually(() => browser.execute(() => {
    const board = [...document.querySelectorAll('vv-view-toggle ki-segment')].find((one) => one.textContent.trim() === 'Tablero');
    board?.shadowRoot.querySelector('button').click();
    return Boolean(board);
  }), Boolean, { message: 'the way to the Tablero' });
  await eventually(() => browser.execute(() => {
    document.querySelector('.dt-card')?.click();
    return Boolean(document.querySelector('.dt-card[data-ed]'));
  }), Boolean, { message: 'the card open' });
  return browser.execute(() => Boolean(document.querySelector('.dt-card[data-ed] vv-outline-tellers')));
}

test('outline-view-8 · the open card of a short text with its own species offers who tells it, and that of a poem does not', async () => {
  await withOutline(async (browser) => assert.equal(await offersTeller(browser), true), shortTextsSpace());
  await withOutline(async (browser) => assert.equal(await offersTeller(browser), false), poemsSpace());
});

/** The serial with its «Dónde estamos», which links to the outline by its name. */
function withWhereWeAre() {
  const space = serialSpace();
  writeFileSync(path.join(space, WORK, 'where-we-are.md'), '---\ntype: State\n---\n\nNora sigue en el muelle.\n');
  commitAt(space, 'Dónde estamos', new Date(2026, 11, 18, 21, 0, 0));
  return space;
}

test('outline-view-9 · the rename in Ajustes de la obra is kept in the work\'s settings and shows everywhere', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    await chooseFromSpaceMenu(browser, 'Ajustes');
    await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'), { message: 'the Settings window' });
    await browser.switchToWindow('settings');
    await eventually(() => browser.execute(() => [...document.querySelectorAll('nav button')].some((button) => button.textContent.trim() === 'Tipos')),
      Boolean, { message: 'outline-view-9: the sections of Ajustes' });
    await goToSection(browser, 'Tipos', 'Cómo se llama en esta obra');
    await typeIn(browser, 'vv-outline-name-setting ki-input', 'Mapa de mareas');
    await eventually(() => browser.execute(() => {
      const button = document.querySelector('vv-outline-name-setting ki-button');
      if (!button || button.disabled) return false;
      button.click();
      return true;
    }), Boolean, { message: 'outline-view-9: «Guardar el nombre»' });
    // E152 (P28): what a tree is told is kept in its `species.md` from then on.
    const settings = path.join(space, WORK, 'species.md');
    await eventually(() => existsSync(settings) && readFileSync(settings, 'utf8').includes('Mapa de mareas'), Boolean, { timeout: 10_000, message: 'outline-view-9: the name in the work\'s settings' });
    await browser.switchToWindow('main');
    const view = await recorrido(browser, (now) => now.title === 'Mapa de mareas', 'outline-view-9: the Recorrido\'s title');
    assert.equal(await inOutline(browser, 'navigatorOutline'), 'Mapa de mareas', 'outline-view-9: the lateral');
    const crumbs = await browser.execute(() => document.querySelector('vv-title-bar, header')?.innerText ?? '');
    assert.match(crumbs, /Mapa de mareas/, 'outline-view-9: the title bar');
    await openView(browser, 'Dónde estamos');
    const link = await eventually(() => browser.execute(() => document.querySelector('[data-action="outline"]')?.textContent.trim() ?? null), Boolean, { message: 'outline-view-9: Dónde estamos\'s link to the outline' });
    assert.equal(link, 'Abrir «Mapa de mareas»', 'outline-view-9: Dónde estamos');
  }, withWhereWeAre());
});

test('outline-view-10 · E74 a press on a summary edits it where it is: ↵ saves only its line, Esc leaves it, and a double click opens the part', async () => {
  await withOutline(async (browser, space) => {
    await openOutline(browser);
    const original = await text(space, OUTLINE);
    // EscaletaEstados, «Escribir un resumen en su sitio»: one press, ↵ ends, Esc leaves it as it was.
    await inOutline(browser, 'press', 'Editar el resumen de 5 (II)');
    await browser.keys([' ', 'N', 'o']);
    await browser.keys('Escape');
    await sleep(800);
    assert.equal(await text(space, OUTLINE), original, 'outline-view-10: Esc wrote');
    await inOutline(browser, 'press', 'Editar el resumen de 5 (II)');
    await browser.keys([...' Llueve.']);
    await browser.keys('Enter');
    const saved = await eventually(() => text(space, OUTLINE), (source) => source.includes('Llueve.'), { timeout: 8000, message: 'outline-view-10: the summary saved' });
    assert.equal(saved, original.replace('**5 (II).** Nora e Iris caminan por el muelle.', '**5 (II).** Nora e Iris caminan por el muelle. Llueve.'), 'outline-view-10: anything but that line changed');
    const eve = `${id(DATED).replace(/ch-05-iris\/part-3\.md$/, '')}eve-feast.md`;
    // A press while the save is still landing is let go, as anywhere the editor is busy, so it is pressed until the part opens.
    await eventually(async () => {
      await inOutline(browser, 'dblclick', eve).catch(() => undefined);
      return page(browser, 'editor');
    }, (editor) => editor.exists && editor.title === 'Víspera', { interval: 500, message: 'outline-view-10: the eve opens in the editor' });
  });
});

test('outline-view-11 · a reading rule that names a turning point of a thread at a part keys that thread at its station, said as written', async () => {
  const space = serialSpace();
  const file = path.join(space, OUTLINE);
  writeFileSync(file, readFileSync(file, 'utf8').replace('- **La subasta marca el reloj.**', '- **La subasta.** Punto de giro en 3 (I): nadie puja ya.\n- **La subasta marca el reloj.**'));
  commitAt(space, 'Un giro en la escaleta', new Date(2026, 11, 18, 21, 0, 0));
  await withOutline(async (browser) => {
    const view = await openOutline(browser);
    assert.deepEqual(view.lines.find((line) => line.name === 'La subasta').marks, ['', 'key', '2', ''], 'outline-view-11: the key at the station of part 3 (I)');
    assert.deepEqual(view.lines.find((line) => line.name === 'Iris').marks, ['2', '2', '2', 'key'], 'outline-view-11: what is kept for the end keeps its key');
    // E74, «Al pasar por un momento clave»: pointing at the key says the thread and the station, what happens and «Momento clave».
    const tips = [];
    for (const at of [0, 1]) {
      await browser.execute((index) => document.querySelectorAll('.de-at .de-key')[index].parentElement.dispatchEvent(new PointerEvent('pointerenter', { pointerType: 'mouse' })), at);
      tips.push(await eventually(() => browser.execute(() => document.querySelector('.vv-tip-card')?.innerText ?? null), Boolean, { message: `outline-view-11: the card of key ${at}` }));
      await browser.execute((index) => document.querySelectorAll('.de-at .de-key')[index].parentElement.dispatchEvent(new PointerEvent('pointerleave')), at);
    }
    const said = tips.join('\n');
    assert.match(said, /Punto de giro en 3 \(I\): nadie puja ya/, 'outline-view-11: the turning point is said as written, not as kept for the end');
    assert.match(said, /Se guarda para el final: Que Iris lea Las cartas\./);
    assert.match(said, /Momento clave/);
  }, space);
});
