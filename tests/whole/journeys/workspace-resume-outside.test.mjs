// gdd:resume-dismiss-1, resume-dismiss-2, outside-both-1, outside-both-2, named-version-1, named-version-2, named-version-3,
// named-version-4, close-draft-1 — Hiding «Dónde estamos», naming a version, closing the cycle of a draft, and keeping both
// versions when a file changes outside Vivarium.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { renameSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { PART_2 } from '../support/paths.mjs';
import { NOW, TEXT, commitAt, at, chooseWork, launchAt, prepareSpace, waitForOffer, waitForSection, writeWhereWeAre, touch, WHERE, CLOSE_PART_2 } from '../support/resume.mjs';
import { bytes, makeSpace, removeSpace, replaceLastParagraph, snapshot } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, pressSpaceCrumb, typeAtEnd } from '../support/ui.mjs';
import { chooseVersionsTab } from '../support/versions.mjs';
import { branchDialog, typeInDialog } from '../support/workspace-shell.mjs';

const words0 = (words) => words.find((word) => /^Seguir en /.test(word));
const subjects = (space) => execFileSync('git', ['log', '--format=%s'], { cwd: space, encoding: 'utf8' }).split('\n').filter(Boolean);

async function openPart2(browser) {
  await openWork(browser);
  await expandAll(browser);
  return openBranch(browser, 'Parte (II)');
}

async function openMoreActions(browser) {
  await page(browser, 'click', 'Más acciones del ciclo', 'titleBar');
  return eventually(() => page(browser, 'shownWords', null), (words) => words.includes('Copiar el texto para publicar'), { message: 'the cycle menu' });
}

test('resume-dismiss-1 and resume-dismiss-2 · «Ocultar» puts «Dónde estamos» away for the work that is open, and the next opening shows it again', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT);
  commitAt(space, CLOSE_PART_2, at(9, 20, 5));
  touch(space, WHERE, at(9, 20, 5));
  const before = snapshot(space);
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await chooseWork(browser);
    await waitForSection(browser, TEXT, { message: 'the section with the text the close saved' });
    await waitForOffer(browser, TEXT, { message: 'the offer to follow' });
    await page(browser, 'click', 'Ocultar', 'editor');
    await eventually(() => page(browser, 'shownWords', 'editor'), (words) => !words.includes(TEXT) && words.some((word) => /^Seguir en /.test(word)), { message: '«Dónde estamos» gone, the offer still there' });
    assert.deepEqual(snapshot(space), before, 'hiding writes nothing');
    await page(browser, 'click', words0(await page(browser, 'shownWords', 'editor')), 'editor');
    await pressSpaceCrumb(browser);
    await chooseWork(browser);
    await waitForSection(browser, TEXT, { message: 'resume-dismiss-2: the section again on the next opening' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('named-version-1, named-version-2 and named-version-3 · the cycle menu names a version of the branch, with ⌥⌘S, and the history keeps it', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openPart2(browser);
    const original = bytes(space, PART_2);
    const words = await openMoreActions(browser);
    assert.ok(words.includes('Guardar versión con nombre…') && words.includes('⌥⌘S'), `the menu offers it with its shortcut: ${words.join(' | ')}`);
    assert.ok(words.indexOf('Cerrar ciclo…') < words.indexOf('Guardar versión con nombre…'), '«Cerrar ciclo…» comes first');
    await page(browser, 'click', 'Guardar versión con nombre…', null);
    const dialog = await eventually(() => branchDialog(browser), (found) => found?.kind === 'named', { message: 'the question for the name' });
    assert.match(dialog.text, /Guardar versión con nombre/);
    const field = await browser.execute(() => document.querySelector('dialog[data-branch-dialog] ki-input').value);
    assert.equal(field, 'Versión de Parte (II)', 'the name is ready in the field');
    await typeInDialog(browser, 'Antes del cambio del muelle');
    await page(browser, 'click', 'Guardar versión', 'dialog');
    await eventually(() => subjects(space), (list) => list.includes('Versión con nombre: Antes del cambio del muelle'), { message: 'the version in the history' });
    assert.deepEqual(bytes(space, PART_2), original, 'the text is the same bytes');
    await chooseVersionsTab(browser);
    const listed = await eventually(() => page(browser, 'shownWords', 'panel'), (list) => list.includes('Antes del cambio del muelle'), { message: 'the Versions tab listing the name' });
    assert.ok(listed.some((word) => /con nombre/.test(word)) || listed.includes('Antes del cambio del muelle'));

    await browser.execute(() => document.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyS', key: 'ß', altKey: true, metaKey: true, bubbles: true, cancelable: true })));
    await eventually(() => branchDialog(browser), (found) => found?.kind === 'named', { message: 'the same question from ⌥⌘S' });
    await typeInDialog(browser, 'antes del CAMBIO del muelle');
    await page(browser, 'click', 'Guardar versión', 'dialog');
    const taken = await eventually(() => branchDialog(browser), (found) => found && /Ya hay una versión con ese nombre/.test(found.text), { message: 'named-version-4: the name already used' });
    assert.equal(taken.kind, 'named', 'the question stays open');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('named-version-4 · a space that keeps no versions does not offer to name one', async () => {
  const space = makeSpace({ gitRepo: false });
  const app = await launchApp(space);
  try {
    await openPart2(app.browser);
    const words = await openMoreActions(app.browser);
    assert.ok(!words.includes('Guardar versión con nombre…'), 'the menu does not offer it');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('close-draft-1 · a part that is not published can have its cycle closed, and the close says it is a draft', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openPart2(browser);
    const before = snapshot(space);
    const words = await openMoreActions(browser);
    assert.ok(words.includes('Cerrar ciclo…'), 'the menu offers to close the cycle of a draft');
    await page(browser, 'click', 'Cerrar ciclo…', null);
    await eventually(() => page(browser, 'shownWords', null), (list) => list.some((word) => word.includes('Parte (II) · borrador')), { message: 'the close saying the part is a draft' });
    await sleep(500);
    assert.deepEqual(snapshot(space), before, 'opening the close changes no file');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

const THEIRS = 'La marea subía.';
const MINE = 'Theo no dijo nada.';

function writeAsAnotherProgram(space, rel, content) {
  const file = path.join(space, rel);
  const temp = path.join(path.dirname(file), `.${path.basename(file)}.otro-programa~`);
  writeFileSync(temp, content);
  renameSync(temp, file);
}

test('outside-both-1 · what another program wrote is put in a version before it is reloaded', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openPart2(browser);
    await sleep(2500);
    const theirs = replaceLastParagraph(bytes(space, PART_2), THEIRS);
    writeAsAnotherProgram(space, PART_2, theirs);
    await eventually(() => page(browser, 'editor'), (shown) => shown.blocks.at(-1)?.text === THEIRS, { message: 'the editor showing what the other program wrote' });
    const versions = await eventually(() => subjects(space), (list) => list.includes('Cambio hecho fuera de Vivarium'), { message: 'the version of the outside change' });
    assert.ok(versions.length > 1);
    const held = execFileSync('git', ['show', `HEAD:${PART_2}`], { cwd: space, encoding: 'utf8' });
    assert.ok(held.includes(THEIRS), 'the version holds the other program\'s text');
    assert.deepEqual(bytes(space, PART_2), theirs, 'the file is what the other program wrote');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('outside-both-2 · with text typed and not saved, the question says both are kept, and the typed text is in a version', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openPart2(browser);
    await sleep(500);
    const original = bytes(space, PART_2);
    await typeAtEnd(browser, -1, ` ${MINE}`, { gap: 30 });
    const theirs = replaceLastParagraph(original, THEIRS);
    writeAsAnotherProgram(space, PART_2, theirs);
    const asked = await eventually(() => branchDialog(browser).then((dialog) => dialog ?? page(browser, 'shownWords', 'dialog').then((words) => (words?.length ? { text: words.join(' ') } : null))), Boolean, { message: 'the question' });
    assert.match(asked.text, /Las dos versiones se guardan; elige con cuál sigues\./);
    const list = await eventually(() => subjects(space), (found) => found.includes('Cambio hecho fuera de Vivarium') && found.includes('Tu texto sin guardar'), { message: 'both texts in versions' });
    assert.ok(list.length >= 3);
    assert.deepEqual(bytes(space, PART_2), theirs, 'the file is still what the other program wrote');
    await page(browser, 'click', 'Mantener la mía', 'dialog');
    await eventually(() => bytes(space, PART_2).toString('utf8'), (text) => text.includes(MINE), { message: 'the author\'s text written over it' });
    const outside = execFileSync('git', ['log', '--format=%H', '--grep', 'Cambio hecho fuera de Vivarium'], { cwd: space, encoding: 'utf8' }).trim().split('\n')[0];
    assert.ok(execFileSync('git', ['show', `${outside}:${PART_2}`], { cwd: space, encoding: 'utf8' }).includes(THEIRS), 'the other program\'s text is still in its version');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
