// gdd:writing-9 — Adding a branch inside another creates "<level>-<n>.md", with the level's identifier
// from the kit and the next number among that branch's own children of that level, front matter with
// type Branch, its level, a title, status draft and its order, and an empty body.
// gdd:writing-17 — Adding a branch never overwrites a file already there: when "<level>-<n>.md" is
// taken by a file that is not a branch, the new branch takes the next free number.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { CHAPTER_5 } from '../support/paths.mjs';
import { bytes, frontMatterFields, makeSpace, removeSpace, snapshot, snapshotDiff, splitBranch } from '../support/space.mjs';
import { addPartToChapter5, eventually, openWork, page, rowsInside } from '../support/ui.mjs';

const EPISODE_3 = 'tidewater/branches/ep3-harvest-festival';
const PLACEHOLDER = 'Empieza a escribir…'; // the empty branch as drawn in design/canvas/EstadosEditor.dc.html

/** Asserts `rel` is a new, empty part of chapter 5 with the front matter the rule asks for. */
function assertNewPart(space, rel, order) {
  const file = bytes(space, rel);
  const { bom, frontMatter, body } = splitBranch(file);
  assert.equal(bom.length, 0, `${rel} starts without a byte order mark`);
  assert.match(frontMatter, /^---\r?\n/, `${rel} starts with front matter`);
  const fields = frontMatterFields(frontMatter);
  assert.equal(fields.type, 'Branch', `${rel} has type "Branch"`);
  assert.equal(fields['x-vivarium-level'], 'part', `${rel} has "x-vivarium-level" part`);
  assert.equal(fields.status, 'draft', `${rel} has status "draft"`);
  assert.equal(fields['x-vivarium-order'], String(order), `${rel} has "x-vivarium-order" ${order}`);
  assert.ok((fields.title ?? '').trim().length > 0, `${rel} has a title: ${frontMatter}`);
  assert.match(body, /^\s*$/, `${rel} has no prose: ${JSON.stringify(body)}`);
}

/** The editor shows a new, empty branch under `title`, with the caret in it. */
async function assertReadyToWrite(browser, title) {
  const shown = await eventually(() => page(browser, 'editor'), (e) => e.exists && e.title === title, {
    timeout: 5000,
    message: `the new part open in the editor as "${title}"`,
  });
  const prose = shown.blocks.map((b) => b.text).filter((t) => t && t !== PLACEHOLDER);
  assert.deepEqual(prose, [], `the new part opens with no prose; the editor shows: ${shown.text}`);
  const focused = await eventually(() => page(browser, 'editor'), (e) => e.focused, { timeout: 3000, message: 'the caret in the new part' });
  assert.ok(focused.focused, 'the new part is ready to write: the caret is in its editor');
}

test('writing-9 · adding a part to chapter 5 creates "part-3.md", a draft with order 3 and no prose, shown after part 2 and open to write', async () => {
  const space = makeSpace({
    additions: [
      ['space-additions/ch-04-low-tide', `${EPISODE_3}/ch-04-low-tide`],
      ['space-additions/notes.md', `${CHAPTER_5}/notes.md`],
    ],
  });
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await addPartToChapter5(browser);
    const added = `${CHAPTER_5}/part-3.md`;
    await eventually(() => snapshotDiff(before, snapshot(space)), (d) => d !== '', { timeout: 5000, message: 'a new file in "ch-05-iris"' });
    await sleep(500);
    assert.equal(snapshotDiff(before, snapshot(space)), `added ${added}`, '"ch-05-iris" holds one new file, "part-3.md", and nothing else changed');
    assertNewPart(space, added, 3);

    const rows = await page(browser, 'rows');
    const parts = rowsInside(rows, 'Capítulo 5').map((r) => `${r.label} · ${r.status}`);
    assert.deepEqual(parts, ['Parte (I) · publicada', 'Parte (II) · borrador', 'Parte (III) · borrador'], 'the navigator shows part 3 after part 2, marked draft');
    assert.ok(!rows.some((r) => /notes/i.test(r.text)), 'the navigator has no entry for notes.md');

    await assertReadyToWrite(browser, 'Parte (III)');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('writing-17 · when "part-3.md" is a plain note, adding a part leaves it byte for byte and creates "part-4.md" with order 3', async () => {
  const space = makeSpace({ additions: [['space-additions/part-3-ideas.md', `${CHAPTER_5}/part-3.md`]] });
  const note = bytes(space, `${CHAPTER_5}/part-3.md`);
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await addPartToChapter5(browser);
    const added = `${CHAPTER_5}/part-4.md`;
    await eventually(() => snapshotDiff(before, snapshot(space)), (d) => d !== '', { timeout: 5000, message: 'a new file in "ch-05-iris"' });
    await sleep(500);
    assert.ok(bytes(space, `${CHAPTER_5}/part-3.md`).equals(note), '"part-3.md" is byte for byte as it was');
    assert.equal(snapshotDiff(before, snapshot(space)), `added ${added}`, '"ch-05-iris" holds one new file, "part-4.md", and nothing else changed');
    assertNewPart(space, added, 3);

    const rows = await page(browser, 'rows');
    const parts = rowsInside(rows, 'Capítulo 5');
    assert.equal(parts.length, 3, `chapter 5 lists its two parts and the new one, and nothing for "part-3.md": ${parts.map((r) => r.text).join(' | ')}`);
    assert.deepEqual(parts.slice(0, 2).map((r) => r.label), ['Parte (I)', 'Parte (II)'], 'parts 1 and 2 come first');
    assert.match(parts[2].label, /^Parte \(/, `the new part comes after part 2: ${parts[2].text}`);
    assert.equal(parts[2].status, 'borrador', 'the new part is marked draft');
    assert.ok(!rows.some((r) => /part-3|Ideas para/i.test(r.text)), 'the navigator has no entry for "part-3.md"');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
