// «Copia en la nube» (P25) on one device: connecting it, going on alone, what it says when it cannot, and leaving it.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { chmodSync, existsSync, mkdirSync, readFileSync, readdirSync, symlinkSync, truncateSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { openPart } from '../support/appearance.mjs';
import { PART, bareCopy, catchUp, chooseAnotherPlace, connect, device, folderFor, openPage, otherPlace, refusing, says, submit, typeAddress, words } from '../support/cloud.mjs';
import { holdSaveOf } from '../support/hold-rename.mjs';
import { click, typeIn } from '../support/new-tree.mjs';
import { git, makeSpace, snapshot, text } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, expandAll, openBranch, openWork, page, typeAtEnd } from '../support/ui.mjs';
import { answerAgain, refuseAll } from '../support/refusals.mjs';

const versions = (copy) => git(copy, 'for-each-ref', '--format=%(refname)');

test('E117 · connecting to another address uploads the work there, and a copy with other things is not touched', async (t) => {
  const taken = bareCopy(t);
  const other = folderFor(t, 'other');
  git(other, 'init', '-q', '-b', 'main');
  writeFileSync(path.join(other, 'recipes.txt'), 'salt\n');
  git(other, 'add', '-A');
  git(other, 'commit', '-q', '-m', 'Other things');
  git(other, 'push', '-q', taken, 'main');
  const before = git(taken, 'rev-parse', 'main');
  const copy = bareCopy(t);
  const { browser } = await device(t);
  await openPage(browser);
  await says(browser, 'Ahora tu obra está solo en este Mac');
  await click(browser, 'Conectar');
  // It stands over the title, out of what scrolls in the dialog, where `says` does not see it.
  await eventually(() => browser.execute(() => document.querySelector('ki-dialog .vv-eyebrow')?.textContent.trim()), (step) => step === 'Paso 1 de 3', { message: 'the number of the step' });
  await says(browser, 'En GitHub');
  await otherPlace(browser);
  await click(browser, 'Qué se sube');
  await says(browser, 'Se queda en cada dispositivo');
  await click(browser, 'Entendido');
  await click(browser, 'Seguir');
  await typeAddress(browser, taken);
  await submit(browser);
  await says(browser, 'Ahí ya hay otras cosas');
  assert.equal(git(taken, 'rev-parse', 'main'), before);
  await click(browser, 'Cambiar la dirección');
  await typeAddress(browser, copy);
  await submit(browser);
  await says(browser, 'Al día');
  assert.match(git(copy, 'ls-tree', '-r', '--name-only', 'main'), /tidewater\/index\.md/);
});

test('E117 · a word in the environment of the app to trust anyone does not reach git, and the key is sent to nobody', async (t) => {
  const copy = await refusing(t);
  const { browser } = await device(t, { env: { GIT_SSL_NO_VERIFY: '1' } });
  await openPage(browser);
  await chooseAnotherPlace(browser);
  await typeAddress(browser, copy.address);
  await typeIn(browser, 'ki-dialog ki-input:nth-of-type(2)', 'nora');
  await typeIn(browser, 'ki-dialog ki-input:nth-of-type(3)', 'not-a-real-key-93');
  await submit(browser);
  await says(browser, 'No hemos podido entrar.');
  assert.deepEqual(copy.told, []);
});

/** Every file under a folder that holds these words, git's own included. */
const holding = (folder, words) => readdirSync(folder, { recursive: true, withFileTypes: true })
  .filter((entry) => entry.isFile())
  .map((entry) => path.join(entry.parentPath, entry.name))
  .filter((file) => readFileSync(file).includes(words));

test('E117 · E118 · a user and a key that are refused say so, and the key is written nowhere', async (t) => {
  const copy = await refusing(t);
  // The certificate is one the test made a moment ago: only this run of the app is told to take it.
  const { browser, space, home } = await device(t, { env: { VIVARIUM_DEBUG_CLOUD_CA: copy.cert } });
  const before = snapshot(space);
  await openPage(browser);
  await chooseAnotherPlace(browser);
  await typeAddress(browser, copy.address);
  await typeIn(browser, 'ki-dialog ki-input:nth-of-type(2)', 'nora');
  await typeIn(browser, 'ki-dialog ki-input:nth-of-type(3)', 'not-a-real-key-93');
  await submit(browser);
  await says(browser, 'No hemos podido entrar. Revisa la dirección, el usuario y la clave.');
  assert.ok(copy.told.includes('nora:not-a-real-key-93'), 'the copy was given what she typed');
  assert.deepEqual(snapshot(space), before);
  assert.deepEqual([...holding(space, 'not-a-real-key-93'), ...holding(home, 'not-a-real-key-93')], []);
  const stored = execFileSync('git', ['-C', space, 'cat-file', '--batch', '--batch-all-objects'], { maxBuffer: 64 * 1024 * 1024 });
  assert.equal(stored.includes('not-a-real-key-93'), false);
});

test('E118 · an address that is none or that does not answer says so, can be tried again and uploads nothing', async (t) => {
  const copy = bareCopy(t);
  const { browser, space } = await device(t);
  const before = snapshot(space);
  await openPage(browser);
  await connect(browser, 'not an address');
  await says(browser, 'La dirección no vale');
  await typeAddress(browser, 'https://127.0.0.1:1/copy.git');
  await submit(browser);
  await says(browser, 'No hemos podido entrar. Revisa la dirección y la conexión.');
  assert.equal(versions(copy), '');
  assert.deepEqual(snapshot(space), before);
  await typeAddress(browser, copy);
  await submit(browser);
  await says(browser, 'Al día');
});

test('E119 · a folder kept by iCloud is not connected until she moves it', async (t) => {
  const cloudy = path.join(folderFor(t, 'icloud'), 'Library', 'Mobile Documents', 'writing');
  mkdirSync(cloudy, { recursive: true });
  const space = makeSpace({ root: cloudy });
  const elsewhere = folderFor(t, 'moved');
  const copy = bareCopy(t);
  const { browser } = await device(t, { space, env: { VIVARIUM_DEBUG_PICK_FOLDER: elsewhere } });
  await openPage(browser);
  await connect(browser, copy);
  await says(browser, 'Tu carpeta está en iCloud');
  assert.equal(versions(copy), '');
  await click(browser, 'Elegir dónde…');
  const moved = path.join(elsewhere, path.basename(space));
  await eventually(() => snapshot(moved), (files) => 'tidewater/index.md' in files, { message: 'the folder moved' });
  t.after(() => execFileSync('/bin/rm', ['-rf', moved]));
});

test('E119 · the part she has open goes on being saved: where it was when the folder cannot be moved, and in the new folder once it is', async (t) => {
  const cloudy = path.join(folderFor(t, 'icloud'), 'Library', 'Mobile Documents', 'writing');
  mkdirSync(cloudy, { recursive: true });
  const space = makeSpace({ root: cloudy });
  const elsewhere = folderFor(t, 'moved');
  const moved = path.join(elsewhere, path.basename(space));
  const { browser } = await device(t, { space, env: { VIVARIUM_DEBUG_PICK_FOLDER: elsewhere } });
  t.after(() => execFileSync('/bin/rm', ['-rf', moved]));
  const written = (folder, words) => eventually(() => existsSync(path.join(folder, PART)) && text(folder, PART), (source) => source && source.includes(words), { message: `«${words}» in the part` });
  await openPart(browser);
  await typeAtEnd(browser, -1, ' Uno.', { gap: 0 });
  await chooseFromSpaceMenu(browser, 'Copia en la nube');
  await says(browser, 'Últimos cambios');
  await connect(browser, bareCopy(t));
  await says(browser, 'Tu carpeta está en iCloud');
  chmodSync(cloudy, 0o555);
  try {
    await click(browser, 'Elegir dónde…');
    await says(browser, 'No se ha podido mover la carpeta.');
  } finally {
    chmodSync(cloudy, 0o755);
  }
  await page(browser, 'click', 'Atrás', 'titleBar');
  await typeAtEnd(browser, -1, ' Dos.', { gap: 0 });
  await written(space, ' Uno. Dos.');
  await chooseFromSpaceMenu(browser, 'Copia en la nube');
  await click(browser, 'Elegir dónde…');
  await written(moved, ' Uno. Dos.');
  await page(browser, 'click', 'Atrás', 'titleBar');
  await typeAtEnd(browser, -1, ' Tres.', { gap: 0 });
  await written(moved, ' Uno. Dos. Tres.');
  assert.equal(existsSync(space), false, 'nothing is left where the folder was');
});

test('E120 · E130 · E131 · the copy goes on alone, says when it is gone and is left without deleting anything', async (t) => {
  const copy = bareCopy(t);
  const { browser, space } = await device(t);
  await openPage(browser);
  await connect(browser, copy);
  await says(browser, 'Al día');
  git(copy, 'update-ref', '-d', 'refs/heads/main');
  await click(browser, 'Poner al día');
  await says(browser, 'No encontramos tu copia');
  assert.ok((await words(browser)).includes('Crear otra copia'));
  const before = snapshot(space);
  await click(browser, 'Más opciones de la copia');
  await page(browser, 'click', 'Desconectar…');
  await says(browser, '¿Desconectar la copia?');
  await page(browser, 'click', 'Desconectar', 'dialog');
  await says(browser, 'Ahora tu obra está solo en este Mac');
  assert.deepEqual(snapshot(space), before);
});

test('E120 · E129 · beside «Guardado» it says «Copia al día», and a file that does not fit stays here', async (t) => {
  const copy = bareCopy(t);
  const { browser, space } = await device(t);
  const video = path.join(space, 'tidewater', 'media', 'harbour.mp4');
  mkdirSync(path.dirname(video), { recursive: true });
  writeFileSync(video, '');
  truncateSync(video, 101 * 1024 * 1024);
  symlinkSync('/etc/hosts', path.join(space, 'tidewater', 'media', 'elsewhere.txt'));
  await openPage(browser);
  await connect(browser, copy);
  await says(browser, '2 archivos no caben en la copia');
  await says(browser, 'elsewhere.txt es un enlace a otro sitio. Se queda solo en este Mac.');
  await says(browser, 'harbour.mp4 pesa 101 MB');
  await says(browser, 'Al día');
  assert.doesNotMatch(git(copy, 'ls-tree', '-r', '--name-only', 'main'), /harbour/);
  await click(browser, path.basename(space));
  await openWork(browser);
  await says(browser, 'Copia al día');
});

test('E122 · without a connection it counts what waits, without a warning', async (t) => {
  const copy = bareCopy(t);
  const { browser, space, home } = await device(t);
  await openPage(browser);
  await connect(browser, copy);
  await says(browser, 'Al día');
  const nowhere = 'https://127.0.0.1:1/copy.git';
  const notes = execFileSync('/usr/bin/find', [home, '-name', 'cloud-copies.json'], { encoding: 'utf8' }).trim();
  for (const file of [notes, path.join(space, '.git', 'vivarium-cloud.json')]) {
    writeFileSync(file, readFileSync(file, 'utf8').replaceAll(copy, nowhere));
  }
  writeFileSync(path.join(space, 'tidewater', 'notebook-note.md'), 'A first line.\n');
  await catchUp({ browser }, 'por subir');
  await says(browser, 'Por subir');
  assert.doesNotMatch(await words(browser), /Copia: revisar|No se ha podido/);
});

test('«Poner al día» while a part is being saved does not stop the window', async (t) => {
  const hold = holdSaveOf('part-2.md');
  t.after(() => hold.dispose());
  const { browser } = await device(t, { env: hold.env });
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await typeAtEnd(browser, -1, ' Theo no dijo nada.', { gap: 30 });
  await hold.reached(1);
  try {
    const answered = browser.execute(() => void window.__TAURI_INTERNALS__.invoke('catch_up_cloud'))
      .then(() => browser.execute(() => 'the window answers'));
    assert.equal(await Promise.race([answered, sleep(4000).then(() => 'the window is stopped')]), 'the window answers');
  } finally {
    hold.releaseAll();
  }
});

test('no word of the copy says git, commit, push, pull or sincronizar', () => {
  const source = readFileSync(new URL('../../../ui/src/copy/cloud.ts', import.meta.url), 'utf8');
  const said = source.match(/'(?:[^'\\]|\\.)*'/g);
  assert.ok(said.length > 100);
  assert.deepEqual(said.filter((text) => /\bgit\b|commit|push|\bpull\b|sincroni/i.test(text)), []);
});

test('E120 · changes that cannot be read are said, never taken for none, and can be read again', async (t) => {
  const { browser } = await device(t);
  await refuseAll(browser, 'cloud_changes');
  await openPage(browser);
  await says(browser, 'No se han podido leer los cambios.');
  assert.ok(!(await words(browser)).includes('Todavía no hay cambios'));
  await answerAgain(browser);
  await click(browser, 'Volver a intentarlo');
  await eventually(() => words(browser), (all) => !all.includes('No se han podido leer los cambios.'), { message: 'the list read again' });
});
