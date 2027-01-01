// gdd:look-1, look-2, look-3, look-4, look-5
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import {
  FRIDAY, HEADER_DATE, LIBRARY_DATE, SETTINGS_FILE, THEMES, openPart, openSettings,
  seedDate, waitForAppearance, withSeededDate,
} from '../support/appearance.mjs';
import { assertSameBytes } from '../support/bytes.mjs';
import { holdSaveOf } from '../support/hold-rename.mjs';
import { welcome } from '../support/new-tree.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { launchAt } from '../support/resume.mjs';
import { commentHighlights, reviewComment, seedComments } from '../support/review-comments.mjs';
import { bytes, makeSpace, removeSpace, snapshot, snapshotDiff, splitBranch, text } from '../support/space.mjs';
import { closeWork, eventually, page, typeAtEnd, waitForLibrary } from '../support/ui.mjs';

function spaceFor(t) {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  return space;
}

async function enterDate(browser) {
  await page(browser, 'click', 'Sin fecha', 'editor');
  await eventually(() => page(browser, 'find', 'Guardar', 'dialog'), (matches) => matches.length > 0);
  assert.equal(await browser.execute((date) => {
    const field = document.querySelector('[role="dialog"] input[type="date"]');
    if (!field) return false;
    field.value = date;
    field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
    field.dispatchEvent(new Event('change', { bubbles: true }));
    return true;
  }, FRIDAY), true);
  await eventually(() => browser.execute(() => {
    const save = document.querySelector('[role="dialog"] ki-button[variant="primary"]');
    return save?.shadowRoot?.querySelector('button')?.disabled === false;
  }), Boolean, { message: 'the date field enables the save button' });
}

test('look-1 · setting a date from the header changes only its front matter', async (t) => {
  const space = spaceFor(t);
  const original = bytes(space, PART_2);
  const quote = 'El muelle olía a sal';
  seedComments(space, [reviewComment(splitBranch(original).body, quote)]);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await eventually(() => commentHighlights(browser), (marks) => marks.includes(quote));
  const before = snapshot(space);
  assert.ok(Object.keys(before).some((file) => file.includes('/comment-anchors/') && file.endsWith('.md.json')),
    'the anchored comment has a saved placement');

  await enterDate(browser);
  await page(browser, 'click', 'Guardar', 'dialog');
  await eventually(() => page(browser, 'find', HEADER_DATE, 'editor'), (matches) => matches.length === 1);
  assertSameBytes(bytes(space, PART_2), withSeededDate(original, FRIDAY), 'only the date line was inserted');
  assert.equal(snapshotDiff(before, snapshot(space)), `changed ${PART_2}`);
  await closeWork(browser);
  await eventually(() => page(browser, 'find', LIBRARY_DATE, 'library'), (matches) => matches.length > 0);

  await openPart(browser);
  await eventually(() => commentHighlights(browser), (marks) => marks.includes(quote));
  const beforeClear = snapshot(space);
  await page(browser, 'click', HEADER_DATE, 'editor');
  await eventually(() => browser.execute(() => {
    const clear = document.querySelector('[role="dialog"] ki-button[variant="quaternary"]');
    return clear?.shadowRoot?.querySelector('button')?.disabled === false;
  }), Boolean, { message: 'the saved date can be cleared' });
  await page(browser, 'click', 'Quitar fecha', 'dialog');
  await eventually(() => page(browser, 'find', 'Sin fecha', 'editor'), (matches) => matches.length === 1);
  assertSameBytes(bytes(space, PART_2), original, 'clearing the date removed only its line');
  assert.equal(snapshotDiff(beforeClear, snapshot(space)), `changed ${PART_2}`);
});

test('look-1 · typing continues while the date write is in flight', async (t) => {
  const space = spaceFor(t);
  const original = bytes(space, PART_2);
  const hold = holdSaveOf('part-2.md');
  let app;
  try {
    app = await launchApp(space, { env: hold.env });
    const { browser } = app;
    await openPart(browser);
    await enterDate(browser);
    await page(browser, 'click', 'Guardar', 'dialog');
    await hold.reached();
    const addition = ' Volvió la marea.';
    await typeAtEnd(browser, -1, addition, { gap: 0 });
    assertSameBytes(bytes(space, PART_2), original, 'the date write is still held');
    hold.releaseAll();
    await eventually(() => page(browser, 'find', HEADER_DATE, 'editor'), (matches) => matches.length === 1);
    const expected = withSeededDate(original, FRIDAY).toString().replace(/(\r?\n)?$/, (_, eol) => addition + (eol ?? ''));
    await eventually(() => text(space, PART_2), (saved) => saved === expected, { message: 'the date and the typed prose both save' });
  } finally {
    hold.releaseAll();
    await app?.close();
    hold.dispose();
  }
});

test('look-2 · the card shows the earliest unpublished delivery', async (t) => {
  const space = spaceFor(t);
  seedDate(space);
  seedDate(space, '2031-12-10', path.join(CHAPTER_5, 'part-1.md')); // Published.
  const later = bytes(space, PART_2).toString().replace('x-vivarium-order: 2', 'x-vivarium-order: 3');
  writeFileSync(path.join(space, CHAPTER_5, 'part-3.md'), withSeededDate(Buffer.from(later), '2031-12-20'));
  const app = await launchApp(space);
  t.after(() => app.close());

  await waitForLibrary(app.browser);
  // look-2: the card also says where the author last wrote ("Sigues en …"), so read the delivery itself.
  const delivery = await app.browser.execute(() => [...document.querySelectorAll('vv-tree-card .delivery')]
    .map((footer) => footer.textContent.trim()));
  assert.deepEqual(delivery, [LIBRARY_DATE]);
});

test('look-3 · the unpublished delivery looks the same after the date passes', async (t) => {
  const space = spaceFor(t);
  seedDate(space);
  const readDate = (browser, selector) => browser.execute((query) => {
    const element = document.querySelector(query);
    const style = getComputedStyle(element);
    return {
      text: element.textContent.trim(), label: element.getAttribute('aria-label'), color: style.color,
      background: style.backgroundColor, weight: style.fontWeight,
    };
  }, selector);

  const readScreens = async (day) => {
    const now = new Date(2031, 11, day, 12);
    const app = await launchAt(space, now, { appearance: 'light' });
    try {
      const { browser } = app;
      assert.deepEqual(await browser.execute(() => [Date.now(), new Date().getTime()]),
        [now.getTime(), now.getTime()]);
      await waitForLibrary(browser);
      const library = await readDate(browser, 'vv-tree-card .delivery');
      const libraryWords = await page(browser, 'shownText', 'library');
      await openPart(browser);
      // Corrected for look-3 ("looks the same after the date passes"): part 2 is already open under the resume offer, so choosing it
      // returns at once; the editor is read only once the resume has ended and the Prepare card of the draft part is shown, as in both states.
      await eventually(() => page(browser, 'shownText', 'editor'), (words) => words.includes('Preparar') && !words.includes('Seguir en'), { message: 'look-3: the resume ended and the Prepare card shown' });
      const header = await readDate(browser, 'vv-planned-date button');
      const editorWords = await page(browser, 'shownText', 'editor');
      const notices = await browser.execute(() => [...document.querySelectorAll('ki-toast, [role="alert"], [role="status"]')]
        .filter((element) => element.getClientRects().length).map((element) => element.textContent.trim()));
      return { header, library, libraryWords, editorWords, notices };
    } finally {
      await app.close();
    }
  };

  const before = await readScreens(11);
  const after = await readScreens(13);
  assert.equal(before.header.text, HEADER_DATE);
  assert.equal(before.library.text, LIBRARY_DATE);
  assert.deepEqual(after, before);
});

test('look-4 · Settings applies the choice in both windows and persists it in the space', async (t) => {
  const space = spaceFor(t);
  const app = await launchApp(space, { appearance: 'light' });
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openSettings(browser);
    assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('ki-segmented-control[label="Tema"] ki-segment')]
      .map((segment) => [segment.textContent.trim(), segment.shadowRoot.querySelector('button').getAttribute('aria-checked')])),
    THEMES.map((theme) => [theme, String(theme === 'Como el sistema')]));

    await page(browser, 'click', 'Oscuro');
    await waitForAppearance(browser, 'dark');
    await browser.switchToWindow('main');
    await waitForAppearance(browser, 'dark');
    assert.equal(JSON.parse(text(space, SETTINGS_FILE)).appearance, 'dark');
  } finally {
    await app.close();
  }

  const reopened = await launchApp(space, { appearance: 'light' });
  t.after(() => reopened.close());
  await waitForLibrary(reopened.browser);
  await waitForAppearance(reopened.browser, 'dark');
  await openSettings(reopened.browser);
  await waitForAppearance(reopened.browser, 'dark');
  assert.equal(await reopened.browser.execute(() => document.querySelector('ki-segment.chosen').textContent.trim()), 'Oscuro');
});

test('look-4 · Settings is absent when there is no author space', async (t) => {
  const app = await launchApp();
  t.after(() => app.close());
  // space-1 opens author space setup before the library. Settings still belongs to a chosen space.
  await welcome(app.browser);
  assert.deepEqual(await page(app.browser, 'find', 'Ajustes'), []);
  assert.deepEqual(await app.browser.getWindowHandles(), ['main']);
});

test('look-5 · System follows the native appearance both ways in the same windows', async (t) => {
  const app = await launchApp(spaceFor(t), { appearance: 'light' });
  t.after(() => app.close());
  const { browser } = app;
  await waitForLibrary(browser);
  await openSettings(browser);
  await page(browser, 'click', 'Oscuro');
  await waitForAppearance(browser, 'dark');
  await page(browser, 'click', 'Como el sistema');
  await waitForAppearance(browser, 'light');

  for (const window of ['main', 'settings']) {
    await browser.switchToWindow(window);
    await browser.execute(() => { document.documentElement.dataset.originalPage = 'true'; });
  }
  for (const appearance of ['light', 'dark', 'light']) {
    await browser.execute((appearance) => window.__TAURI_INTERNALS__.invoke('debug_appearance', { appearance }), appearance);
    for (const window of ['main', 'settings']) {
      await browser.switchToWindow(window);
      await eventually(() => browser.execute(() => matchMedia('(prefers-color-scheme: dark)').matches),
        (dark) => dark === (appearance === 'dark'), { message: `the native ${appearance} appearance in ${window}` });
      await waitForAppearance(browser, appearance);
      assert.equal(await browser.execute(() => document.documentElement.dataset.originalPage), 'true');
    }
  }
});
