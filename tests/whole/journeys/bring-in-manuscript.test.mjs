// gdd:bring-1, bring-2, bring-3, bring-4, bring-5, bring-6, bring-7
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import {
  acceptEverything, archiveWhatCannotBeRead, authorFiles, disabled, FILES_OF_THE_TREE, fill, finished, hasVivariumFolder, NAME, openGroup, openTheFolder, planRows, press, pressInCard,
  screenText, withBringIn,
} from '../support/bring-in.mjs';
import { git, snapshot, snapshotDiff, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const sha = (bytes) => createHash('sha256').update(bytes).digest('hex');
const archived = (path) => path.replace(/^tidewater\//, 'tidewater/archive/');

/** What bring-4 says of a finished migration: the version from before, the roots and branches, the archive, the rest left alone. */
function assertConverted(space, before) {
  const version = git(space, 'log', '--format=%H %s', '--grep=Antes de traer').trim().split('\n').find((line) => line.endsWith(NAME));
  assert.ok(version, `the history holds no version "${NAME}"`);
  const id = version.split(' ')[0];
  const kept = git(space, 'ls-tree', '-r', '--name-only', id).trim().split('\n');
  const originals = Object.keys(before).filter((path) => /^(tidewater|skills)\//.test(path) && !path.endsWith('/'));
  assert.deepEqual(kept.filter((path) => /^(tidewater|skills)\//.test(path)).sort(), originals.sort());
  for (const path of originals) {
    const blob = execFileSync('git', ['cat-file', 'blob', `${id}:${path}`], { cwd: space });
    assert.equal(sha(blob), before[path], `${path} is not in the version from before as it was`);
  }
  const after = snapshot(space);
  for (const made of FILES_OF_THE_TREE) assert.ok(made in after, `${made} is missing`);
  assert.ok(Object.keys(after).some((path) => /^tidewater\/branches\/.+\/part-\d\.md$/.test(path)));
  for (const path of originals.filter((name) => name.startsWith('tidewater/'))) {
    assert.equal(after[archived(path)], before[path], `${path} is not archived with its bytes`);
  }
  for (const path of Object.keys(before).filter((name) => /^(redes|marca)\//.test(name) || name === 'vivarium.yml')) {
    assert.equal(after[path], before[path], `${path} was touched`);
  }
  const index = text(space, 'tidewater/archive/index.md');
  for (const path of originals.filter((name) => name.startsWith('tidewater/'))) {
    assert.ok(index.includes(path.replace(/^tidewater\//, '')), `archive/index.md does not list ${path}`);
  }
  assert.match(text(space, 'tidewater/roots/characters/nora-vance.md'), /archive\/bible\/04-nora-vance\.md/);
}

test('bring-1 · the inventory lists the folder without any AI and writes nothing', () => withBringIn({}, async ({ browser, space, claude }) => {
  const before = authorFiles(space);
  await openTheFolder(browser);
  const shown = await screenText(browser);
  assert.match(shown, /Traer un árbol existente/);
  assert.match(shown, /Inventario .*Plan .*Propuesta de la IA .*Aplicar/);
  assert.match(shown, /Esto es lo que hay Biblia 5 archivos Manuscrito 3 archivos Tono y skills 2 archivos Sin reconocer 2 archivos/);
  assert.ok(!claude.saw('endpoint') && !claude.saw('pid'), 'the agent was started');
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
  assert.equal(hasVivariumFolder(space), false);
}));

test('bring-2 · the plan says what becomes what and touches nothing', () => withBringIn({}, async ({ browser, space, claude }) => {
  const before = snapshot(space);
  await openTheFolder(browser);
  await press(browser, 'Ver el plan');
  await waitForText(browser, 'Qué se convierte en qué');
  const rows = await planRows(browser);
  assert.deepEqual(rows[0], ['Archivo de hoy', 'En Vivarium', 'Cómo']);
  const row = (from) => rows.find((cells) => cells[0] === from);
  assert.deepEqual(row('bible/04-nora-vance.md'), ['bible/04-nora-vance.md', 'Nora Vance', 'Raíz · Personaje', 'Sin IA']);
  assert.deepEqual(row('bible/09-relationships.md'), ['bible/09-relationships.md', 'Relaciones', 'Una raíz Relación por pareja', 'La IA separa']);
  assert.deepEqual(row('bible/11-secrets.md'), ['bible/11-secrets.md', 'Secretos', 'Raíz · Secreto', 'La IA extrae']);
  assert.deepEqual(row('manuscript/ep3-fiesta-de-la-cosecha/cap-05-iris/'), ['manuscript/ep3-fiesta-de-la-cosecha/cap-05-iris/', 'Capítulo 5 · 2 partes', 'Ramas', 'Sin IA']);
  assert.deepEqual(row('tone.md'), ['tone.md', 'Tono', 'Documento del árbol', 'Sin IA']);
  assert.deepEqual(row('skills/oficio-narrativo/')?.slice(2), ['Skill de la autora · manda sobre la especie', 'Sin IA']);
  assert.deepEqual(row('notes-loose.md'), ['notes-loose.md', 'Sin reconocer', 'Se archiva tal cual', 'Revisar a mano']);
  assert.match(await screenText(browser), /Los originales quedan archivados y enlazados a su sustituto\./);
  assert.ok(!claude.saw('pid'));
  assert.equal(snapshotDiff(before, snapshot(space)), '');
}));

test('bring-3 · the author decides each group of the proposal', () => withBringIn({}, async ({ browser, space, claude }) => {
  await openTheFolder(browser);
  await press(browser, 'Ver el plan');
  const before = authorFiles(space);
  await press(browser, 'Pedir la propuesta a la IA');
  await waitForText(browser, 'Aplicar la migración');
  assert.ok(claude.saw('proposed'), 'the agent made no proposal through the tools');
  const nav = await page(browser, 'shownWords', null);
  for (const group of ['Personajes', 'Relaciones', 'Secretos', 'Ramas']) assert.ok(nav.includes(group), `the list has no group "${group}"`);
  assert.equal(await disabled(browser, 'Aplicar la migración'), true);
  await openGroup(browser, 'Relaciones');
  const shown = await screenText(browser);
  assert.match(shown, /Nora e Iris firme .*Entre Nora Vance .* Iris Calloway/);
  assert.match(shown, /Theo y Nora, después borrador/);
  assert.match(shown, /«Comparten un barco desde los quince y nunca han hablado de quién lo paga\.»/);
  assert.match(shown, /«Theo y Nora hacen las paces\.» sale del capítulo 5, parte \(II\), que aún no está publicada\./);
  await pressInCard(browser, 'Nora e Iris', 'Corregir');
  await fill(browser, 'Nombre', 'Nora y Iris');
  await pressInCard(browser, 'Comparten un barco', 'Guardar');
  await waitForText(browser, 'Nora y Iris');
  for (const group of ['Personajes', 'Relaciones', 'Ramas']) {
    await openGroup(browser, group);
    await press(browser, 'Aceptar el grupo');
  }
  await openGroup(browser, 'Secretos');
  await press(browser, 'Descartar el grupo');
  await waitForText(browser, '4 de 4 grupos revisados');
  // The owner's decision of 2026-12-11 (E4): the file that is not Markdown waits for a choice, so the button stays off until then.
  assert.equal(await disabled(browser, 'Aplicar la migración'), true);
  await archiveWhatCannotBeRead(browser);
  await eventually(() => disabled(browser, 'Aplicar la migración'), (off) => off === false, { message: 'the button on once the file is decided' });
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
}));

test('bring-4, bring-7 · applying converts the folder and the report says what was made', () => withBringIn({}, async ({ browser, space }) => {
  const before = snapshot(space);
  await openTheFolder(browser);
  await acceptEverything(browser);
  await press(browser, 'Aplicar la migración');
  await finished(browser);
  assertConverted(space, before);
  const draft = text(space, 'tidewater/roots/relationships/theo-y-nora-despues.md');
  assert.match(draft, /status: draft/);
  assert.match(draft, /branches\/ep3-fiesta-de-la-cosecha\/ch-05-iris\/part-2\.md/);
  assert.match(text(space, 'tidewater/roots/relationships/nora-e-iris.md'), /status: stable/);
  const shown = await screenText(browser);
  assert.match(shown, /6 raíces 7 ramas 1 hechos en borrador 2 a revisar a mano/);
  assert.match(shown, /bible\/13-chronology\.docx archivado/);
  assert.match(shown, /notes-loose\.md archivado/);
  await press(browser, 'Abrir el árbol');
  const labels = (await eventually(() => page(browser, 'rows'), (rows) => rows.length > 0)).map((row) => row.label);
  assert.deepEqual(labels.slice(0, 2), ['2 · Concierto de invierno', '3 · Fiesta de la cosecha']);
  assert.equal(Object.keys(snapshot(space)).filter((path) => /^tidewater\/branches\/.*\/part-\d\.md$/.test(path)).length, 3);
}));

test('bring-5 · a migration cut off halfway is resumed', () => withBringIn({ hold: 3 }, async ({ app, browser, space, start }) => {
  const before = snapshot(space);
  await openTheFolder(browser);
  await acceptEverything(browser);
  await press(browser, 'Aplicar la migración');
  await waitForText(browser, '3 de');
  await app().crash();
  const next = await start({ VIVARIUM_DEBUG_MIGRATION_HOLD: '' });
  await waitForText(next, 'La migración se detuvo');
  assert.match(await screenText(next), /Retomar donde se quedó\s*Deshacer la migración/);
  await press(next, 'Retomar donde se quedó');
  await finished(next);
  assertConverted(space, before);
}));

test('bring-6 · a migration cut off halfway is undone', () => withBringIn({ hold: 3 }, async ({ app, browser, space, start }) => {
  const before = authorFiles(space);
  await openTheFolder(browser);
  await acceptEverything(browser);
  await press(browser, 'Aplicar la migración');
  await waitForText(browser, '3 de');
  await app().crash();
  const next = await start({ VIVARIUM_DEBUG_MIGRATION_HOLD: '' });
  await waitForText(next, 'La migración se detuvo');
  await press(next, 'Deshacer la migración');
  await eventually(() => page(next, 'shownWords', null), (words) => !words.includes('La migración se detuvo'), { message: 'the card gone' });
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
  assert.equal(git(space, 'status', '--porcelain', '--', '.', ':!.vivarium').trim(), '');
}));
