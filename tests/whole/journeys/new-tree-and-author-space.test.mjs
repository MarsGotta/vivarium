// gdd:space-1, gdd:space-2, gdd:space-3, gdd:space-4, gdd:space-5, gdd:space-6, gdd:space-7, gdd:space-8, gdd:space-9
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, renameSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { answer, askToClose, KEEP_WRITING, stillOpen, waitForQuestion } from '../support/forms.mjs';
import { authorSession, click, existingSpace, sendIdea, title, treeDetails, typeIn, welcome } from '../support/new-tree.mjs';
import { git, makeSpace, removeSpace, snapshot, snapshotDiff, text } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

test('space-1, space-2, space-8 · choose an existing folder read-only and remember it', async () => {
  const folder = makeSpace({ from: 'plain-notes', gitRepo: false });
  const override = makeSpace();
  const session = authorSession();
  const before = snapshot(folder, { skipGit: false });
  let app;
  try {
    app = await session.launch(folder);
    await waitForText(app.browser, 'La IA propone');
    await waitForText(app.browser, 'Sin contadores, rachas');
    await welcome(app.browser);
    await existingSpace(app.browser);
    await waitForText(app.browser, 'Aún no hay árboles');
    await waitForText(app.browser, folder);
    assert.deepEqual(snapshot(folder, { skipGit: false }), before);
    await app.close();
    app = await session.launch(folder, override);
    await waitForLibrary(app.browser);
    await app.close();
    app = await session.launch(folder);
    await waitForText(app.browser, folder);
    assert.deepEqual(snapshot(folder, { skipGit: false }), before);
  } finally {
    await app?.close();
    session.close();
    removeSpace(folder);
    removeSpace(override);
  }
});

test('space-3, space-5, space-6 · start versions and create only the accepted roots', async () => {
  const parent = makeSpace({ from: 'plain-notes', gitRepo: false });
  const space = path.join(parent, 'Mar');
  const work = 'las-noches-largas';
  const session = authorSession('connected');
  let app;
  try {
    app = await session.launch(parent);
    await welcome(app.browser, true);
    await click(app.browser, 'Cambiar…');
    await typeIn(app.browser, 'vv-author-space ki-input', 'Mar');
    assert.equal(existsSync(space), false);
    assert.equal(await app.browser.execute(() => document.querySelector('vv-author-space ki-checkbox').checked), true);
    await click(app.browser, 'Crear el espacio');
    await waitForText(app.browser, 'Aún no hay árboles');
    assert.equal(git(space, 'rev-parse', '--show-toplevel').trim(), space);
    assert.equal(git(space, 'status', '--porcelain'), '');
    await treeDetails(app.browser);
    await click(app.browser, 'Novela por capítulos');
    await click(app.browser, 'Continuar a la conversación');
    await sendIdea(app.browser);
    assert.equal(existsSync(path.join(space, work)), false);
    await click(app.browser, 'Aceptar');
    await click(app.browser, 'Descartar');
    await click(app.browser, 'Guardar y seguir luego');
    await waitForText(app.browser, 'Retomar la conversación');
    await app.close();
    app = await session.launch(parent);
    await click(app.browser, 'Retomar la conversación');
    await click(app.browser, 'Crear el árbol');
    await waitForLibrary(app.browser, title);
    assert.match(text(space, `${work}/index.md`), /x-vivarium-form: "novel"/);
    assert.match(text(space, `${work}/zeed.md`), /faro automatizado/);
    assert.match(text(space, `${work}/roots/characters/la-abuela.md`), /Farera jubilada/);
    assert.equal(existsSync(path.join(space, work, 'roots/characters/la-nieta.md')), false);
    assert.equal(existsSync(path.join(space, work, '.git')), false);
    assert.match(git(space, 'show', `HEAD:${work}/zeed.md`), /faro automatizado/);
    const decisions = text(space, `${work}/.vivarium/decisions.jsonl`).trim().split('\n').map(JSON.parse);
    assert.deepEqual(decisions.map(({ kind }) => kind), ['acceptNewRoot', 'discardNewRoot']);
  } finally {
    await app?.close();
    session.close();
    removeSpace(parent);
  }
});

test('space-6 · a message she wrote and had not sent is still there when she takes up the conversation she left for later', async () => {
  const space = makeSpace();
  const session = authorSession('connected');
  const unsent = 'Y la marea no baja nunca.';
  const field = (browser) => browser.execute(() => document.querySelector('vv-new-tree .conversation ki-prompt-input')?.value ?? null);
  let app;
  try {
    app = await session.launch(space, space);
    await waitForLibrary(app.browser);
    await treeDetails(app.browser);
    await click(app.browser, 'Continuar a la conversación');
    await sendIdea(app.browser);
    await typeIn(app.browser, 'vv-new-tree .conversation ki-prompt-input', unsent);
    await click(app.browser, 'Guardar y seguir luego');
    await click(app.browser, 'Retomar la conversación');
    await eventually(() => field(app.browser), (words) => words === unsent, { message: 'the message in its field' });
  } finally {
    await app?.close();
    session.close();
    removeSpace(space);
  }
});

const UNSENT = 'Y la marea no baja nunca.';

/** A new tree left for later with a message she had not sent. */
async function leftUnsent(browser) {
  await waitForLibrary(browser);
  await treeDetails(browser);
  await click(browser, 'Continuar a la conversación');
  await sendIdea(browser);
  await typeIn(browser, 'vv-new-tree .conversation ki-prompt-input', UNSENT);
  await click(browser, 'Guardar y seguir luego');
}

const savedDrafts = (browser) => browser.execute(() => document.querySelectorAll('vv-library .saved-draft').length);

test('space-6 · a conversation left for later and then discarded is not asked about on closing', async () => {
  const space = makeSpace();
  const session = authorSession('connected');
  let app;
  try {
    app = await session.launch(space, space);
    await leftUnsent(app.browser);
    // The conversation has a «Descartar» of its own for each root: the library's is waited for.
    await waitForText(app.browser, 'Retomar la conversación');
    await click(app.browser, 'Descartar');
    await eventually(() => savedDrafts(app.browser), (count) => count === 0, { message: 'the draft gone' });
    await askToClose(app.browser);
    await eventually(() => stillOpen(app), (open) => !open, { message: 'the app closed, with no question', timeout: 15_000 });
  } finally {
    await app?.close();
    session.close();
    removeSpace(space);
  }
});

test('space-6 · staying after a quit leaves the library with the tree whose conversation was kept, not an empty page', async () => {
  const space = makeSpace();
  const session = authorSession('connected');
  let app;
  try {
    app = await session.launch(space, space);
    await leftUnsent(app.browser);
    // Another one, open in its conversation: closing keeps it, and the message of the first is still to be asked about.
    await treeDetails(app.browser, 'Otra travesía');
    await click(app.browser, 'Continuar a la conversación');
    await sendIdea(app.browser);
    await askToClose(app.browser);
    await waitForQuestion(app.browser);
    await answer(app.browser, KEEP_WRITING);
    await eventually(() => savedDrafts(app.browser), (count) => count === 2, { message: 'the two trees left for later, in the library' });
    assert.ok(stillOpen(app));
  } finally {
    await app?.close();
    session.close();
    removeSpace(space);
  }
});

// E16, E78 (24 December 2026): what changed outside is told in the tree, once it is open (outside-files); the library does not say it.
test('space-4, space-9 · keep existing bytes and remember missing trees', async () => {
  const space = makeSpace();
  const displaced = makeSpace({ from: 'plain-notes', gitRepo: false });
  const session = authorSession();
  let app;
  try {
    writeFileSync(path.join(space, 'personal.txt'), 'Keep these bytes.\r\n');
    mkdirSync(path.join(space, 'ocupado'));
    const before = snapshot(space);
    app = await session.launch(space, space);
    await waitForLibrary(app.browser);
    await treeDetails(app.browser, 'Ocupado');
    await click(app.browser, 'Continuar');
    await click(app.browser, 'Crear el árbol');
    await waitForText(app.browser, 'Ya existe una carpeta');
    assert.equal(snapshotDiff(before, snapshot(space)), '');
    await click(app.browser, 'Cancelar');
    await treeDetails(app.browser);
    await click(app.browser, 'Continuar');
    await click(app.browser, 'Crear el árbol');
    await waitForLibrary(app.browser, title);
    assert.equal(text(space, 'las-noches-largas/zeed.md').split('---').at(-1).trim(), '');
    const paths = git(space, 'diff-tree', '--no-commit-id', '--name-only', '-r', 'HEAD').trim().split('\n');
    assert.ok(paths.length > 1 && paths.every((name) => name.startsWith('las-noches-largas/')));
    writeFileSync(path.join(space, 'las-noches-largas/zeed.md'), '---\ntype: Zeed\n---\n\nOutside.');
    renameSync(path.join(space, 'tidewater'), path.join(displaced, 'tidewater'));
    await waitForText(app.browser, 'No encontramos su carpeta');
    assert.equal(text(space, 'personal.txt'), 'Keep these bytes.\r\n');
  } finally {
    await app?.close();
    session.close();
    removeSpace(space);
    removeSpace(displaced);
  }
});
