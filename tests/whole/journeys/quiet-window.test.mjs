// gdd:quiet-1 — The checks drive the app without showing it: the debug build opens off screen, never shows
// in the Dock or the app switcher, never takes the keyboard focus, and still shows part 2.
// gdd:quiet-2 — An off-screen window keeps rendering and running its timers as a visible one does: the
// 2-second pause still saves, and the page reads "visible" throughout.
//
// What the author's screen shows is read from outside the app (support/screen.mjs: the window server, the
// list of running apps, the Dock through accessibility); what the app does is read through its page and
// its files. Every launch through support/app.mjs sets VIVARIUM_DEBUG_WINDOW=offscreen, which is the
// entrance these two scenarios use.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { appBinary, launchApp } from '../support/app.mjs';
import { PART_2 } from '../support/paths.mjs';
import { appWindows, dockIconsOf, environmentOf, inspectApp, switcherListsApp, watchScreen, windowsOnADisplay } from '../support/screen.mjs';
import { makeSpace, removeSpace, splitBranch, text, writtenAt } from '../support/space.mjs';
import { openBranch, openWork, page, type } from '../support/ui.mjs';

const FIRST_SENTENCE = 'El muelle olía a sal y a gasóleo frío de la noche.';
const PHRASE = 'Las gaviotas seguían a las barcas.';

// quiet-2's pause: the scenario's 2 seconds without typing, and the 3.5-second deadline it sets. The
// tolerance only covers the gap between the last key and the save timer arming; a shorter debounce
// (say 1.5 s) saves well before the lower bound and fails.
const PAUSE_MS = 2000;
const PAUSE_TOLERANCE_MS = 100;
const DEADLINE_MS = 3500;

const paragraphsOf = (source) => splitBranch(Buffer.from(source)).body.trim().split(/\r?\n\r?\n/);
const where = (w) => `${w.width}x${w.height} at (${w.x}, ${w.y})`;

test('quiet-1 · the checks open the debug build without showing it: its window lies outside every screen, the other app keeps the keyboard focus, the Dock and the app switcher do not show it, and part 2\'s first paragraph is shown', async () => {
  const space = makeSpace();
  const firstParagraph = paragraphsOf(text(space, PART_2))[0];
  assert.ok(firstParagraph.startsWith(FIRST_SENTENCE), `the seeded part 2 starts with "${FIRST_SENTENCE}"`);

  // Given: some other app holds the keyboard focus, whichever the author is using.
  const watch = await watchScreen(appBinary());
  let app;
  try {
    // When: the checks open the debug build with VIVARIUM_DEBUG_WINDOW set to "offscreen", on the Tidewater space, and open part 2.
    app = await launchApp(space);
    const { browser, pid } = app;
    assert.equal(
      environmentOf(pid).VIVARIUM_DEBUG_WINDOW,
      'offscreen',
      'the checks start the app with VIVARIUM_DEBUG_WINDOW set to "offscreen" (every launch through support/app.mjs does)',
    );
    assert.notEqual(watch.start.pid, pid, `the app that held the keyboard focus before the checks started is the app under test (${watch.start.name})`);
    await openWork(browser);
    const shown = await openBranch(browser, 'Parte (II)');
    await sleep(500); // what the Mac still has to settle once the page is drawn

    const now = inspectApp(pid);
    const seen = await watch.stop();

    // Then: the app's window lies outside every screen, and did so from the moment it opened.
    const windows = appWindows(now);
    assert.ok(windows.length > 0, 'the app has a window ordered in (an off-screen window is open, not hidden or closed), but the window server lists none');
    const onADisplay = windowsOnADisplay(now);
    assert.deepEqual(
      onADisplay.map(where),
      [],
      `the app's window lies on a screen (screens: ${now.displays.map(where).join('; ')}); it must lie outside every one`,
    );
    assert.deepEqual(
      seen.exposed.map(where),
      [],
      'a window of the app was on a screen at some moment while the checks ran, in front of the author, before or after it was moved away',
    );

    // And: the other app still has the keyboard focus.
    const tookFocus = seen.focus.filter((f) => f.pid === pid);
    assert.deepEqual(tookFocus, [], `the app took the keyboard focus from ${watch.start.name} while the checks ran`);
    assert.ok(now.front.pid, 'some app holds the keyboard focus');
    assert.notEqual(now.front.pid, pid, `the app holds the keyboard focus now, taken from ${watch.start.name}`);

    // And: the Dock shows no icon for the app, and the app switcher does not list it.
    assert.ok(now.dock.some((icon) => icon.running && icon.subrole === 'AXApplicationDockItem'), 'the Dock listing is readable: it holds the icons of the running apps');
    assert.deepEqual(dockIconsOf(now), [], `the Dock shows an icon for the app (activation policy: ${now.policy})`);
    assert.ok(now.regularApps.length > 0, 'the list of apps the switcher shows is readable: it holds the author\'s own apps');
    assert.equal(switcherListsApp(now), false, `the app switcher lists the app (activation policy: ${now.policy})`);
    // The watch saw the whole launch, so a regular-app appearance only at startup is caught too, not just
    // the state once the editor is open.
    assert.deepEqual(
      seen.regular.map((r) => `${r.name} (${r.pid}) at ${r.at}`),
      [],
      'the app was a regular app, in the Dock and the app switcher, at some moment while the checks ran',
    );

    // And: part 2's first paragraph is shown in the editor.
    assert.ok(shown.blocks.length > 0, 'the editor shows part 2 with no paragraphs');
    assert.equal(
      shown.blocks[0].text.normalize('NFC'),
      firstParagraph.normalize('NFC'),
      'the editor starts part 2 with the first paragraph of its file',
    );
  } finally {
    await watch.stop().catch(() => {});
    if (app) await app.close();
    removeSpace(space);
  }
});

test('quiet-2 · in the off-screen window the 2-second pause still saves: the page reads "visible" from the first key until part-2.md changes, and the file ends the paragraph with the typed text within 3.5 seconds of the last key', async () => {
  const space = makeSpace();
  const original = text(space, PART_2);
  const originalParagraphs = paragraphsOf(original);
  const app = await launchApp(space);
  try {
    const { browser, pid } = app;
    // Given: part 2 is open in the off-screen window.
    await openWork(browser);
    await openBranch(browser, 'Parte (II)');
    const now = inspectApp(pid);
    assert.ok(appWindows(now).length > 0, 'the app has a window ordered in, but the window server lists none');
    assert.deepEqual(
      windowsOnADisplay(now).map(where),
      [],
      `the checks' window is not off screen: it lies on a screen (${now.displays.map(where).join('; ')}), so what follows would not be about an off-screen window`,
    );

    // When: the checks type the phrase at the end of the last paragraph and stop. The page records its own
    // visibility at every change (not only when a read happens to land), and the moment of its last edit, so
    // the pause is measured from the last key itself and a hidden spell between two reads is still caught.
    await browser.execute(`
      window.__quietVis = [{ state: document.visibilityState, at: Date.now() }];
      document.addEventListener('visibilitychange', () => {
        window.__quietVis.push({ state: document.visibilityState, at: Date.now() });
      });
      window.__quietLastEdit = 0;
      document.addEventListener('input', () => { window.__quietLastEdit = Date.now(); }, true);
    `);
    await page(browser, 'caret', -1, 'end');
    await sleep(100);
    await type(browser, PHRASE, { gap: 60 });
    const lastKey = await browser.execute('return window.__quietLastEdit');
    assert.ok(lastKey > 0, 'the page recorded no moment of the last key');

    // The file is written some time after the last key. The moment is the file's own (its modification time),
    // not the moment this process happens to look: under load a WebDriver round trip can take seconds. The
    // wait is for the change itself, with a limit far past the deadline; the deadline is judged afterwards.
    let changed = false;
    const giveUpAt = Date.now() + 30_000;
    while (!changed && Date.now() < giveUpAt) {
      if (text(space, PART_2) !== original) changed = true;
      else await sleep(50);
    }
    const savedAfter = changed ? writtenAt(space, PART_2) - lastKey : null;

    // Then: the page read "visible" from the first key until the file changed. The listener logged every
    // transition, so a flip to hidden and back between two reads is caught too.
    const vis = await browser.execute('return window.__quietVis');
    assert.ok(Array.isArray(vis) && vis.length >= 1, 'the page was not watching its own visibility');
    const hidden = vis.findIndex((v) => v.state !== 'visible');
    assert.equal(hidden, -1, `document.visibilityState read "${vis[hidden] && vis[hidden].state}" at change ${hidden + 1} of ${vis.length}, between the first key and the save`);

    // And: part-2.md ends the last paragraph with the typed text, keeping the 2-second pause, within
    // 3.5 seconds of the last key.
    assert.ok(changed, `part-2.md did not change within ${DEADLINE_MS} ms of the last key`);
    assert.ok(savedAfter >= PAUSE_MS - PAUSE_TOLERANCE_MS, `part-2.md changed only ${savedAfter} ms after the last key: the ${PAUSE_MS} ms pause was not kept`);
    assert.ok(savedAfter <= DEADLINE_MS, `part-2.md changed ${savedAfter} ms after the last key`);
    const saved = text(space, PART_2);
    const paragraphs = paragraphsOf(saved);
    assert.ok(paragraphs.at(-1).endsWith(PHRASE), `part-2.md ends its last paragraph with "${PHRASE}"; it ends it with: ${paragraphs.at(-1)}`);
    assert.equal(paragraphs.at(-1), originalParagraphs.at(-1) + PHRASE, 'the last paragraph is the author\'s own text and what was typed, nothing else');
    assert.ok(saved.startsWith(original.slice(0, original.lastIndexOf(originalParagraphs.at(-1)))), 'part-2.md changed before its last paragraph');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
