// gdd:writing-11 — The version moved aside by an interrupted save is available on reopening.
import assert from 'node:assert/strict';
import { existsSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { assertSameBytes } from '../support/bytes.mjs';
import { holdSaveOf } from '../support/hold-rename.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { bytes, makeSpace, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { expandAll, openBranch, openWork, typeAtEnd } from '../support/ui.mjs';

const LAST = 'Durante un rato solo se oyó el agua contra los pilotes. En el bar del puerto alguien silbaba una canción con una tristeza que no era suya.';
const TYPED = 'Theo no dijo nada.';

// The save Vivarium itself makes is interrupted: the app is stopped in front of the call that puts its
// new text in place, which is the moment between moving part-2.md aside and putting the file back, so
// the only copy of the part lies under the name the save gave it. Nothing is prepared by hand: a build
// whose save leaves the part under a name recovery does not know cannot pass this.
test('writing-11 · a save that stops between moving part 2 aside and putting the new text in its place leaves part 2 back at its path when the work opens again', async (t) => {
  const space = makeSpace();
  const folder = path.join(space, CHAPTER_5);
  const hold = holdSaveOf('part-2.md');
  const original = bytes(space, PART_2);
  const before = snapshot(space);
  let app = await launchApp(space, { env: hold.env });
  t.after(async () => {
    hold.releaseAll();
    try {
      await app?.close();
    } finally {
      hold.dispose();
      removeSpace(space);
    }
  });

  // The author writes, and the save stops in front of the call that moves part-2.md aside.
  const { browser } = app;
  await openWork(browser);
  await expandAll(browser);
  await openBranch(browser, 'Parte (II)');
  await sleep(500);
  const lastKey = await typeAtEnd(browser, -1, ` ${TYPED}`, { gap: 30 });
  await hold.reached(1, { timeout: Math.max(0, lastKey + 9000 - Date.now()) });
  hold.release(1);
  const listing = readdirSync(folder).join(', ');
  assert.ok(await hold.reachedWithin(2, 5000), `the save going on to the call that puts the new text in place (its first call: ${hold.call(1)}; the folder holds ${listing})`);

  // Vivarium stops there, in the middle of its save.
  assert.ok(!existsSync(path.join(space, PART_2)), `part-2.md is not at its path in the middle of the save (${hold.call(2)}; the folder holds ${listing})`);
  assert.equal(readdirSync(folder).filter((name) => name.includes('.vivarium-old-')).length, 1, `the save moved part 2 aside under a name of its own (the folder holds ${listing})`);
  await app.crash();

  // The work opens again on the folder as the crash left it.
  app = await launchApp(space);
  await openWork(app.browser);
  await expandAll(app.browser);
  const editor = await openBranch(app.browser, 'Parte (II)');

  assert.equal(editor.blocks.at(-1)?.text, LAST, 'part 2 opens with its own last paragraph');
  assertSameBytes(bytes(space, PART_2), original, 'part-2.md has its original bytes at its original path');
  assert.deepEqual(readdirSync(folder).filter((name) => name.includes('.vivarium-old-')), [], 'no backup is left beside the restored part');
  const diff = snapshotDiff(before, snapshot(space));
  assert.ok(!/(^|\n)(changed|removed) /.test(diff), `nothing in the space changed or went missing: ${diff}`);
});
