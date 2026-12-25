import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { holdSaveOf } from '../support/hold-rename.mjs';
import { watchListenNetwork } from '../support/listen-network.mjs';
import { INDEX } from '../support/mentions.mjs';
import { pressReview, pressInPanel, waitForResult } from '../support/norm.mjs';
import { PART_2 } from '../support/paths.mjs';
import { editInput } from '../support/roots.mjs';
import { bytes, git, snapshot, snapshotDiff } from '../support/space.mjs';
import { BODY, FIRST, MATCHING, SETTINGS, WORD, openSpellingPart, openSpellingSettings, spellingApp, spellingSpace, waitForMarks, writeDictionary } from '../support/spelling.mjs';
import { closeWork, eventually, page, waitForLibrary } from '../support/ui.mjs';
import { showText } from '../support/document-views.mjs';

test('spelling-1 · root matching keeps accents and word boundaries and accepts decomposed aliases', async (t) => {
  const space = spellingSpace(t, `${MATCHING}\n\n${WORD}.\n`);
  const { browser } = await spellingApp(t, space);
  await openSpellingPart(browser);
  await waitForMarks(browser, ['vigia', 'Iriszal', WORD]);
  assert.equal(await browser.execute(() => document.querySelector('.vv-prose[contenteditable]').spellcheck), false);
});

test('spelling-1 and spelling-2 · a check after a disk change updates earlier occurrences too', async (t) => {
  const space = spellingSpace(t);
  const { browser } = await spellingApp(t, space);
  await openSpellingPart(browser);
  await waitForMarks(browser, [WORD, WORD]);
  const root = 'tidewater/roots/characters/iris-calloway.md';
  writeFileSync(path.join(space, root), bytes(space, root).toString().replace('La vigía', WORD));
  await page(browser, 'selectBetween', '—Sí', 0, '—Sí', 0);
  await browser.execute(() => document.execCommand('insertText', false, '🪶 '));
  await waitForMarks(browser, ['vigía']);
  writeFileSync(path.join(space, root), bytes(space, root).toString().replace(WORD, 'La vigía'));
  await page(browser, 'selectBetween', '—Sí', 0, '—Sí', 0);
  await browser.execute(() => document.execCommand('insertText', false, '🪶 '));
  await waitForMarks(browser, [WORD, WORD]);
  writeDictionary(space, [WORD]);
  await page(browser, 'selectBetween', '—Sí', 0, '—Sí', 0);
  await browser.execute(() => document.execCommand('insertText', false, '🪶 '));
  await waitForMarks(browser, []);
});

test('spelling-2 · adding from a mark versions the word and accepts it everywhere after reopening', async (t) => {
  const other = 'tristessazz';
  const space = spellingSpace(t, `${BODY}\n${other}.\n`);
  const before = bytes(space, PART_2);
  const app = await spellingApp(t, space, { env: { VIVARIUM_DEBUG_VERSION_PAUSE_MS: '100' } });
  const { browser } = app;
  await openSpellingPart(browser);
  await waitForMarks(browser, [WORD, WORD, other]);
  await browser.execute(() => document.querySelector('[data-spelling]').dispatchEvent(new MouseEvent('contextmenu', {
    bubbles: true, cancelable: true, button: 2,
  })));
  await page(browser, 'click', 'Añadir al diccionario propio');
  await waitForMarks(browser, [other]);
  await eventually(() => git(space, 'ls-tree', 'HEAD', SETTINGS), Boolean);
  assert.ok(JSON.parse(git(space, 'show', `HEAD:${SETTINGS}`)).spelling.words.includes(WORD));
  assert.deepEqual(bytes(space, PART_2), before);
  await app.close();

  const reopened = await spellingApp(t, space);
  await openSpellingPart(reopened.browser);
  await waitForMarks(reopened.browser, [other]);

  // The settings section edits the same dictionary as the context menu.
  await closeWork(reopened.browser);
  await openSpellingSettings(reopened.browser);
  await page(reopened.browser, 'click', `Quitar ${WORD}`, 'editor');
  await eventually(() => page(reopened.browser, 'find', `Quitar ${WORD}`, 'editor'), (hits) => hits.length === 0);
  await editInput(reopened.browser, 'ki-input[name="word"]', WORD);
  // «Añadir» is unavailable while the removal is still being saved: pressing it earlier does nothing.
  await eventually(() => page(reopened.browser, 'isDisabled', 'Añadir', 'editor'), (disabled) => disabled === false, { message: 'the add button free again' });
  await page(reopened.browser, 'click', 'Añadir', 'editor');
  await eventually(() => page(reopened.browser, 'find', `Quitar ${WORD}`, 'editor'), (hits) => hits.length > 0);
});

test('spelling-3 · marks follow UTF-16 edits while autosave keeps the other bytes', async (t) => {
  const space = spellingSpace(t);
  const before = bytes(space, PART_2);
  const { browser } = await spellingApp(t, space);
  await openSpellingPart(browser);
  await waitForMarks(browser, [WORD, WORD]);
  assert.deepEqual(bytes(space, PART_2), before);
  const edit = async (target, start, end, value) => {
    await page(browser, 'selectBetween', target, start, target, end);
    return browser.execute((value) => {
      const inserted = document.execCommand('insertText', false, value);
      const shown = () => document.querySelectorAll('[data-spelling]')[0]?.closest('p')?.textContent;
      const immediate = shown();
      return new Promise((resolve) => setTimeout(() => resolve({ inserted, immediate, nextTask: shown() }), 0));
    }, value);
  };
  assert.deepEqual(await edit('—Sí', 0, 0, '🪶 '), {
    inserted: true, immediate: '🪶 —Sí, 🪶 una tristesa.', nextTask: '🪶 —Sí, 🪶 una tristesa.',
  });
  await edit(WORD, 0, WORD.length, 'tristeza');
  await waitForMarks(browser, [WORD]);
  const after = before.toString().replace(BODY, BODY.replace('—Sí', '🪶 —Sí').replace(WORD, 'tristeza'));
  await eventually(() => bytes(space, PART_2).toString(), (text) => text === after);
  assert.ok(after.includes(FIRST));
});

test('spelling-3 · the norm panel keeps spelling marks and their menu available', async (t) => {
  const space = spellingSpace(t, `Una "${WORD}".\n`);
  const { browser } = await spellingApp(t, space);
  await openSpellingPart(browser);
  await waitForMarks(browser, [WORD]);
  await pressReview(browser);
  // Since 24 December 2026 the dashes and quotes are one counted row of «Revisar».
  assert.equal((await waitForResult(browser)).slips, 1);
  // design/canvas/Comprobar.dc.html:36 draws the misspelling underlined beside the open panel.
  await waitForMarks(browser, [WORD]);
  await browser.execute(() => document.querySelector('[data-spelling]').dispatchEvent(new MouseEvent('contextmenu', {
    bubbles: true, cancelable: true, button: 2,
  })));
  await eventually(() => page(browser, 'find', 'Añadir al diccionario propio'), (hits) => hits.length > 0);
  await page(browser, 'selectBetween', 'Una', 0, 'Una', 0);
  await browser.execute(() => document.execCommand('insertText', false, '🪶 '));
  await pressInPanel(browser, 'Cerrar y volver al chat');
  await waitForMarks(browser, [WORD]);
});

test('spelling-2 · a dictionary receipt preserves the next word entered during the save', async (t) => {
  const space = spellingSpace(t);
  writeDictionary(space, []);
  const hold = holdSaveOf(path.basename(SETTINGS));
  const input = 'ki-input[name="word"]';
  const app = await spellingApp(t, space, { env: hold.env });
  try {
    await openSpellingSettings(app.browser);
    await editInput(app.browser, input, WORD);
    await page(app.browser, 'click', 'Añadir', 'editor');
    await hold.reached();
    await editInput(app.browser, input, 'caleta');
    hold.releaseAll();
    await eventually(() => page(app.browser, 'find', `Quitar ${WORD}`, 'editor'), (hits) => hits.length > 0);
    assert.equal(await app.browser.execute((selector) => document.querySelector(selector).value, input), 'caleta');
  } finally {
    hold.releaseAll();
    await app.close();
    hold.dispose();
  }
});

test('spelling-4 · Settings versions each toggle and the preference survives a restart', async (t) => {
  const space = spellingSpace(t, `${FIRST}\n\n${WORD}.\n`);
  const launch = () => spellingApp(t, space, { env: { VIVARIUM_DEBUG_VERSION_PAUSE_MS: '100' } });
  const check = async ({ browser }, enabled) => {
    await openSpellingPart(browser);
    await eventually(() => page(browser, 'shownText', 'statusBar'),
      (text) => text.includes(enabled ? '1 falta' : 'Ortografía desactivada'));
    await waitForMarks(browser, enabled ? [WORD] : []);
  };
  let app = await launch();
  await check(app, true);
  for (const enabled of [false, true]) {
    await closeWork(app.browser);
    await openSpellingSettings(app.browser);
    await app.browser.switchToWindow('main');
    await openSpellingPart(app.browser);
    await app.browser.switchToWindow('settings');
    await page(app.browser, 'click', 'Revisar ortografía al escribir', 'editor');
    await eventually(() => git(space, 'ls-tree', 'HEAD', SETTINGS) &&
      JSON.parse(git(space, 'show', `HEAD:${SETTINGS}`)).spelling.enabled === enabled, Boolean);
    await app.browser.switchToWindow('main');
    await eventually(() => page(app.browser, 'shownText', 'statusBar'),
      (text) => text.includes(enabled ? '1 falta' : 'Ortografía desactivada'));
    await waitForMarks(app.browser, enabled ? [WORD] : []);
    await app.close();
    app = await launch();
    await check(app, enabled);
  }
});

test('spelling-5 · the macOS Spanish checker uses no network and writes no author files', async (t) => {
  const word = 'tristessazz';
  const network = watchListenNetwork(t);
  const space = spellingSpace(t, `Pingüino y acción. Una ${word}.\n`, false);
  const { browser, home } = await spellingApp(t, space, {
    sandbox: network.sandbox, env: { ...network.env, VIVARIUM_DEBUG_SPELLING: '' },
  });
  const before = snapshot(space);
  await network.start(browser);
  await openSpellingPart(browser, word);
  await waitForMarks(browser, [word], { timeout: 45_000 });
  await network.assertQuiet(browser, { outboundOnly: true, startupShell: path.join(home, 'login-shell') });
  // mentions-6 rebuilds the derived cache when the work opens. spelling-5 still checks every author file.
  const cacheAdditions = new Set([`added ${INDEX}`, `added ${path.posix.dirname(INDEX)}/`]);
  const changes = snapshotDiff(before, snapshot(space)).split('\n').filter((change) => !cacheAdditions.has(change));
  assert.equal(changes.join('\n'), '');
});

// backlog docs-guide-spelling-no-work: the guide is a document of the author space, so it is spelt with no work open too.
test('spelling-3 · the practice guide opened from the library, with no work open, underlines what is misspelt as any document does', async (t) => {
  const space = spellingSpace(t);
  mkdirSync(path.join(space, 'practice'), { recursive: true });
  writeFileSync(path.join(space, 'practice/narrative-guide.md'), `# Sí\n\nUna ${WORD}.\n`);
  git(space, 'add', '-A');
  git(space, 'commit', '-qm', 'A guide with a misspelt word');
  const { browser } = await spellingApp(t, space);
  await waitForLibrary(browser);
  await page(browser, 'click', 'Guía de práctica', 'titleBar');
  // P19: the guide opens in its Vista; this check works in its text, which «Texto» shows.
  await showText(browser);
  await eventually(() => browser.execute(() => document.querySelector('vv-practice .ProseMirror')?.textContent ?? ''), (text) => text.includes(WORD), { message: 'the guide' });
  assert.equal(await browser.execute(() => Boolean(document.querySelector('vv-workspace, vv-title-trail'))), false, 'no work is open');
  await waitForMarks(browser, [WORD]);
});
