// gdd:spelling-suggestions-1, spelling-suggestions-2, spelling-suggestions-3, spelling-ignore-1, spelling-create-root-1
// Owner decision of 2026-12-11: every feature the design canvas draws belongs to the first version, so the spelling menu
// offers guesses and «Ignorar en este árbol» (corrects spelling-6, which drew only the dictionary action). Since 24 December 2026
// (E81, ClicDerechoEstados) they stand over the five actions of every text, and a root is made of a word the dictionary does not have.
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { IGNORED, SETTINGS, languageApp, languageSpace, openPart, openSpellingMenu } from '../support/language.mjs';
import { PART_2 } from '../support/paths.mjs';
import { bytes, snapshot, snapshotDiff } from '../support/space.mjs';
import { markedWords, waitForMarks } from '../support/spelling.mjs';
import { eventually, page } from '../support/ui.mjs';

const ACTIONS = ['Añadir al diccionario propio', 'Ignorar en este árbol'];

test('spelling-suggestions-1 · the menu lists the guesses above the two actions, with the first one ready', async (t) => {
  const space = languageSpace(t, 'con una tristesa que no era suya.\n');
  const { browser } = await languageApp(t, space);
  await openPart(browser, 'tristesa');
  await waitForMarks(browser, ['tristesa']);
  const rows = await openSpellingMenu(browser);
  assert.deepEqual(rows.map((row) => row.text), ['tristeza', 'tristes', ...ACTIONS]);
  assert.deepEqual(rows.map((row) => row.active), [true, false, false, false]);
});

test('spelling-suggestions-2 · a word with no guess shows only the two actions', async (t) => {
  const space = languageSpace(t, 'Una qxzvbn.\n');
  const { browser } = await languageApp(t, space);
  await openPart(browser, 'qxzvbn');
  await waitForMarks(browser, ['qxzvbn']);
  const rows = await openSpellingMenu(browser);
  assert.deepEqual(rows.map((row) => row.text), ACTIONS);
});

test('spelling-suggestions-3 · a guess replaces the word in one undoable step and keeps its capital', async (t) => {
  const space = languageSpace(t, 'Tristesa llegó.\n\nOtra tristesa.\n');
  const before = bytes(space, PART_2).toString();
  const { browser } = await languageApp(t, space);
  await openPart(browser, 'Tristesa');
  await waitForMarks(browser, ['Tristesa', 'tristesa']);
  assert.deepEqual((await openSpellingMenu(browser)).slice(0, 2).map((row) => row.text), ['Tristeza', 'Tristes']);
  await page(browser, 'click', 'Tristeza');
  await waitForMarks(browser, ['tristesa']);
  assert.ok((await page(browser, 'shownText', 'editor')).includes('Tristeza llegó.'));
  await eventually(() => bytes(space, PART_2).toString(), (text) => text === before.replace('Tristesa llegó.', 'Tristeza llegó.'));
  await page(browser, 'shortcut', 'z');
  await waitForMarks(browser, ['Tristesa', 'tristesa']);
  await eventually(() => bytes(space, PART_2).toString(), (text) => text === before);
});

test('spelling-ignore-1 · «Ignorar en este árbol» leaves the word alone in this work, not in the space dictionary', async (t) => {
  const space = languageSpace(t, 'Una tristesa y otra tristesa, y una zzorra.\n');
  const first = await languageApp(t, space);
  await openPart(first.browser, 'zzorra');
  await waitForMarks(first.browser, ['tristesa', 'tristesa', 'zzorra']);
  const before = snapshot(space);
  assert.ok((await openSpellingMenu(first.browser)).some((row) => row.text === 'Ignorar en este árbol'));
  await page(first.browser, 'click', 'Ignorar en este árbol');
  await waitForMarks(first.browser, ['zzorra']);
  await eventually(() => existsSync(path.join(space, IGNORED)), Boolean, { message: 'the work keeping the word' });
  assert.deepEqual(JSON.parse(bytes(space, IGNORED).toString()).words, ['tristesa']);
  assert.ok(!existsSync(path.join(space, SETTINGS)), 'the space dictionary was not written');
  assert.equal(snapshotDiff(before, snapshot(space)).split('\n').filter((line) => !line.includes('/.vivarium/')).join('\n'), '', 'only the work\'s own file changed');
  await first.close();

  const reopened = await languageApp(t, space);
  await openPart(reopened.browser, 'zzorra');
  await waitForMarks(reopened.browser, ['zzorra']);
  assert.deepEqual(await markedWords(reopened.browser), ['zzorra']);
});
