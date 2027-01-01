// gdd:decisions-9 — the author's list of retired phrases, kept in a hidden folder of the folder they bring in, becomes decisions of the log.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { archiveWhatCannotBeRead, fill, libraryReady, openGroup, openTheFolder, planRows, press, pressInCard } from '../support/bring-in.mjs';
import { chooseKind, cardText, plainFolder, waitForText, WORK } from '../support/bring-in-real.mjs';
import { iso, NOW } from '../support/resume.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const LIST = '- frase: Ines le pide a Teo otra barca\n  motivo: La barca se hundió en el episodio 2\n  desde: 2026-11-20\n  ahora: Ines ya no tiene barca\n- frase: la barca roja\n  motivo: La barca se hundió en el episodio 2\n- farol apagado en la verbena\n';
const TITLE = `${WORK} (primera edición)`;

test('decisions-9 · the list of retired phrases is offered as decisions of the plot and the list stays as it was', async () => {
  const space = plainFolder();
  mkdirSync(path.join(space, 'faro/.continuidad'));
  writeFileSync(path.join(space, 'faro/.continuidad/retirado.yml'), LIST);
  const claude = fakeClaude({ state: 'connected', review: 'migration-real' });
  const app = await launchApp(space, { env: { ...claude.env, VIVARIUM_DEBUG_NOW: iso(NOW) } });
  const { browser } = app;
  try {
    await waitForText(browser, 'no es un espacio de Vivarium');
    await press(browser, 'Crear el espacio aquí');
    await libraryReady(browser);
    await openTheFolder(browser);
    await press(browser, 'Ver el plan');
    await waitForText(browser, 'Qué se convierte en qué');
    const row = (await planRows(browser)).find((cells) => cells[0] === 'faro/.continuidad/retirado.yml');
    assert.ok(row, 'the plan has a row for the list');
    assert.match(row.join(' '), /Decisiones de la trama/);
    await press(browser, 'Pedir la propuesta a la IA');
    await waitForText(browser, 'Aplicar la migración');
    await openGroup(browser, 'Biblia');
    await chooseKind(browser, 'Inés y Teo', 'Una referencia');
    await chooseKind(browser, 'Lo que ha hecho cada uno en la regata de otoño', 'Archivarlo tal cual');
    await press(browser, 'Aceptar el grupo');
    for (const group of ['Notas del grafo', 'Personajes', 'Relaciones', 'Secretos']) {
      await openGroup(browser, group);
      await press(browser, 'Aceptar el grupo');
    }
    await openGroup(browser, 'Ramas');
    await pressInCard(browser, 'Episodio 1', 'Corregir');
    await fill(browser, 'Publicada el', '2026-11-27');
    await pressInCard(browser, 'Episodio 1', 'Guardar');
    await eventually(() => cardText(browser, 'Episodio 1'), (shown) => shown?.includes('27 nov 2026') && !shown.includes('Cancelar'), { message: 'the day on episode 1' });
    await pressInCard(browser, 'Nombre de la obra', 'Corregir');
    await fill(browser, 'Nombre de la obra', TITLE);
    await pressInCard(browser, 'Cancelar', 'Guardar');
    await press(browser, 'Aceptar el grupo');
    await openGroup(browser, 'Documentos');
    await press(browser, 'Aceptar el grupo');
    await waitForText(browser, '7 de 7 grupos revisados');
    await archiveWhatCannotBeRead(browser);
    await press(browser, 'Aplicar la migración');
    await waitForText(browser, `«${TITLE}» ya está en Vivarium`);
    const read = (file) => readFileSync(path.join(space, file), 'utf8');
    assert.equal(read('faro/.continuidad/retirado.yml'), LIST, 'the list is not touched');
    const shared = read('faro/notebook/decisions/ines-ya-no-tiene-barca.md');
    assert.match(shared, /type: "?Decision"?/);
    assert.match(shared, /Ines le pide a Teo otra barca/);
    assert.match(shared, /la barca roja/);
    assert.match(shared, /x-vivarium-origin: "faro\/\.continuidad\/retirado\.yml"/);
    assert.ok(!shared.includes('Traída'), 'the path is a field, not text');
    assert.match(shared, /x-vivarium-decided-on: "2026-11-20"/);
    assert.match(read('faro/notebook/decisions/frases-retiradas.md'), /farol apagado en la verbena/);
  } finally {
    await app.close();
    claude.close();
    removeSpace(space);
  }
});
