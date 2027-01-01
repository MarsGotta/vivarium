// Closing the app: the window that holds what the author writes answers for it, and no other. Quitting it, with Command-Q, from the Dock
// or because the Mac is logging out, waits for that answer as the red button does.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { chmodSync, mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { answer, askToClose, CLOSE_ANYWAY, KEEP_WRITING, NOT_SAVED, questionShown, stillOpen, waitForQuestion, writeIn } from '../support/forms.mjs';
import { notebookSpace, openEntry, openNotebook } from '../support/notebook.mjs';
import { openSection } from '../support/settings.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { COPY, frontMatterOf, holdPublish, makePublishSpace, openDialogFromTitleBar, openPart2, publishEnv, TODAY } from '../support/publish.mjs';
import { git, removeSpace, text } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, typeAtEnd, waitForLibrary } from '../support/ui.mjs';

const ENTRY = 'Nora ya no cuenta barcas';
const ENTRY_TEXT = 'vv-notebook-entry .entry-form textarea[rows="3"]';
const WORDS = 'Párrafo que aún no he guardado.';
const TYPED = 'Nadie contestó.';

async function withApp(run, { space = notebookSpace(), env } = {}) {
  let app;
  try {
    app = await launchApp(space, { env });
    await waitForLibrary(app.browser);
    await run({ app, browser: app.browser, space });
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

/** Quits as the Dock and a log-out do: macOS asks this process, by its id, to end. Command-Q sends the app the same `terminate:`. */
function askToQuit(app) {
  const script = 'function run([pid]) { ObjC.import("AppKit"); return $.NSRunningApplication.runningApplicationWithProcessIdentifier(Number(pid)).terminate; }';
  assert.equal(execFileSync('osascript', ['-l', 'JavaScript', '-e', script, String(app.pid)], { encoding: 'utf8' }).trim(), 'true', 'macOS asks the app to end');
}

const waitUntilClosed = (app, timeout = 15_000) => eventually(() => stillOpen(app), (open) => !open, { message: 'the app closed', timeout });

/** What the record of the app says, as `VIVARIUM_DEBUG_LOG_DIR` of the launch keeps it. */
const recordOf = (logs) => readdirSync(logs).filter((name) => name.endsWith('.log')).map((name) => readFileSync(path.join(logs, name), 'utf8')).join('');

async function withRecord(run) {
  const logs = mkdtempSync(path.join(tmpdir(), 'vivarium-record-'));
  try {
    await run(logs, { VIVARIUM_DEBUG_LOG_DIR: logs });
  } finally {
    rmSync(logs, { recursive: true, force: true });
  }
}

async function halfWrittenEntry(browser) {
  await openWork(browser);
  await openNotebook(browser);
  await openEntry(browser, ENTRY);
  await writeIn(browser, ENTRY_TEXT, WORDS);
}

test('with Ajustes open on «Modelos y salud», closing the app still asks about the entry half written in the main window', () => withApp(async ({ app, browser }) => {
  await openSection(browser, 'Modelos y salud', 'Qué modelo hace cada tarea');
  const answered = await browser.execute(() => window.__TAURI_INTERNALS__.invoke('confirm_close').then(() => 'closed', (refused) => refused.code));
  assert.equal(answered, 'invalid', 'Ajustes cannot say that the app may close');
  await browser.switchToWindow('main');
  await halfWrittenEntry(browser);
  await askToClose(browser);
  assert.equal((await waitForQuestion(browser)).heading, NOT_SAVED);
  await sleep(1500);
  assert.ok(stillOpen(app), 'the app stays open while it asks');
  await answer(browser, KEEP_WRITING);
  await eventually(() => questionShown(browser), (shown) => shown === null, { message: 'the question gone' });
}));

test('closing the app while a part is being marked as published waits for the mark, and then closes', async () => {
  const hold = holdPublish();
  try {
    await withApp(async ({ app, browser, space }) => {
      await openPart2(browser);
      await openDialogFromTitleBar(browser);
      await page(browser, 'click', COPY.mark, 'topDialog');
      await hold.reached();
      await askToClose(browser);
      await sleep(700);
      assert.ok(stillOpen(app), 'the app stays until the mark is written');
      hold.release();
      await waitUntilClosed(app);
      assert.equal(frontMatterOf(space)['x-vivarium-published'], TODAY);
    }, { space: makePublishSpace(), env: publishEnv({ hold }) });
  } finally {
    hold.dispose();
  }
});

async function openPartToType(browser) {
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await sleep(500);
}

async function typeInPart2(browser) {
  await openPartToType(browser);
  await typeAtEnd(browser, -1, ` ${TYPED}`, { gap: 20 });
}

test('quitting right after typing saves the words, in a version too, and leaves the record of a run that closed', () => withRecord((logs, env) => withApp(async ({ app, browser, space }) => {
  await typeInPart2(browser);
  askToQuit(app);
  await waitUntilClosed(app);
  assert.ok(text(space, PART_2).includes(TYPED), 'part-2.md holds what she typed just before quitting');
  assert.ok(git(space, 'show', `HEAD:${PART_2}`).includes(TYPED), 'and the last version holds it too');
  assert.match(recordOf(logs), /INFO app close$/m);
  assert.doesNotMatch(recordOf(logs), /closed-without/);
}, { env })));

test('quitting with a half-written entry asks about it, and the app stays open', () => withApp(async ({ app, browser }) => {
  await halfWrittenEntry(browser);
  askToQuit(app);
  assert.equal((await waitForQuestion(browser)).heading, NOT_SAVED);
  await sleep(1500);
  assert.ok(stillOpen(app), 'the app stays open while it asks');
  await answer(browser, CLOSE_ANYWAY).catch(() => undefined);
  await waitUntilClosed(app);
}));

// Its folder may be on a disk that is not coming back: the app asks before it goes without the words, and does not stay for ever.
test('quitting with a text that cannot be saved asks about it, and closes without it only when she says so', () => withApp(async ({ app, browser, space }) => {
  const folder = path.join(space, CHAPTER_5);
  const saved = text(space, PART_2);
  await openPartToType(browser);
  chmodSync(folder, 0o555);
  try {
    await typeAtEnd(browser, -1, ` ${TYPED}`, { gap: 20 });
    askToQuit(app);
    const question = await waitForQuestion(browser);
    assert.equal(question.heading, NOT_SAVED);
    assert.equal(question.body, 'Lo que has escrito en el texto abierto, que no se ha podido guardar, se perderá si cierras Vivarium ahora.');
    await answer(browser, KEEP_WRITING);
    await sleep(1500);
    assert.ok(stillOpen(app), 'the app stays open');
    assert.ok((await page(browser, 'editor')).text.includes(TYPED), 'with her words in the editor');
    askToQuit(app);
    await waitForQuestion(browser);
    await answer(browser, CLOSE_ANYWAY).catch(() => undefined);
    await waitUntilClosed(app);
    assert.equal(text(space, PART_2), saved, 'the file is as it was');
  } finally {
    chmodSync(folder, 0o755);
  }
}));

// The page is kept busy, so that it answers nothing, and the debug build answers for her that she would not go on waiting.
test('a page that does not answer holds a quit only for a while, and what was saved goes into a version all the same', () => withRecord((logs, env) => withApp(async ({ app, browser, space }) => {
  await typeInPart2(browser);
  await eventually(() => text(space, PART_2), (saved) => saved.includes(TYPED), { message: 'the words saved', timeout: 15_000 });
  await browser.execute(() => {
    setTimeout(() => {
      const until = Date.now() + 60_000;
      while (Date.now() < until);
    }, 300);
  });
  await sleep(600);
  askToQuit(app);
  await sleep(4000);
  assert.ok(stillOpen(app), 'the page has its time to answer');
  await waitUntilClosed(app, 20_000);
  assert.ok(git(space, 'show', `HEAD:${PART_2}`).includes(TYPED), 'the last version holds what was saved');
  assert.match(recordOf(logs), /WARN app closed-without-waiting/);
  assert.match(recordOf(logs), /INFO app close$/m);
}, { env: { ...env, VIVARIUM_DEBUG_SLOW_CLOSE: 'close' } })));
