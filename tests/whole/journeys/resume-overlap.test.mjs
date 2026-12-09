// gdd:resume-2 — The author keeps what they just typed even when two library opens overlap.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { bytes, removeSpace, snapshot, snapshotDiff, text } from '../support/space.mjs';
import { eventually, finishAnimations, page, pageHelpers, type, waitForLibrary } from '../support/ui.mjs';
import { NOW, PART_2, PROSE_2, at, branchesChangedAt, launchAt, prepareSpace } from '../support/resume.mjs';

// Give the first work a larger tree so its open can finish after the second. Its branch has a
// different title and belongs to a different work, so a stale open can also disrupt the save.
function addLargerWork(space) {
  const work = path.join(space, 'stillwater');
  const branches = path.join(work, 'branches', 'episode');
  mkdirSync(branches, { recursive: true });
  writeFileSync(path.join(work, 'index.md'), text(space, 'tidewater/index.md').replace('Tidewater', 'Stillwater'));
  writeFileSync(path.join(branches, 'branch.md'), '---\ntype: Branch\nx-vivarium-level: episode\ntitle: Otra orilla\n---\n\nSubió la marea.\n');
  for (let number = 1; number <= 3000; number++) {
    writeFileSync(
      path.join(branches, `part-${number}.md`),
      `---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: ${number + 2}\nstatus: stable\n---\n\nSubió la marea.\n`,
    );
  }
}

const CLICK_BOTH = `
  (${finishAnimations.toString()})();
  const H = (${pageHelpers.toString()})();
  const clicked = [];
  const record = (event) => clicked.push(event.target.textContent.trim());
  document.addEventListener('click', record);
  try {
    H.click('Stillwater', null);
    H.click('Tidewater', null);
  } finally {
    document.removeEventListener('click', record);
  }
  return clicked;
`;

test('resume-2 · variation: overlapping library opens keep the text typed in the last work chosen', async (t) => {
  const space = prepareSpace();
  t.after(() => removeSpace(space));
  addLargerWork(space);
  branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });
  const original = text(space, PART_2);
  assert.ok(original.includes(PROSE_2[0]), 'the fixture has the paragraph where the author will type');
  const expected = Buffer.from(original.replace(PROSE_2[0], `Ahora.${PROSE_2[0]}`));
  const before = snapshot(space);
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    // Dispatch both clicks in one browser turn, before either open can apply its asynchronous result.
    assert.deepEqual(await browser.execute(CLICK_BOTH), ['Stillwater', 'Tidewater'], 'both library clicks reached their work buttons');
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', {
      message: 'Tidewater opens on part 2 after both library clicks',
    });
    await page(browser, 'caretAfterText', 0, 0);
    await type(browser, 'Ahora.', { gap: 0 });
    await eventually(() => bytes(space, PART_2), (saved) => saved.equals(expected), {
      timeout: 8000,
      message: 'part 2 saves exactly the bytes typed into the last work chosen',
    });
    const shown = await page(browser, 'editor');
    assert.equal(shown.title, 'Parte (II)', 'the earlier open did not replace part 2');
    assert.deepEqual(shown.blocks.map((block) => block.text), [`Ahora.${PROSE_2[0]}`, ...PROSE_2.slice(1)]);
  } finally {
    await app.close();
  }
  assert.equal(snapshotDiff(before, snapshot(space)), `changed ${PART_2}`);
});
