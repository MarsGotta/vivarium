// gdd:migration-1, migration-2, migration-3, migration-4, migration-5, migration-6, migration-7, migration-8
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import {
  acceptEverything, archiveWhatCannotBeRead, authorFiles, disabled, finished, legacySpace, libraryReady, openGroup, openTheFolder, press, screenText, withBringIn,
} from '../support/bring-in.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { DOCX, NORA, NORA_BYTES, conflictSheet, spaceWithRootInTheWay, unreadableAlert } from '../support/migration-decisions.mjs';
import { git, snapshotDiff } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const file = (space, name) => readFileSync(path.join(space, 'tidewater', name));
const GROUPS = ['Personajes', 'Relaciones', 'Secretos', 'Ramas'];

/** Asks for the proposal and accepts every group, leaving the file that cannot be read and the files in the way for the test. */
async function groupsAccepted(browser) {
  await press(browser, 'Ver el plan');
  await press(browser, 'Pedir la propuesta a la IA');
  await waitForText(browser, 'Aplicar la migración');
  for (const group of GROUPS) {
    await openGroup(browser, group);
    await press(browser, 'Aceptar el grupo');
  }
  await waitForText(browser, '4 de 4 grupos revisados');
}

test('migration-1 · the plan names the file that cannot be read, asks, and nothing converts before the answer', () => withBringIn({}, async ({ browser, space }) => {
  await openTheFolder(browser);
  await press(browser, 'Ver el plan');
  await waitForText(browser, 'Qué se convierte en qué');
  const alert = await eventually(() => unreadableAlert(browser), Boolean, { message: 'the alert for the file' });
  assert.equal(alert.heading, 'Un archivo no se puede leer');
  assert.equal(alert.body, 'bible/13-chronology.docx no es Markdown. Puedes archivarlo tal cual y pasarlo a mano más tarde.');
  assert.deepEqual(alert.buttons, ['Archivar tal cual', 'Omitir']);
  const shown = await screenText(browser);
  assert.match(shown, /bible\/13-chronology\.docx\s*No se puede leer/);
  assert.doesNotMatch(shown, /notes-loose\.md no es Markdown/, 'a Markdown file nothing recognizes is not asked about');
  const before = authorFiles(space);
  await press(browser, 'Pedir la propuesta a la IA');
  await waitForText(browser, 'Aplicar la migración');
  for (const group of GROUPS) {
    await openGroup(browser, group);
    await press(browser, 'Aceptar el grupo');
  }
  await waitForText(browser, '4 de 4 grupos revisados');
  assert.equal(await disabled(browser, 'Aplicar la migración'), true);
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
}));

test('migration-2 · «Archivar tal cual» archives the file with its bytes and the report lists it', () => withBringIn({}, async ({ browser, space }) => {
  const original = file(space, DOCX);
  await openTheFolder(browser);
  await groupsAccepted(browser);
  await archiveWhatCannotBeRead(browser);
  await press(browser, 'Aplicar la migración');
  await finished(browser);
  assert.deepEqual(file(space, `archive/${DOCX}`), original);
  assert.equal(existsSync(path.join(space, 'tidewater', DOCX)), false);
  assert.match(await screenText(browser), /bible\/13-chronology\.docx archivado/);
}));

test('migration-3 · «Omitir» leaves the file where it is and the report says it was not touched', () => withBringIn({}, async ({ browser, space }) => {
  const original = file(space, DOCX);
  await openTheFolder(browser);
  await groupsAccepted(browser);
  await press(browser, 'Omitir');
  await press(browser, 'Aplicar la migración');
  await finished(browser);
  assert.deepEqual(file(space, DOCX), original);
  assert.equal(existsSync(path.join(space, 'tidewater/archive', DOCX)), false);
  assert.match(await screenText(browser), /bible\/13-chronology\.docx sin tocar/);
}));

test('migration-4 · the conflict is shown with both versions and the button stays off until the author decides', async () => {
  const space = spaceWithRootInTheWay();
  await withBringIn({ space }, async ({ browser }) => {
    await openTheFolder(browser);
    await press(browser, 'Ver el plan');
    const sheet = await eventually(() => conflictSheet(browser), Boolean, { message: 'the sheet for the root in the way' });
    assert.equal(sheet.title, 'Ya existe una raíz Nora Vance');
    assert.equal(sheet.body, 'roots/characters/nora-vance.md ya está en el árbol y no coincide con lo que trae la biblia.');
    assert.deepEqual(sheet.buttons, ['Ver las dos', 'Quedarme con la que hay', 'Usar la de la biblia']);
    const before = authorFiles(space);
    await press(browser, 'Ver las dos');
    await eventually(() => conflictSheet(browser), (now) => now?.diff, { message: 'the two versions side by side' });
    assert.match(await browser.execute(() => document.querySelector('vv-bring-in-decisions ki-diff')?.getAttribute('old') ?? document.querySelector('vv-bring-in-decisions ki-diff')?.old ?? ''), /La que ya estaba en el árbol\./);
    await press(browser, 'Pedir la propuesta a la IA');
    await waitForText(browser, 'Aplicar la migración');
    for (const group of GROUPS) {
      await openGroup(browser, group);
      await press(browser, 'Aceptar el grupo');
    }
    await archiveWhatCannotBeRead(browser);
    assert.equal(await disabled(browser, 'Aplicar la migración'), true, 'the file in the way is not decided');
    assert.equal(snapshotDiff(before, authorFiles(space)), '');
  });
});

test('migration-5 · «Quedarme con la que hay» keeps the root and archives the profile linked to it', async () => {
  const space = spaceWithRootInTheWay();
  await withBringIn({ space }, async ({ browser }) => {
    await openTheFolder(browser);
    await acceptEverything(browser);
    await press(browser, 'Quedarme con la que hay');
    await press(browser, 'Aplicar la migración');
    await finished(browser);
    assert.equal(file(space, 'roots/characters/nora-vance.md').toString(), NORA_BYTES);
    assert.ok(existsSync(path.join(space, 'tidewater/archive/bible/04-nora-vance.md')));
    assert.match(file(space, 'archive/index.md').toString(), /bible\/04-nora-vance\.md\]\(bible\/04-nora-vance\.md\) → \[roots\/characters\/nora-vance\.md\]/);
  });
});

test('migration-6 · «Usar la de la biblia» replaces the root after the version from before, and undo brings the old one back', async () => {
  const space = spaceWithRootInTheWay();
  await withBringIn({ space }, async ({ browser }) => {
    const before = authorFiles(space);
    await openTheFolder(browser);
    await acceptEverything(browser);
    await press(browser, 'Usar la de la biblia');
    await press(browser, 'Aplicar la migración');
    await finished(browser);
    const made = readFileSync(path.join(space, NORA), 'utf8');
    assert.match(made, /type: Character/);
    assert.doesNotMatch(made, /La que ya estaba/);
    assert.equal(file(space, 'archive/roots/characters/nora-vance.md').toString(), NORA_BYTES);
    const version = git(space, 'log', '--format=%H %s', '--grep=Antes de traer').trim().split('\n')[0].split(' ')[0];
    assert.equal(git(space, 'show', `${version}:${NORA}`), NORA_BYTES, 'the version from before holds the root as it was');
    await press(browser, 'Deshacer la migración');
    await libraryReady(browser);
    await eventually(() => snapshotDiff(before, authorFiles(space)), (diff) => diff === '', { message: 'every file back as it was' });
  });
});

test('migration-7 · a conversion cut off after the decisions repeats them when it is resumed', async () => {
  const space = spaceWithRootInTheWay();
  await withBringIn({ space, hold: 3 }, async ({ app, browser, start }) => {
    await openTheFolder(browser);
    await acceptEverything(browser);
    await press(browser, 'Usar la de la biblia');
    await press(browser, 'Aplicar la migración');
    await waitForText(browser, '3 de');
    await app().crash();
    const next = await start({ VIVARIUM_DEBUG_MIGRATION_HOLD: '' });
    await waitForText(next, 'La migración se detuvo');
    await press(next, 'Retomar donde se quedó');
    await finished(next);
    assert.match(readFileSync(path.join(space, NORA), 'utf8'), /type: Character/);
    assert.equal(file(space, 'archive/roots/characters/nora-vance.md').toString(), NORA_BYTES);
  });
});

test('migration-8 · a file no version can hold is not offered for replacing and still stops the conversion', async () => {
  const space = legacySpace();
  writeFileSync(path.join(space, '.gitignore'), 'tidewater/roots/\n');
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Ignore the roots');
  await withBringIn({ space }, async ({ browser }) => {
    mkdirSync(path.join(space, 'tidewater/roots/characters'), { recursive: true });
    writeFileSync(path.join(space, NORA), 'Not in any version.');
    await openTheFolder(browser);
    await acceptEverything(browser);
    assert.equal(await conflictSheet(browser), null, 'it is not offered');
    await press(browser, 'Aplicar la migración');
    await waitForText(browser, 'Ya existe un archivo que la migración iba a crear');
    assert.equal(readFileSync(path.join(space, NORA), 'utf8'), 'Not in any version.');
  });
});
