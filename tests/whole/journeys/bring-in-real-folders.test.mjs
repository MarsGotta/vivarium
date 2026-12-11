// gdd:real-1, real-2, real-3, real-4, real-5, real-6, real-7, real-8, real-9, real-10 — bringing in a folder shaped like a real
// author's: an episode per file, a guide with a status table, a bible of mixed kinds, a generated graph, an index
// of its own, and nothing but plain Markdown (no repository, no vivarium.yml).
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import {
  archiveWhatCannotBeRead, fill, openGroup, openTheFolder, planRows, press, pressInCard, screenText,
} from '../support/bring-in.mjs';
import { cardText, chooseKind, exists, FOLDER, waitForText, withPlainFolder, WORK } from '../support/bring-in-real.mjs';
import { git, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const read = (space, ...parts) => readFileSync(path.join(space, ...parts), 'utf8');
const TITLE = `${WORK} (primera edición)`;
const done = (browser) => waitForText(browser, `«${TITLE}» ya está en Vivarium`);

/** The author's files, as they were before anything: everything but what the app makes. */
const authorOnly = (space) => Object.fromEntries(Object.entries(snapshot(space, { skipGit: false }))
  .filter(([name]) => !name.startsWith('.vivarium/') && !name.startsWith('.git') && name !== 'vivarium.yml'));

/** The plan, and the AI's proposal. */
async function askForProposal(browser) {
  await press(browser, 'Ver el plan');
  await press(browser, 'Pedir la propuesta a la IA');
  await waitForText(browser, 'Aplicar la migración');
}

/** Goes through the proposal as the author of this folder would. */
async function decideProposal(browser) {
  await openGroup(browser, 'Biblia');
  await chooseKind(browser, 'Inés y Teo', 'Una referencia');
  await chooseKind(browser, 'Lo que ha hecho cada uno en la temporada 2', 'Archivarlo tal cual');
  await press(browser, 'Aceptar el grupo');
  for (const group of ['Notas del grafo', 'Personajes', 'Relaciones', 'Secretos']) {
    await openGroup(browser, group);
    await press(browser, 'Aceptar el grupo');
  }
  await openGroup(browser, 'Ramas');
  await pressInCard(browser, 'Episodio 1', 'Corregir');
  await fill(browser, 'Publicada el', '2026-11-27');
  await pressInCard(browser, 'Episodio 1', 'Guardar');
  await eventually(() => cardText(browser, 'Episodio 1'), (shown) => shown?.includes('2026-11-27') && !shown.includes('Cancelar'), { message: 'the day saved on the card of episode 1' });
  await pressInCard(browser, 'Nombre de la obra', 'Corregir');
  await fill(browser, 'Nombre de la obra', TITLE);
  await pressInCard(browser, 'Cancelar', 'Guardar');
  await eventually(() => screenText(browser), (shown) => shown.includes(`Nombre de la obra ${TITLE}`), { message: 'the new name of the work on its card' });
  await press(browser, 'Aceptar el grupo');
  await openGroup(browser, 'Documentos');
  await press(browser, 'Aceptar el grupo');
  await waitForText(browser, '7 de 7 grupos revisados');
  await archiveWhatCannotBeRead(browser);
}

test('real-1 · a plain folder is not touched until the author allows a space, and then it is made one with versions', () => withPlainFolder(async ({ app, browser, space, ready }) => {
  const before = snapshot(space, { skipGit: false });
  const plain = space;
  const kept = authorOnly(space);
  await waitForText(browser, 'no es un espacio de Vivarium');
  assert.match(await screenText(browser), /vivarium\.yml.*empezar a guardar versiones/);
  assert.equal(snapshotDiff(before, snapshot(space, { skipGit: false })), '', 'the folder changed before the author allowed anything');
  await press(browser, 'Crear el espacio aquí');
  await ready();
  assert.equal(read(space, 'vivarium.yml'), 'vivarium: 1\nkind: author-space\n');
  assert.equal(git(space, 'rev-list', '--count', 'HEAD').trim(), '1');
  assert.equal(git(space, 'ls-tree', '-r', '--name-only', 'HEAD').trim(), 'vivarium.yml');
  assert.equal(snapshotDiff(kept, authorOnly(plain)), '', 'a file of the author changed');
  assert.ok(app.pid);
}));

test('real-2, real-3, real-4, real-5, real-6, real-7 · the folder is read, asked about and converted as its author would', () => withPlainFolder(async ({ browser, space, ready }) => {
  await press(browser, 'Crear el espacio aquí');
  await ready();
  const before = authorOnly(space);
  await openTheFolder(browser);
  // real-2: the folder whose index is OKF but not Vivarium's is offered, and read.
  assert.match(await screenText(browser), /Esto es lo que hay Biblia 15 archivos Manuscrito 5 archivos Tono y skills 1 archivo Sin reconocer 6 archivos/);
  await press(browser, 'Ver el plan');
  await waitForText(browser, 'Qué se convierte en qué');
  const rows = await planRows(browser);
  const row = (from) => rows.find((cells) => cells[0] === from);
  assert.deepEqual(row('manuscrito/ep1-la-llegada.md')?.slice(1, 2), ['Episodio 1 · La llegada · 2 capítulos, 4 partes · 3 notas editoriales aparte, en notes.md']);
  assert.deepEqual(row('manuscrito/00-guia-y-estado.md')?.slice(1, 3), ['Guía del manuscrito', 'Guía del manuscrito · se archiva tal cual']);
  assert.deepEqual(row('biblia/03-escaleta.md')?.slice(1, 3), ['outline.md', 'Documento · Escaleta']);
  assert.deepEqual(row('biblia/08-reparto.md')?.slice(1, 3), ['4 secciones', 'Una raíz Personaje por sección']);
  assert.match(await screenText(browser), /voice\/ .*Tu voz/);
  await press(browser, 'Pedir la propuesta a la IA');
  await waitForText(browser, 'Aplicar la migración');
  // real-4: the author says what each file of the bible is.
  await openGroup(browser, 'Biblia');
  assert.match(await cardText(browser, 'Escaleta'), /La Escaleta/);
  assert.match(await cardText(browser, 'Reparto'), /Un reparto: un personaje por sección/);
  await decideProposal(browser);
  await press(browser, 'Aplicar la migración');
  await done(browser);
  const after = snapshot(space);
  // real-1 of gap 1: the conversion finished, with the legacy index apart from the archive's.
  assert.ok('faro/archive/legacy-index.md' in after && 'faro/archive/index.md' in after && 'faro/index.md' in after);
  assert.match(read(space, 'faro/index.md'), /x-vivarium-kit: long-form-narrative/);
  // real-3: the manuscript is split, the notes are kept aside and the status comes from the guide and the author.
  const part = read(space, 'faro/branches/ep1-la-llegada/ch-01-ines/part-1.md');
  assert.match(part, /status: stable[\s\S]*x-vivarium-published: 2026-11-27/);
  assert.doesNotMatch(part, /Propuesta/);
  assert.match(read(space, 'faro/branches/ep1-la-llegada/notes.md'), /\*\*Propuesta\.\*\* Cortar aquí/);
  assert.match(read(space, 'faro/branches/ep2-la-tormenta/ch-03-ines/part-1.md'), /x-vivarium-published: 2026-11-20/);
  assert.ok(exists(space, 'faro/branches/ep1-la-llegada/eve-marta.md'));
  // real-4 and real-5: classified bible and graph roots with aliases.
  assert.ok(exists(space, 'faro/zeed.md') && exists(space, 'faro/outline.md'));
  assert.match(read(space, 'faro/roots/characters/ines-moreno.md'), /"Ines"/);
  assert.ok(exists(space, 'faro/roots/places/el-muelle.md'));
  // real-6: where we are, the voice and the practice guide.
  assert.match(read(space, 'faro/where-we-are.md'), /Los tres primeros capítulos/);
  assert.match(read(space, 'voice/current/narrative.md'), /Tercera persona cercana/);
  assert.match(read(space, 'practice/narrative-guide.md'), /## Ahora\n\nEl subtexto en los diálogos/);
  // real-7: the title the author gave, and no guide became a part.
  assert.match(read(space, 'faro/index.md'), /title: "Las luces del muelle \(primera edición\)"/);
  assert.ok(!Object.keys(after).some((name) => /^faro\/branches\/.*(guia|readme)/i.test(name)));
  // Every original is kept with its bytes.
  for (const [name, hash] of Object.entries(before)) {
    if (!name.startsWith('faro/')) assert.equal(after[name], hash, `${name} outside the folder changed`);
  }
  assert.equal(snapshotDiff({ x: before['faro/biblia/08-reparto.md'] }, { x: after['faro/archive/biblia/08-reparto.md'] }), '');
}));

test('real-8 · going back leaves the folder as its author had it, with no voice or practice guide made', () => withPlainFolder(async ({ browser, space, ready }) => {
  await press(browser, 'Crear el espacio aquí');
  await ready();
  const before = authorOnly(space);
  await openTheFolder(browser);
  await askForProposal(browser);
  await decideProposal(browser);
  await press(browser, 'Aplicar la migración');
  await done(browser);
  await press(browser, 'Deshacer la migración');
  await eventually(() => snapshotDiff(before, authorOnly(space)), (difference) => difference === '', { message: 'every file of the space as it was before the migration' });
  assert.ok(!exists(space, 'voice') && !exists(space, 'practice'));
}));


test('real-9 · going back keeps what the author edited after the bring-in and the original it came from, and says so', () => withPlainFolder(async ({ browser, space, ready }) => {
  await press(browser, 'Crear el espacio aquí');
  await ready();
  await openTheFolder(browser);
  await askForProposal(browser);
  await decideProposal(browser);
  const original = read(space, 'faro/index.md');
  await press(browser, 'Aplicar la migración');
  await done(browser);
  writeFileSync(path.join(space, 'faro/index.md'), '---\nokf_version: "0.3"\ntitle: Editado por la autora\n---\n');
  await press(browser, 'Deshacer la migración');
  await eventually(() => screenText(browser), (shown) => /se quedan como están porque los editaste después/.test(shown), { message: 'the notice of what stayed' });
  assert.match(read(space, 'faro/index.md'), /Editado por la autora/);
  assert.equal(read(space, 'faro/archive/legacy-index.md'), original, 'the original index was deleted');
  assert.equal(read(space, 'faro/biblia/04-ines-moreno.md').startsWith('---\ntype: Ficha'), true);
}));

test('real-10 · an archive already in the folder does not stop the conversion and keeps its files', () => withPlainFolder(async ({ browser, space, ready }) => {
  mkdirSync(path.join(space, 'faro/archive/biblia'), { recursive: true });
  writeFileSync(path.join(space, 'faro/archive/biblia/01-punto-de-partida.md'), 'Ya estaba.\n');
  await press(browser, 'Crear el espacio aquí');
  await ready();
  await openTheFolder(browser);
  await askForProposal(browser);
  await decideProposal(browser);
  await press(browser, 'Aplicar la migración');
  await done(browser);
  assert.equal(read(space, 'faro/archive/biblia/01-punto-de-partida.md'), 'Ya estaba.\n');
  assert.match(read(space, 'faro/archive/biblia/01-punto-de-partida-2.md'), /Punto de partida/);
}));
