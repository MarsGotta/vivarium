// gdd:where-view-1 where-view-2 where-view-3 where-view-4 where-view-5
// «Dónde estamos» as a view (features/where-we-are-view.feature): each test prepares Tidewater as tests/whole/support/where-we-are.mjs
// describes it, starts the debug build with the clock at Tuesday 15 December 2026 at 10:00, opens Cuaderno › Dónde estamos and
// reads what the author sees.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { at, touch } from '../support/resume.mjs';
import { removeSpace, snapshotDiff } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';
import { CLOSE_NOTE, LOOSE_LINE, TODAY_PART, WORK, authorFiles, inWhere, openWhere, readView, whereSpace } from '../support/where-we-are.mjs';

const inSpace = async (run, decisions = {}) => {
  const space = whereSpace();
  try {
    for (const [name, text] of Object.entries(decisions)) writeFileSync(path.join(space, WORK, 'notebook/decisions', name), text);
    return await inWhere(space, (app) => run(app, space));
  } finally {
    removeSpace(space);
  }
};

const press = (browser, action) => browser.execute((action) => {
  const button = document.querySelector(`vv-where-we-are-view [data-action="${action}"]`);
  if (!button) throw new Error(`no ${action} in the view`);
  button.click();
}, action);

test('where-view-1 · every row of DocDonde shows, computed from the work on the author\'s clock, and nothing is written', () =>
  inSpace(async ({ browser }, space) => {
    const before = authorFiles(space);
    const view = await openWhere(browser);
    assert.equal(view.day, 'Martes 15 de diciembre', 'where-view-1: the day');
    assert.equal(view.last, 'Se actualiza al cerrar cada sesión · la última, lun 14 dic a las 23:40', 'where-view-1: the last close');
    assert.equal(view.next, '5 (I) · Iris', 'where-view-1: «Hoy toca»');
    assert.equal(view.nextLine, 'La cena en el faro se tuerce antes del postre. Lo último que escribiste, ayer a las 23:50.', 'where-view-1: the part\'s line');
    assert.equal(view.words, '1.240 de unas 2.500 palabras', 'where-view-1: the words against the usual length');
    assert.deepEqual(view.actions, ['Seguir escribiendo', 'Preparar la parte'], 'where-view-1: the two actions');
    assert.equal(view.season, 'La temporada episodio 3 de 4', 'where-view-1: «La temporada»');
    assert.deepEqual(view.stops, ['1:pub', '2:pub', '3:bor', '4:no'], 'where-view-1: the episodes by shape');
    assert.equal(view.published, '5 de 8 partes publicadas', 'where-view-1: what is out');
    assert.equal(view.outline, 'Abrir la escaleta', 'where-view-1: «Abrir la escaleta»');
    assert.deepEqual(view.figures, ['Esta semana: 5 partes en 4 días', 'A este ritmo: Bajamar sale el 19 de diciembre'], 'where-view-1: the week\'s figures');
    assert.equal(view.plan, 'Una parte al día hasta el 17', 'where-view-1: the plan');
    assert.equal(view.buffer, 'Sin colchón: vas al día', 'where-view-1: the buffer');
    assert.deepEqual(view.days, ['9:pub', '10:pub', '11:pub', '12:quiet', '13:pub', '14:quiet', '15:hoy', '16:plan', '17:plan'], 'where-view-1: the strip of days');
    assert.equal(view.since, 'Desde el miércoles 9 lo publicado y lo decidido', 'where-view-1: the week\'s heading');
    assert.deepEqual(view.feed, [
      '13 dic pub 2 (II) y 2 (III) · Nora, el mismo día',
      '13 dic close Episodio 2 cerrado · con 2 (III)',
      '12 dic dec Nora no abre las cartas · decidida por La autora',
      '11 dic pub 2 (I) · empieza el episodio 2',
      '10 dic pub 1 (II) · Nora',
      '10 dic close Episodio 1 cerrado · con 1 (II)',
      '9 dic pub 1 (I) · empieza el episodio 1',
    ], 'where-view-1: what came out and was decided, newest first');
    assert.deepEqual(view.pending, [
      'Decisiones por llevar al texto | Una frase de 5 (I) contradice lo que decidiste el 12. | 1',
      'Hilos que se abrieron | Se abrió en 2 (I): La carta sin firmar. | 1',
      'Lo que practicas | Subtexto en el diálogo. Te lo recuerdo al preparar 5 (I). | ',
    ], 'where-view-1: the pending rows');
    assert.equal(view.note, `«${CLOSE_NOTE}» · tu nota al cerrar ayer`, 'where-view-1: the close note');
    await sleep(1500);
    assert.equal(snapshotDiff(before, authorFiles(space)), '', 'where-view-1: opening the view changed a file');
  }));

test('where-view-5 · «Hoy toca» does not repeat who tells the part when its title already says it', async () => {
  const space = whereSpace();
  const file = path.join(space, WORK, TODAY_PART);
  try {
    writeFileSync(file, readFileSync(file, 'utf8').replace('x-vivarium-level: part\n', 'x-vivarium-level: part\ntitle: La cena de Iris\n'));
    touch(space, `${WORK}/${TODAY_PART}`, at(14, 23, 50));
    await inWhere(space, async ({ browser }) => {
      const { next } = await openWhere(browser);
      assert.match(next, /La cena de Iris/, 'where-view-5: the part');
      assert.equal(next.split('Iris').length, 2, `where-view-5: «${next}» says Iris once`);
    });
  } finally {
    removeSpace(space);
  }
});

test('where-view-2 · «Seguir escribiendo» opens the part to write today, and the view gives way to it', () =>
  inSpace(async ({ browser }) => {
    await openWhere(browser);
    await press(browser, 'keep-writing');
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (I)', { message: 'where-view-2: the editor showing «Parte (I)»' });
    assert.equal(await readView(browser), null, 'where-view-2: the view still shows over the part');
  }));

test('where-view-3 · «Preparar la parte» opens the part with its Preparar card unfolded', () =>
  inSpace(async ({ browser }) => {
    await openWhere(browser);
    await press(browser, 'prepare');
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (I)', { message: 'where-view-3: the editor showing «Parte (I)»' });
    const expanded = await eventually(
      () => browser.execute(() => document.querySelector('vv-prepare-bar .prepare-bar')?.getAttribute('aria-expanded') ?? null),
      (state) => state === 'true',
      { timeout: 10_000, message: 'where-view-3: the Preparar card unfolded' },
    );
    assert.equal(expanded, 'true');
  }));

// Corrected for E62: the ending of the Vista is headed «Sin clasificar».
test('where-view-4 · a paragraph the view does not recognise sits under «Sin clasificar», and the close note is not repeated there', () =>
  inSpace(async ({ browser }) => {
    const view = await openWhere(browser);
    assert.equal(view.notesHeading, 'Sin clasificar', 'where-view-4: the heading «Sin clasificar»');
    assert.deepEqual(view.notes, [
      'Esto se lee lo primero al volver. Última actualización: 14 de diciembre de 2026.',
      'Publicado. El episodio 1 entero y tres partes del episodio 2.',
      '12 de diciembre, por la tarde. Nora decide no abrir las cartas todavía.',
      LOOSE_LINE,
    ], 'where-view-4: «Sin clasificar» holds every paragraph the view does not use, in order');
    assert.ok(!view.notes.some((note) => note.includes(CLOSE_NOTE)), 'where-view-4: the close note is repeated under «Sin clasificar»');
  }));

const cut = (title, own) => `---
type: Decision
title: "${title}"
x-vivarium-decided-on: "2026-12-14"
x-vivarium-decided-by: La autora
x-vivarium-state: decidida
---

Repaso de la cena del faro, hecho con Lena una tarde, porque la cena quedaba larga. ${own}
`;

test('where-view-7 · decisions of one day that begin with the same words share one title, and each line says what it decides', () =>
  inSpace(async ({ browser }) => {
    const view = await openWhere(browser);
    assert.equal(view.feed[0], '14 dic dec Repaso de la cena del faro · decididas por La autora');
    assert.equal(view.feed.filter((line) => line.includes('Repaso de la cena')).length, 1, 'one title for the three');
    const each = await browser.execute(() => [...document.querySelectorAll('.dw-feed .each li')].map((line) => line.textContent.trim()));
    assert.deepEqual(each, ['Theo no compra el farol.', 'Lena no baja al bar.', 'Iris se queda en la barca.']);
  }, {
    'repaso-1.md': cut('Repaso de la cena del faro, hecho con Lena una tarde…', 'Theo no compra el farol. Queda en el muelle.'),
    'repaso-2.md': cut('Repaso de la cena del faro, hecho con…', 'Lena no baja al bar.'),
    'repaso-3.md': cut('Repaso de la cena del faro, hecho con Lena una tarde…', 'Iris se queda en la barca.'),
  }));
