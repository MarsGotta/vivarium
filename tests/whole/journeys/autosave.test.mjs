// gdd:writing-4 — When the author stops writing for a few seconds, the text is saved to its Markdown
// file, with no save button.
// gdd:writing-5 — The pause that saves is 2 seconds without typing, and closing the work saves
// anything still unsaved.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { PART_2 } from '../support/paths.mjs';
import { bytes, makeSpace, removeSpace, splitBranch, text, writtenAt } from '../support/space.mjs';
import { eventually, openBranch, openWork, page, pressSpaceCrumb, showsPhrase, type, waitForLibrary, watchEdits } from '../support/ui.mjs';

const lastParagraph = (source) => splitBranch(Buffer.from(source)).body.trim().split(/\r?\n\r?\n/).pop();

test('writing-4 · a pause of 2 seconds saves what was typed at the end of the last paragraph, and no save button is offered', async () => {
  const space = makeSpace();
  const original = bytes(space, PART_2);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await openBranch(browser, 'Parte (II)');
    const edits = await watchEdits(browser);
    await page(browser, 'caret', -1, 'end');
    await sleep(100);
    const words = ' Las gaviotas seguían a las barcas.';
    await type(browser, words.slice(0, 12), { gap: 60 });
    // Nothing is saved while the author is still typing: unless the page itself saw a pause of 2 seconds between two keys.
    const midway = bytes(space, PART_2);
    const { longestGap: gapSoFar } = await edits.read();
    assert.ok(midway.equals(original) || gapSoFar >= 1900, 'part-2.md changed while the author was still typing');
    await type(browser, words.slice(12), { gap: 60 });

    // The pause is measured from the last edit the page saw and the moment the file was written, not from when
    // this process got round to looking: under load a WebDriver round trip can take seconds.
    const saved = await eventually(
      () => text(space, PART_2),
      (source) => lastParagraph(source).endsWith('Las gaviotas seguían a las barcas.'),
      { timeout: 30_000, interval: 100, message: 'part-2.md ending its last paragraph with "Las gaviotas seguían a las barcas." once the author stopped typing' },
    );
    const { last } = await edits.read();
    const savedAfter = writtenAt(space, PART_2) - last;
    assert.ok(savedAfter >= 1900, `part-2.md was written ${Math.round(savedAfter)} ms after the last edit: before the author had paused for 2 seconds`);
    assert.ok(savedAfter <= 3500, `part-2.md was written ${Math.round(savedAfter)} ms after the last edit: later than 3.5 seconds`);
    assert.equal(
      lastParagraph(saved),
      'Durante un rato solo se oyó el agua contra los pilotes. En el bar del puerto alguien silbaba una canción con una tristeza que no era suya. Las gaviotas seguían a las barcas.',
    );

    const shown = await page(browser, 'shownWords', null);
    for (const offer of ['Guardar', 'Guardar cambios', 'Guardar ahora']) {
      assert.ok(!showsPhrase(shown, offer), `the screen offers a save button ("${offer}")`);
    }
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('writing-5 · closing the work less than 2 seconds after typing saves "Nadie contestó." at once', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await openBranch(browser, 'Parte (II)');
    const edits = await watchEdits(browser);
    await page(browser, 'caret', -1, 'end');
    await sleep(100);
    const lastKey = await type(browser, ' Nadie contestó.', { gap: 20 });
    const { last } = await edits.read();
    await pressSpaceCrumb(browser);
    const closedAfter = Date.now() - lastKey;
    assert.ok(closedAfter < 1000, `closing took ${closedAfter} ms to start; the check needs the work closed well before the 2-second pause`);
    await eventually(() => text(space, PART_2), (source) => source.includes('Nadie contestó.'), { message: 'part-2.md holding "Nadie contestó."' });
    // The file's own time, from the last edit the page saw: the pause that saves could not have written it that soon.
    const savedAfter = writtenAt(space, PART_2) - last;
    assert.ok(savedAfter < 1900, `part-2.md was written ${Math.round(savedAfter)} ms after the last edit: the work closed, and it waited for the pause`);
    await waitForLibrary(browser);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('writing-5 · variation: closing the window itself less than 2 seconds after typing saves "Nadie contestó." too, whether or not the window stays open', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await openBranch(browser, 'Parte (II)');
    await page(browser, 'caret', -1, 'end');
    await sleep(100);
    const lastKey = await type(browser, ' Nadie contestó.', { gap: 20 });
    // The window's own close, as its red button asks for it: the app's close handlers run, and may keep
    // the window open until the text is saved (or end the app after saving).
    const closing = browser.closeWindow().catch(() => {});
    const asked = Date.now() - lastKey;
    assert.ok(asked < 1000, `closing the window took ${asked} ms to start; the check needs it well before the 2-second pause`);
    // The 2-second pause would save at 2000 ms after the last key: text on disk before 1800 ms is the close's doing.
    let savedAt = null;
    while (savedAt === null && Date.now() < lastKey + 1800) {
      if (text(space, PART_2).includes('Nadie contestó.')) savedAt = Date.now() - lastKey;
      else await sleep(20);
    }
    assert.ok(savedAt !== null, 'part-2.md still lacked "Nadie contestó." 1.8 seconds after the last key: closing the window lost the text that only the 2-second pause would have saved');
    await closing;
  } finally {
    await app.close();
    removeSpace(space);
  }
});
