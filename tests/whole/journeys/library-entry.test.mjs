// gdd:library-1, library-2, library-3, library-4, library-5, library-6, library-7, library-8
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { seedDate } from '../support/appearance.mjs';
import {
  GUIDE, NOW_GUIDE, VERSIONS_BODY, deliveryLine, removeAll, spaceInsideRepository, unversionedSpace,
  versionsCard, waitForVersionsCard, writeGuide,
} from '../support/library-entry.mjs';
import { authorSession, click, existingSpace, welcome } from '../support/new-tree.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { git, makeSpace, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const PART_3 = `${CHAPTER_5}/part-3.md`;

/** A third part of chapter 5, still a draft, so a tree can hold two planned deliveries. */
function addDraftPart(space) {
  const source = readFileSync(path.join(space, PART_2), 'utf8').replace('x-vivarium-order: 2', 'x-vivarium-order: 3');
  writeFileSync(path.join(space, PART_3), source);
}

test('library-1 · «Permitir» starts the versions inside the folder and nothing else changes', async (t) => {
  const space = unversionedSpace();
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  const card = await waitForVersionsCard(app.browser);
  assert.equal(card.title, `Guardar versiones en ${path.basename(space)}`);
  assert.equal(card.body, VERSIONS_BODY);
  assert.deepEqual(card.buttons, ['Permitir', 'Ahora no']);
  assert.equal(existsSync(path.join(space, '.git')), false);
  const before = snapshot(space);
  await page(app.browser, 'click', 'Permitir', 'library');
  await eventually(() => versionsCard(app.browser), (now) => now === null, { message: 'the question gone' });
  assert.equal(git(space, 'rev-parse', '--show-toplevel').trim(), realpathSync(space));
  assert.equal(snapshotDiff(before, snapshot(space)), '', 'the author\'s files are as they were');
});

test('library-2 · «Ahora no» is kept in the space settings and nothing asks again', async (t) => {
  const space = unversionedSpace();
  t.after(() => removeSpace(space));
  let app = await launchApp(space);
  t.after(() => app?.close());
  await waitForVersionsCard(app.browser);
  await page(app.browser, 'click', 'Ahora no', 'library');
  await eventually(() => versionsCard(app.browser), (now) => now === null, { message: 'the question gone' });
  assert.equal(existsSync(path.join(space, '.git')), false);
  assert.equal(JSON.parse(readFileSync(path.join(space, '.vivarium/space.json'), 'utf8')).versions, 'declined');
  await app.close();
  app = await launchApp(space);
  await waitForLibrary(app.browser);
  assert.equal(await versionsCard(app.browser), null, 'a second launch does not ask again');
});

test('library-3 · saying no in the first-run wizard is not asked again, and the folder is not written to', async (t) => {
  const folder = makeSpace({ from: 'plain-notes', gitRepo: false });
  t.after(() => removeSpace(folder));
  const session = authorSession();
  t.after(() => session.close());
  const before = snapshot(folder, { skipGit: false });
  const app = await session.launch(folder);
  t.after(() => app.close());
  await welcome(app.browser);
  await existingSpace(app.browser);
  await eventually(() => page(app.browser, 'find', 'Aún no hay árboles', 'library'), (hits) => hits.length > 0);
  assert.equal(await versionsCard(app.browser), null);
  assert.deepEqual(snapshot(folder, { skipGit: false }), before);
});

test('library-4 · a repository that cannot be made says so and changes nothing', async (t) => {
  const { outer, space } = spaceInsideRepository();
  t.after(() => removeAll(outer));
  const app = await launchApp(space);
  t.after(() => app.close());
  await waitForVersionsCard(app.browser);
  const before = snapshot(space);
  await page(app.browser, 'click', 'Permitir', 'library');
  const card = await eventually(() => versionsCard(app.browser), (now) => now?.body.includes('No se ha podido empezar'), { message: 'the calm error' });
  assert.match(card.body, /No se ha tocado nada de tu carpeta\.$/);
  assert.deepEqual(card.buttons, ['Permitir', 'Ahora no']);
  assert.equal(existsSync(path.join(space, '.git')), false);
  assert.equal(snapshotDiff(before, snapshot(space)), '');
});

// 13 December decision, PropBiblioteca: no list of deliveries in the library; the card of the tree says its next one.
test('library-5 · the card of the tree says its next planned day, and a day that has passed looks like any other', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  addDraftPart(space);
  seedDate(space, '2031-12-12');
  seedDate(space, '2025-12-05', PART_3);
  const app = await launchApp(space);
  t.after(() => app.close());
  await waitForLibrary(app.browser);
  const passed = await eventually(() => deliveryLine(app.browser), Boolean, { message: 'the card\'s next delivery' });
  assert.equal(passed.text, 'Próxima entrega prevista: vie 5 dic', 'the earlier of the two planned days, in short');
  // The same part planned for a day to come: the line reads and looks the same.
  writeFileSync(path.join(space, PART_3), readFileSync(path.join(space, PART_3), 'utf8').replace('x-vivarium-planned: "2025-12-05"', 'x-vivarium-planned: "2031-12-05"'));
  const coming = await eventually(() => deliveryLine(app.browser), (line) => line !== null && line.text === 'Próxima entrega prevista: vie 5 dic', { message: 'the day to come' });
  assert.equal(coming.look, passed.look, 'a day that has passed has the same color and type as one to come');
  const words = await page(app.browser, 'shownText', 'library');
  assert.doesNotMatch(words, /Próximas entregas|retraso|cuenta atrás|vencid|días para/i);
  assert.equal(await app.browser.execute(() => document.querySelector('vv-library .upcoming')), null, 'no list of deliveries');
});

test('library-6 · a tree with no planned day has no delivery line on its card', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await waitForLibrary(app.browser);
  await eventually(() => app.browser.execute(() => Boolean(document.querySelector('vv-library vv-tree-card .featured'))), Boolean, { message: 'the card of the tree' });
  assert.equal(await deliveryLine(app.browser), null);
  assert.doesNotMatch(await page(app.browser, 'shownText', 'library'), /Próxima entrega prevista|Próximas entregas/);
});

test('library-7 · the header button opens the practice guide on its screen, and holds what is being practised', async (t) => {
  const home = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-opener-')));
  t.after(() => rmSync(home, { recursive: true, force: true }));
  const space = makeSpace({ root: home });
  t.after(() => removeSpace(space));
  writeGuide(space, NOW_GUIDE);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Guide');
  const env = { HOME: home };
  const app = await launchApp(space, { env });
  t.after(() => app.close());
  await waitForLibrary(app.browser);
  const button = () => app.browser.execute(() => {
    const found = [...document.querySelectorAll('vv-library header ki-button')].find((item) => item.textContent.includes('Guía de práctica'));
    return found ? found.getAttribute('title') : null;
  });
  assert.equal(await eventually(button, (title) => title !== null, { message: 'the guide button' }), 'Ahora: subtexto en el diálogo');
  assert.equal((await page(app.browser, 'find', 'Guía de práctica', 'titleBar')).length, 1);
  assert.equal(await app.browser.execute(() => [...document.querySelectorAll('vv-library ki-list-item')].filter((item) => item.textContent.includes('Guía de práctica')).length), 0, 'the guide is no longer a row of the library');
  const before = snapshot(space);
  await page(app.browser, 'click', 'Guía de práctica', 'titleBar');
  await eventually(() => app.browser.execute(() => document.querySelector('vv-practice .ProseMirror')?.textContent ?? ''), (text) => text.includes('subtexto en el diálogo'), { message: 'the guide on its own screen' });
  assert.deepEqual(snapshot(space), before, 'opening the guide writes nothing');
});

test('library-8 · with no guide the library offers none', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await waitForLibrary(app.browser);
  await new Promise((resolve) => setTimeout(resolve, 1_000));
  assert.deepEqual(await page(app.browser, 'find', 'Guía de práctica', null), []);
});
