// gdd:writing-10, gdd:writing-11, gdd:writing-12 — When a file changes outside Vivarium, Vivarium
// reloads it and never overwrites the outside change.
import assert from 'node:assert/strict';
import { renameSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { appendTo, assertSameBytes } from '../support/bytes.mjs';
import { PART_2 } from '../support/paths.mjs';
import { bytes, makeSpace, removeSpace, replaceLastParagraph, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, typeAtEnd } from '../support/ui.mjs';

const LAST = 'Durante un rato solo se oyó el agua contra los pilotes. En el bar del puerto alguien silbaba una canción con una tristeza que no era suya.';
const OUTSIDE = 'La marea subía.';
const MINE = 'Theo no dijo nada.';

/** Another program writing a file: in place (truncate and write), or as editors often do, a new file renamed over it. */
function writeAsAnotherProgram(space, rel, content, { atomic = false } = {}) {
  const file = path.join(space, rel);
  if (!atomic) return writeFileSync(file, content);
  const temp = path.join(path.dirname(file), `.${path.basename(file)}.otro-programa~`);
  writeFileSync(temp, content);
  renameSync(temp, file);
}

async function openPart2(browser) {
  await openWork(browser);
  await expandAll(browser);
  return openBranch(browser, 'Parte (II)');
}

const blocksOf = (shown) => shown.blocks.map((b) => b.text);

test('writing-10 · with nothing unsaved, an outside edit of the last paragraph shows "La marea subía." within 2 seconds and the file keeps what the other program wrote', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const opened = await openPart2(browser);
    assert.equal(blocksOf(opened).at(-1), LAST, 'part 2 opens with its own last paragraph');
    await sleep(2500); // part 2 is open with everything saved
    const before = snapshot(space);

    const theirs = replaceLastParagraph(bytes(space, PART_2), OUTSIDE);
    const wroteAt = Date.now();
    writeAsAnotherProgram(space, PART_2, theirs);
    const shown = await eventually(() => page(browser, 'editor'), (e) => e.exists && blocksOf(e).at(-1) === OUTSIDE, {
      timeout: Math.max(0, wroteAt + 2000 - Date.now()),
      message: 'the editor showing "La marea subía." as the last paragraph within 2 seconds of the outside edit',
    });
    assert.deepEqual(blocksOf(shown).slice(0, -1), blocksOf(opened).slice(0, -1), 'the other paragraphs are still shown as they were');

    await sleep(3000); // a save or an echo of the reload would land by now
    assertSameBytes(bytes(space, PART_2), theirs, 'part-2.md holds exactly what the other program wrote');
    const diff = snapshotDiff(before, snapshot(space));
    assert.equal(diff, `changed ${PART_2}`, 'nothing but the other program\'s edit changed in the space');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

/**
 * Part 2 open, "Theo no dijo nada." typed at the end of the last paragraph, and before the 2-second
 * pause another program replaces that paragraph with "La marea subía." (a new file renamed over it).
 */
async function conflict(browser, space) {
  await openPart2(browser);
  await sleep(500);
  const original = bytes(space, PART_2);
  const lastKey = await typeAtEnd(browser, -1, ` ${MINE}`, { gap: 30 });
  const theirs = replaceLastParagraph(original, OUTSIDE);
  writeAsAnotherProgram(space, PART_2, theirs, { atomic: true });
  const wroteAfter = Date.now() - lastKey;
  assert.ok(wroteAfter < 1000, `the other program wrote ${wroteAfter} ms after the last key; the check needs it well before the 2-second pause`);
  return { original, theirs, lastKey };
}

/** The question on screen, opened to show both versions when it draws them behind "Ver diferencias". */
async function questionShowingBoth(browser) {
  const words = await eventually(() => page(browser, 'shownWords', 'dialog'), (w) => Array.isArray(w) && w.length > 0, {
    timeout: 5000,
    message: 'Vivarium asking which version of part 2 to keep',
  });
  const both = (w) => w.join(' ').includes(MINE) && w.join(' ').includes(OUTSIDE);
  if (both(words)) return words;
  if ((await page(browser, 'find', 'Ver diferencias', 'dialog')).length) await page(browser, 'click', 'Ver diferencias', 'dialog');
  return eventually(() => page(browser, 'shownWords', null), both, {
    timeout: 3000,
    message: `the question showing both versions, "${MINE}" and "${OUTSIDE}"`,
  });
}

test('writing-11 · an outside edit while "Theo no dijo nada." is unsaved leaves the file as the other program wrote it and asks which version to keep, showing both', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const { theirs, lastKey } = await conflict(browser, space);

    await questionShowingBoth(browser);
    // The choice as drawn in design/canvas/EstadosEditor.dc.html ("Cambios hechos fuera de Vivarium").
    for (const choice of ['Mantener la mía', 'Seguir con la de fuera']) {
      assert.ok((await page(browser, 'find', choice, 'dialog')).length > 0, `the question offers "${choice}"`);
    }
    const editor = await page(browser, 'editor');
    assert.ok(editor.text.includes(MINE), `the author's unsaved text stays in the editor; it shows: ${editor.text}`);

    // Past the pause that would have saved it: the outside version is still on disk, the question still open.
    await sleep(Math.max(0, lastKey + 4500 - Date.now()));
    assertSameBytes(bytes(space, PART_2), theirs, 'part-2.md still holds what the other program wrote');
    assert.ok((await page(browser, 'regionExists', 'dialog')), 'the question is still waiting for the author\'s choice');
    assert.ok((await page(browser, 'editor')).text.includes(MINE), 'the author\'s unsaved text is still in the editor until they choose');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('writing-12 · choosing their own version writes "Theo no dijo nada." over "La marea subía." only after the choice', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const { original, theirs, lastKey } = await conflict(browser, space);
    await questionShowingBoth(browser);
    await sleep(Math.max(0, lastKey + 3500 - Date.now()));
    assertSameBytes(bytes(space, PART_2), theirs, 'before the choice, part-2.md holds the other program\'s version');

    await page(browser, 'click', 'Mantener la mía', 'dialog');
    const mine = appendTo(original, LAST, ` ${MINE}`);
    await eventually(() => bytes(space, PART_2), (b) => b.equals(mine), {
      timeout: 4000,
      message: 'part-2.md holding the author\'s version after "Mantener la mía"',
    }).catch(() => assertSameBytes(bytes(space, PART_2), mine, 'part-2.md holds the author\'s version, "Theo no dijo nada." and not "La marea subía."'));
    const saved = bytes(space, PART_2).toString('utf8');
    assert.ok(saved.includes(MINE) && !saved.includes(OUTSIDE), 'part-2.md holds "Theo no dijo nada." and not "La marea subía."');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
