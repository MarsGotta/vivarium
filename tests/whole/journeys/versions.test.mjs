// gdd:versions-1 to gdd:versions-8 — Versions of a branch: what the engine records, when, and what the
// panel shows of it. A version is a commit in the author space's own repository; Vivarium shows nothing of
// git, and the author's text never changes by a byte they did not edit.
import assert from 'node:assert/strict';
import { existsSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { openHealth } from '../support/metrics.mjs';
import { saveClipboard } from '../support/pasteboard.mjs';
import { COPY, DECISIONS } from '../support/publish.mjs';
import { bytes, makeSpace, removeSpace, text } from '../support/space.mjs';
import { closeWork, eventually, expandAll, openBranch, openWork, page, showsPhrase, type, typeAtEnd } from '../support/ui.mjs';
import {
  AUTOMATIC, DRAWN_NAMES, DRAWN_PROSE, FALLBACK, IDENTITY, OWN_CONFIG_ONLY, PART_2, bytesOf, chooseRow, chooseVersionsTab,
  identityOf, launchVersions, moment, panelRows, pathsOf, prepareDrawnSpace, readPanel, spaceWithIdentity, versionsOf, versionsPage,
} from '../support/versions.mjs';

const BOATS = 'Las gaviotas seguían a las barcas.';
const FERRY = 'Se oyó el ferry.';
const NOBODY = 'Nadie contestó.';
const IRIS = 'Iris no dijo nada.';
const HINT = 'Automáticas al hacer una pausa larga, al aceptar una propuesta y al cerrar un ciclo.';
const NOTE = 'Recuperar no borra nada: crea una versión nueva con este texto.';
/** The pause of the debug build in the checks that need a version to come soon. */
const SOON = 1500;
/** The pause of the debug build in the checks where only a close or a quit may record a version. */
const NEVER = 600_000;

/** Opens part 2 from the library, as the author does, with the resume offer gone. */
async function openPart2(browser) {
  await openWork(browser);
  await expandAll(browser);
  const shown = await openBranch(browser, 'Parte (II)');
  // Corrected for versions-3 and versions-8, which start "with the resume offer gone": part 2 is already open under the offer, so
  // choosing it returns at once, and its reload ends the offer a moment later. With the panel now shown during the resume, the checks
  // went on while that reload was in flight, and it closed a version being read. They wait for the offer to be gone first.
  await eventually(() => page(browser, 'shownWords', 'editor'), (words) => !words.some((word) => /^Seguir en\b/.test(word)), { message: 'the resume offer gone' });
  return shown;
}

/**
 * Opens part 2 and shows the versions of the branch in the panel, as versions-3 says the author sees them. The
 * panel opens on the chat, which needs an AI (writing-18), so the author chooses «Ver versiones de esta rama» in the menu of the cycle first.
 */
async function openVersions(browser) {
  await openPart2(browser);
  await chooseVersionsTab(browser);
}

/** Types `words` at the end of the last paragraph and waits until the file holds them. */
async function typeAndSave(browser, space, words) {
  await typeAtEnd(browser, -1, ` ${words}`, { gap: 30 });
  await eventually(() => text(space, PART_2), (source) => source.includes(words), {
    timeout: 8000,
    message: `part-2.md holding "${words}" after the 2-second pause`,
  });
  return Date.now();
}

/** Opens a version to read, as the author does, and waits until its prose is on screen and can be recovered. */
async function readVersion(browser, primary) {
  await chooseRow(browser, primary);
  return eventually(() => versionsPage(browser, 'reading'), (shown) => shown !== null && shown.paragraphs.length > 0, {
    timeout: 8000,
    message: `the read-only view of the version "${primary}", with its prose on screen`,
  });
}

/** What the screen shows of git: nothing. No hash, no branch of the repository, no word "commit". */
async function assertNothingOfGit(browser) {
  const words = await page(browser, 'shownWords', null);
  const hashes = words.filter((word) => /^[0-9a-f]{7,64}$/.test(word));
  assert.deepEqual(hashes, [], `the screen shows a hash of a version: ${hashes.join(', ')}`);
  const commits = words.filter((word) => /commit/i.test(word));
  assert.deepEqual(commits, [], `the screen shows the word "commit": ${commits.join(', ')}`);
  const branches = words.filter((word) => ['main', 'master', 'refs/heads'].includes(word));
  assert.deepEqual(branches, [], `the screen shows a branch of the repository: ${branches.join(', ')}`);
}

test('versions-1 · after a pause of 5 minutes without typing (shortened by the debug build) one automatic version holds part-2.md exactly as it was saved, and the screen shows nothing of git', async () => {
  const space = spaceWithIdentity();
  const before = versionsOf(space, PART_2);
  const app = await launchVersions(space, { pauseMs: 3000 });
  try {
    const { browser } = app;
    await openVersions(browser);
    await sleep(300);
    const savedAt = await typeAndSave(browser, space, BOATS);

    // The pause is a pause: nothing is recorded before it ends.
    await sleep(Math.max(0, savedAt + 1800 - Date.now()));
    assert.equal(versionsOf(space, PART_2).length, before.length, 'a version was recorded before the author had paused without typing');

    const versions = await eventually(() => versionsOf(space, PART_2), (now) => now.length === before.length + 1, {
      timeout: 12_000,
      message: 'one new version once the pause without typing ended',
    });
    const [newest] = versions;
    assert.equal(newest.subject, AUTOMATIC, 'the new version is not one Vivarium recorded by itself');
    assert.deepEqual(pathsOf(space, newest.id), [PART_2], 'the version holds exactly the file that changed');
    assert.ok(bytesOf(space, newest.id, PART_2).equals(bytes(space, PART_2)), 'the version holds part-2.md as it was saved');
    // The author's data under .vivarium/ (the decision log, the comments) belongs in versions; what
    // Vivarium can rebuild there does not.
    const rebuildable = (file) => /(^|\/)\.vivarium\/(index\.sqlite|mcp\.json|tmp\/)/.test(file);
    assert.ok(!pathsOf(space, newest.id).some(rebuildable), 'the version holds a file Vivarium can rebuild under .vivarium/');

    // One version, not one per look at the pause.
    await sleep(2500);
    assert.equal(versionsOf(space, PART_2).length, before.length + 1, 'the engine recorded more than one version for one pause');

    // The panel lists it, without a word of git.
    const rows = await eventually(() => panelRows(browser), (now) => now.some((row) => row.primary === AUTOMATIC), {
      timeout: 8000,
      message: 'the panel listing the version the engine recorded',
    });
    assert.deepEqual(rows.slice(0, 2).map((row) => row.primary), ['Ahora', AUTOMATIC], 'the newest version is not the row right under "Ahora"');
    await assertNothingOfGit(browser);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('versions-1 · the next automatic version holds the decision log written by a publishing copy', async () => {
  const space = makeSpace({ additions: [['copy-for-publishing/part-2.md', PART_2]] });
  let app;
  let restoreClipboard;
  try {
    restoreClipboard = await saveClipboard();
    app = await launchVersions(space, { pauseMs: SOON, now: moment(2026, 12, 9, 15, 10) });
    const { browser } = app;
    await openPart2(browser);
    await page(browser, 'click', 'Más acciones del ciclo', 'titleBar');
    await eventually(() => page(browser, 'find', COPY.copy, null), (found) => found.length > 0, {
      message: 'the menu offering to copy the branch for publishing',
    });
    await page(browser, 'click', COPY.copy, null);
    const versions = await eventually(() => versionsOf(space, DECISIONS), (found) => found.length === 1, {
      timeout: 12_000,
      message: 'an automatic version of the decision log after the copy',
    });
    const [version] = versions;
    assert.equal(version.subject, AUTOMATIC);
    assert.deepEqual(pathsOf(space, version.id), [DECISIONS]);
    const saved = bytesOf(space, version.id, DECISIONS);
    assert.deepEqual(saved, bytes(space, DECISIONS));
    assert.deepEqual(JSON.parse(saved.toString('utf8')), {
      kind: 'copy',
      date: '2026-12-09',
      branch: PART_2.replace('tidewater/', ''),
    });
  } finally {
    try {
      await app?.close();
    } finally {
      try {
        await restoreClipboard?.();
      } finally {
        removeSpace(space);
      }
    }
  }
});

test('versions-2 · closing the work, and quitting the app, record what was saved and is in no version yet', async () => {
  const space = spaceWithIdentity();
  const app = await launchVersions(space, { pauseMs: NEVER });
  try {
    const { browser } = app;
    await openPart2(browser);
    await sleep(300);
    await typeAndSave(browser, space, NOBODY);
    await closeWork(browser);

    const closed = await eventually(() => versionsOf(space, PART_2), (now) => now.length === 2, {
      timeout: 8000,
      message: 'a version recorded when the work closed',
    });
    assert.equal(closed[0].subject, AUTOMATIC, 'the version recorded when the work closed is not one Vivarium recorded by itself');
    assert.ok(bytesOf(space, closed[0].id, PART_2).equals(bytes(space, PART_2)), 'the version holds part-2.md as it was saved');

    await openPart2(browser);
    await sleep(300);
    await typeAndSave(browser, space, FERRY);
    const closing = browser.closeWindow().catch(() => {});
    const quit = await eventually(() => versionsOf(space, PART_2), (now) => now.length === 3, {
      timeout: 12_000,
      message: 'a version recorded when the app quit',
    });
    await closing;
    assert.equal(quit[0].subject, AUTOMATIC, 'the version recorded when the app quit is not one Vivarium recorded by itself');
    assert.ok(bytesOf(space, quit[0].id, PART_2).equals(bytes(space, PART_2)), 'the version holds part-2.md with "Se oyó el ferry."');
    assert.deepEqual(quit.slice(1).map((version) => version.id), closed.map((version) => version.id), 'an earlier version is gone');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('a history that another program does not let go of is said in the status bar, until a version is made', async () => {
  const space = spaceWithIdentity();
  const before = versionsOf(space, PART_2).length;
  const app = await launchVersions(space, { pauseMs: SOON });
  try {
    const { browser } = app;
    const checks = () => browser.execute(() => document.querySelector('footer [role=region]')?.innerText ?? '');
    const refused = (shown) => shown.includes('Lo que escribes no está entrando en ninguna versión');
    await openPart2(browser);
    await sleep(300);
    const held = path.join(space, '.git/index.lock');
    writeFileSync(held, '');
    await typeAndSave(browser, space, BOATS);
    await openHealth(browser);
    await eventually(checks, refused, { timeout: 12_000, message: 'the notice that no version is made' });
    assert.equal(versionsOf(space, PART_2).length, before);

    // The other program ends, and there is nothing to press.
    rmSync(held);
    await eventually(() => versionsOf(space, PART_2), (now) => now.length === before + 1, { timeout: 12_000, message: 'the version that waited' });
    await eventually(checks, (shown) => !refused(shown), { timeout: 8000, message: 'the notice to go' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('versions-3 · the Versions tab lists the versions that changed part 2, newest first, under "Ahora", each with its day, time and kind', async () => {
  const now = moment(2026, 12, 9, 15, 10);
  const space = prepareDrawnSpace(now);
  const inRepository = versionsOf(space, PART_2);
  assert.deepEqual(inRepository.map((version) => version.subject), DRAWN_NAMES, 'the prepared space does not hold the versions the scenario names');
  const app = await launchVersions(space, { now });
  try {
    const { browser } = app;
    await openVersions(browser);
    const panel = await eventually(() => readPanel(browser), (shown) => shown.exists && shown.rows.length === 5, {
      timeout: 8000,
      message: 'the panel listing "Ahora" and the four versions of part 2',
    });
    // The versions take the panel for a while: its tabs (Chat and Comentarios) are not drawn over them.
    assert.deepEqual(panel.tabs, []);
    assert.equal(panel.title, 'Versiones de esta rama');
    assert.equal(panel.hint, HINT);
    assert.deepEqual(panel.rows.map((row) => row.primary), ['Ahora', ...DRAWN_NAMES], 'the rows are not "Ahora" and the versions of part 2, newest first');
    assert.deepEqual(
      panel.rows.map((row) => row.secondary),
      ['Hoy, 15:10', 'Hoy, 15:02', 'Hoy, 14:20', '4 dic · con nombre', '14 nov · con nombre'],
      'the rows do not show the day, the time and the kind of each version as drawn',
    );
    assert.ok(!panel.rows.some((row) => row.primary === 'Un cambio en la parte (I)'), 'the panel lists a version that changed only part 1');
    await assertNothingOfGit(browser);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('versions-4 · choosing a version shows its text read-only, changes no byte of the file, and "Volver a ahora" returns to the editable text', async () => {
  const now = moment(2026, 12, 9, 15, 10);
  const space = prepareDrawnSpace(now);
  const original = bytes(space, PART_2);
  const app = await launchVersions(space, { now });
  try {
    const { browser } = app;
    await openVersions(browser);
    const editable = await page(browser, 'editor');
    await eventually(() => panelRows(browser), (rows) => rows.length === 5, { timeout: 8000, message: 'the panel listing the versions of part 2' });

    const reading = await readVersion(browser, AUTOMATIC);
    assert.equal(reading.name, 'Automática · hoy, 14:20', 'the bar does not name the version as drawn');
    assert.equal(reading.solo, '· solo lectura');
    assert.deepEqual(reading.buttons, ['Volver a ahora', 'Recuperar esta versión'], 'the read-only view does not offer both buttons as drawn');
    assert.equal(reading.note, NOTE);
    assert.equal(reading.title, 'Parte (II)');
    assert.deepEqual(reading.paragraphs, DRAWN_PROSE, 'the read-only view does not show the text the version saved');
    assert.equal(await versionsPage(browser, 'editable'), false, 'the text of the version can be edited');
    assert.equal((await panelRows(browser)).find((row) => row.primary === AUTOMATIC)?.selected, true, 'the list does not mark the version being read');

    // Nothing was written: the editor's text and the file's bytes are what they were.
    assert.ok(bytes(space, PART_2).equals(original), 'choosing a version changed part-2.md');
    assert.equal(await versionsPage(browser, 'heldText'), editable.text, 'choosing a version changed the editor\'s text');

    await page(browser, 'click', 'Volver a ahora', 'editor');
    await eventually(() => page(browser, 'editor'), (shown) => shown.exists && shown.text === editable.text, {
      timeout: 5000,
      message: 'the editable text again after "Volver a ahora"',
    });
    assert.equal(await versionsPage(browser, 'editable'), true, 'the text is not editable after "Volver a ahora"');
    const words = await page(browser, 'shownWords', null);
    assert.ok(!showsPhrase(words, 'solo lectura'), 'the screen still says the text is read-only');
    assert.ok(bytes(space, PART_2).equals(original), '"Volver a ahora" changed part-2.md');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('versions-5 · "Recuperar esta versión" writes that version\'s bytes through the store, records a new version and keeps every earlier one', async () => {
  const now = moment(2026, 12, 9, 15, 10);
  const space = prepareDrawnSpace(now, { versionedNow: true });
  const before = versionsOf(space, PART_2);
  const automatic = before.find((version) => version.subject === AUTOMATIC);
  const migration = before.find((version) => version.subject === 'Antes de la migración');
  const app = await launchVersions(space, { now });
  try {
    const { browser } = app;
    await openVersions(browser);
    await eventually(() => panelRows(browser), (rows) => rows.length === 5, { timeout: 8000, message: 'the panel listing the versions of part 2' });
    await readVersion(browser, AUTOMATIC);

    assert.ok(bytesOf(space, before[0].id, PART_2).equals(bytes(space, PART_2)), '"Ahora" already belongs to the newest version');
    const wanted = bytesOf(space, automatic.id, PART_2);
    await page(browser, 'click', 'Recuperar esta versión', 'editor');
    await eventually(() => bytes(space, PART_2), (now2) => now2.equals(wanted), {
      timeout: 8000,
      message: 'part-2.md holding exactly the bytes the version saved',
    });

    const after = await eventually(() => versionsOf(space, PART_2), (now2) => now2.length === before.length + 1, {
      timeout: 8000,
      message: 'the single new recovery version',
    });
    assert.equal(after[0].subject, AUTOMATIC, 'the version recorded after recovering is not one Vivarium recorded by itself');
    assert.ok(bytesOf(space, after[0].id, PART_2).equals(wanted), 'the new version does not hold the recovered bytes');
    assert.deepEqual(after.slice(1).map((version) => version.id), before.map((version) => version.id), 'an earlier version is gone');

    const rows = await eventually(() => panelRows(browser), (now2) => now2.length === 6, { timeout: 8000, message: 'one new automatic version in the list' });
    assert.deepEqual(rows.slice(0, 2).map((row) => row.primary), ['Ahora', AUTOMATIC], 'the newest version is not the row right under "Ahora"');
    const editor = await eventually(() => page(browser, 'editor'), (shown) => shown.exists && shown.text.includes('como hacía su padre'), {
      timeout: 5000,
      message: 'the editor showing the recovered text',
    });
    assert.ok(editor.blocks.length > 0, 'the editor shows no prose after recovering');
    assert.equal(await versionsPage(browser, 'editable'), true, 'the recovered text is not editable');
    assert.ok(!(await page(browser, 'shownWords', null)).some((word) => /solo lectura/.test(word)), 'the screen still says the text is read-only');

    // What the author typed and had not saved is saved and recorded before the recovery writes over it.
    await page(browser, 'caret', -1, 'end');
    await sleep(100);
    await type(browser, ` ${IRIS}`, { gap: 20 });
    await readVersion(browser, 'Antes de la migración');
    const oldest = bytesOf(space, migration.id, PART_2);
    await page(browser, 'click', 'Recuperar esta versión', 'editor');
    await eventually(() => bytes(space, PART_2), (now2) => now2.equals(oldest), {
      timeout: 8000,
      message: 'part-2.md holding exactly the bytes "Antes de la migración" saved',
    });
    const final = await eventually(() => versionsOf(space, PART_2), (now2) => now2.length === before.length + 3, {
      timeout: 8000,
      message: 'the version of what was typed and the version of the recovery',
    });
    const typed = final.find((version) => bytesOf(space, version.id, PART_2).toString('utf8').includes(IRIS));
    assert.ok(typed, 'no version holds what the author typed before recovering');
    for (const version of before) assert.ok(final.some((now2) => now2.id === version.id), `the version "${version.subject}" is gone`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('versions-8 · recovering keeps the unversioned draft and the recovered bytes as two automatic versions', async () => {
  const now = moment(2026, 12, 9, 15, 10);
  const space = prepareDrawnSpace(now);
  const before = versionsOf(space, PART_2);
  const draft = bytes(space, PART_2);
  const automatic = before.find((version) => version.subject === AUTOMATIC);
  const wanted = bytesOf(space, automatic.id, PART_2);
  const app = await launchVersions(space, { now });
  try {
    const { browser } = app;
    await openVersions(browser);
    const initial = await eventually(() => panelRows(browser), (rows) => rows.length === 5, {
      timeout: 8000, message: 'the initial versions list',
    });
    assert.ok(before.every((version) => !bytesOf(space, version.id, PART_2).equals(draft)), 'the draft is already in history');
    await readVersion(browser, AUTOMATIC);
    // The button waits for the editor to be free: a click before that does nothing.
    await eventually(() => page(browser, 'isDisabled', 'Recuperar esta versión', 'editor'), (disabled) => disabled === false, { message: 'the recover button enabled' });
    await page(browser, 'click', 'Recuperar esta versión', 'editor');
    await eventually(() => bytes(space, PART_2), (current) => current.equals(wanted), {
      timeout: 8000, message: 'part-2.md holding the selected bytes',
    });
    const rows = await eventually(() => panelRows(browser), (current) => current.length === initial.length + 2, {
      timeout: 8000, message: 'the draft and recovery added to the versions list',
    });
    const after = versionsOf(space, PART_2);
    assert.deepEqual(rows.slice(0, 3).map((row) => row.primary), ['Ahora', AUTOMATIC, AUTOMATIC]);
    assert.deepEqual(after.slice(0, 2).map((version) => version.subject), [AUTOMATIC, AUTOMATIC]);
    assert.ok(bytesOf(space, after[0].id, PART_2).equals(wanted), 'the recovery is missing from history');
    assert.ok(bytesOf(space, after[1].id, PART_2).equals(draft), 'the draft is missing from history');
    assert.deepEqual(after.slice(2).map((version) => version.id), before.map((version) => version.id), 'an earlier version is gone');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('versions-5 · "Recuperar esta versión" is never held back while the version\'s text is read, so a click the moment the text shows is not lost', async () => {
  // Added for versions-5 after its recovery of "Antes de la migración" failed one run in fifty: the button started
  // disabled until the text arrived, its enabled state reached the button inside a moment after the text was
  // drawn, and a click in that moment did nothing at all. The engine reads the version's bytes itself, so the
  // button needs no text to be pressed.
  const now = moment(2026, 12, 9, 15, 10);
  const space = prepareDrawnSpace(now);
  const before = versionsOf(space, PART_2);
  const automatic = before.find((version) => version.subject === AUTOMATIC);
  const wanted = bytesOf(space, automatic.id, PART_2);
  const app = await launchVersions(space, { now });
  try {
    const { browser } = app;
    await openVersions(browser);
    await eventually(() => panelRows(browser), (rows) => rows.length === 5, { timeout: 8000, message: 'the versions list' });
    await browser.execute(() => {
      window.__restoreHeld = false;
      const held = (node) => node.localName === 'ki-button' && node.textContent.includes('Recuperar esta versión') && (node.disabled === true || node.hasAttribute('disabled'));
      new MutationObserver((records) => {
        for (const record of records) {
          if (held(record.target)) window.__restoreHeld = true;
          for (const added of record.addedNodes) {
            if (added.nodeType === 1 && (held(added) || [...added.querySelectorAll('ki-button')].some(held))) window.__restoreHeld = true;
          }
        }
      }).observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['disabled'] });
    });
    await readVersion(browser, AUTOMATIC);
    assert.equal(await browser.execute(() => window.__restoreHeld), false, 'the button to recover was disabled while the version\'s text was read');
    await page(browser, 'click', 'Recuperar esta versión', 'editor');
    await eventually(() => bytes(space, PART_2), (current) => current.equals(wanted), {
      timeout: 8000, message: 'part-2.md holding the bytes the version saved',
    });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('versions-6 · a space with no repository at its root keeps no versions: saving works as today, no .git is created and the Versions tab is not shown', async () => {
  const space = makeSpace({ gitRepo: false });
  const app = await launchVersions(space, { pauseMs: 1000 });
  try {
    const { browser } = app;
    await openPart2(browser);
    await sleep(300);
    await typeAndSave(browser, space, BOATS);
    await sleep(3000); // two pauses that would have recorded a version

    assert.ok(text(space, PART_2).includes(BOATS), 'the text was not saved as it is today');
    assert.equal(existsSync(path.join(space, '.git')), false, 'a repository was created in a space that keeps no versions');
    // Comments-8 still applies in a space without git; versions-6 removes only the Versions tab.
    assert.deepEqual((await readPanel(browser)).tabs, ['Chat', 'Comentarios']);
    await page(browser, 'click', 'Más acciones del ciclo', 'titleBar');
    const words = await page(browser, 'shownWords', null);
    assert.ok(!showsPhrase(words, 'Ver versiones de esta rama'), 'the menu offers the versions in a space that keeps none');
    await assertNothingOfGit(browser);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('versions-7 · a version is recorded under the author\'s identity, or as Vivarium, and one that cannot be recorded never blocks saving and is retried at the next pause', async () => {
  const space = spaceWithIdentity();
  const lock = path.join(space, '.git', 'refs', 'heads', 'main.lock');
  const app = await launchVersions(space, { pauseMs: SOON });
  try {
    const { browser } = app;
    await openPart2(browser);
    await sleep(300);
    await typeAndSave(browser, space, BOATS);
    const first = await eventually(() => versionsOf(space, PART_2), (now) => now.length === 2, {
      timeout: 12_000,
      message: 'a version after the pause without typing',
    });
    const author = `${IDENTITY.name} <${IDENTITY.email}>`;
    assert.deepEqual(identityOf(space, first[0].id), [author, author], 'the version is not recorded under the identity of the space\'s git configuration');

    // The repository cannot be written to when the next pause ends.
    writeFileSync(lock, '');
    await typeAndSave(browser, space, FERRY);
    await sleep(SOON * 3);
    assert.equal(versionsOf(space, PART_2).length, 2, 'a version was recorded although the repository could not be written to');
    assert.ok(text(space, PART_2).includes(FERRY), 'the text was not saved while a version could not be recorded');
    assert.ok(bytesOf(space, first[0].id, PART_2).toString('utf8').includes(BOATS), 'the version recorded before is not what it was');

    // It is retried at the next pause, and holds what was saved.
    rmSync(lock);
    const retried = await eventually(() => versionsOf(space, PART_2), (now) => now.length === 3, {
      timeout: 12_000,
      message: 'the version retried at the next pause',
    });
    assert.ok(bytesOf(space, retried[0].id, PART_2).equals(bytes(space, PART_2)), 'the retried version does not hold part-2.md as it was saved');
  } finally {
    rmSync(lock, { force: true });
    await app.close();
    removeSpace(space);
  }

  // Without an identity anywhere, the version is Vivarium's own.
  const plain = spaceWithIdentity({ identity: false });
  const other = await launchVersions(plain, { pauseMs: SOON, env: OWN_CONFIG_ONLY });
  try {
    const { browser } = other;
    await openPart2(browser);
    await sleep(300);
    await typeAndSave(browser, plain, BOATS);
    const versions = await eventually(() => versionsOf(plain, PART_2), (now) => now.length === 2, {
      timeout: 12_000,
      message: 'a version after the pause without typing',
    });
    assert.deepEqual(identityOf(plain, versions[0].id), [FALLBACK, FALLBACK], 'the version is not recorded as Vivarium when no configuration has an identity');
  } finally {
    await other.close();
    removeSpace(plain);
  }
});
