// gdd:real-1, real-2, real-3, real-4, real-5, real-6, real-7, real-8, real-9, real-10 — bringing in a folder shaped like a real
// author's: an episode per file, a guide with a status table, a bible of mixed kinds, a generated graph, an index
// of its own, and nothing but plain Markdown (no repository, no vivarium.yml).
import assert from 'node:assert/strict';
import { mkdirSync, readdirSync, readFileSync, utimesSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import {
  archiveWhatCannotBeRead, fill, openGroup, openTheFolder, planRows, press, pressInCard, screenText,
} from '../support/bring-in.mjs';
import { cardText, chooseKind, exists, FOLDER, waitForText, withPlainFolder, WORK } from '../support/bring-in-real.mjs';
import { git, snapshot, snapshotDiff } from '../support/space.mjs';
import { launchApp } from '../support/app.mjs';
import { eventually, expandAll, openBranch, openWork, page, waitForLibrary } from '../support/ui.mjs';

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
  assert.deepEqual(row('manuscrito/ep1-la-llegada.md')?.slice(1, 2), ['Episodio 1 · La llegada · 1 víspera, 2 capítulos, 3 partes · 5 notas editoriales aparte, en notes.md']);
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
  // Every original is kept with its bytes. The voice skill and the practice guide have one source now: they
  // are in the archive, and the folders they leave empty are gone.
  const moved = ['escritura/guia-narrativa.md', 'skills/voz-faro/SKILL.md'];
  for (const [name, hash] of Object.entries(before)) {
    if (name.startsWith('faro/')) continue;
    if (moved.includes(name)) {
      assert.equal(after[`archive/${name}`], hash, `${name} is kept in the archive`);
      assert.equal(after[name], undefined, `${name} is not offered where it was`);
    } else if (hash === 'folder' && moved.some((file) => file.startsWith(name.endsWith('/') ? name : `${name}/`))) {
      assert.ok(after[name] === 'folder' || after[name] === undefined, `${name} may go once it is empty`);
    } else {
      assert.equal(after[name], hash, `${name} outside the folder changed`);
    }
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

/** Gives every file under `dir` a time of its own, later the further in the listing, as a conversion that writes them one after another does. */
function staggeredTimes(dir, state = { at: new Date(2026, 11, 1, 10, 0).getTime() }) {
  for (const entry of readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
    if (entry.name === '.git') continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) staggeredTimes(full, state);
    else {
      state.at += 1000;
      utimesSync(full, new Date(state.at), new Date(state.at));
    }
  }
}

test('real-11, real-12, real-13, real-14, real-15 · after the bring-in the library, the eves, the published state, the guides and the links read right', () => withPlainFolder(async ({ app, browser, space, ready, claude }) => {
  await press(browser, 'Crear el espacio aquí');
  await ready();
  await openTheFolder(browser);
  await askForProposal(browser);
  await decideProposal(browser);
  await press(browser, 'Aplicar la migración');
  await done(browser);
  // real-14: the guides of the chapter and of the episode are notes, and the chapter keeps its prose.
  assert.match(read(space, 'faro/branches/ep1-la-llegada/notes.md'), /\*\*Guía\.\*\* Que Inés no llore todavía\./);
  assert.doesNotMatch(read(space, 'faro/branches/ep1-la-llegada/ch-01-ines/part-1.md'), /Que Inés no llore/);
  // real-15: a link to an archived note follows it, and one to a file that does not exist stays as it was.
  const links = read(space, 'faro/roots/characters/ines-moreno.md');
  assert.match(links, /\]\(\.\.\/\.\.\/archive\/grafo\/entregas\/01\.md\)/);
  assert.match(links, /\]\(\.\.\/grafo\/entregas\/99\.md\)/);
  await app.close();
  staggeredTimes(space);
  const second = await launchApp(space, { env: { ...claude.env } });
  try {
    // real-11: whatever time each file has, the library follows after the last published part.
    await waitForLibrary(second.browser, TITLE);
    const footer = await eventually(
      () => second.browser.execute(() => [...document.querySelectorAll('vv-tree-card .vv-work-foot .following')].map((node) => `${node.textContent.replace(/\s+/g, ' ').trim()} | ${node.getAttribute('title')}`)),
      (texts) => texts.some((text) => text.includes('Sigues en')),
      { message: 'the footer of the work saying where to follow' },
    );
    // The card says it in short, as PropBiblioteca does («Sigues en 8 · Aida (III)»); the whole place is its tooltip.
    assert.ok(footer.some((text) => text.includes('Sigues en 4 · Teo (I) | 2 · La tormenta › 4 · Teo › Parte (I)')), footer.join(' || '));
    await openWork(second.browser, TITLE);
    const rows = await expandAll(second.browser);
    // real-12: the eve has the word of its own in the navigator.
    assert.ok(rows.some((row) => row.label === 'Víspera · Marta'), rows.map((row) => row.label).join(' | '));
    assert.ok(!rows.some((row) => row.label === 'Parte (0)'));
    // real-13: a published part says the day it was published, has no planned-day chip and offers no marking.
    await openBranch(second.browser, 'Víspera · Marta');
    // R53 of the design review: the day it came out, short, before the reading time.
    await waitForText(second.browser, 'vie 27 nov', 'editor');
    assert.equal((await page(second.browser, 'find', 'Sin fecha', 'editor')).length, 0);
    // The bar of a published part is PropBarra's `publicada`: nothing is left to check before publishing, so it has no
    // «Comprobar» to offer a marking from, and neither its actions nor its «⋯» offer one.
    assert.equal((await page(second.browser, 'find', 'Comprobar', 'titleBar')).length, 0, 'no «Comprobar» on a published part');
    const offers = await second.browser.execute(() => [...document.querySelectorAll('header ki-button, header ki-menu-item')].map((item) => item.textContent.replace(/\s+/g, ' ').trim()));
    assert.ok(offers.length > 0 && !offers.some((text) => /^Marcar como publicad/.test(text)), offers.join(' | '));
    assert.equal((await page(second.browser, 'find', 'Marcar como publicada…')).length, 0);
  } finally {
    await second.close();
  }
}));
