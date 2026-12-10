// gdd:writing-14 — Vivarium writes nothing in the author space except the parts the author edits or adds.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { bytes, git, makeSpace, removeSpace, snapshot, snapshotDiff, splitBranch } from '../support/space.mjs';
import { addPartToChapter5, closeWork, eventually, expandAll, openBranch, openWork, page, type, typeAtEnd } from '../support/ui.mjs';

const PARAGRAPH = 'El faro seguía apagado.';
const STATUS = ['status', '--porcelain', '--untracked-files=all', '--ignored'];

test('writing-14 · a session that adds part 3 and writes "El faro seguía apagado." leaves only part-3.md new in git, with exactly that paragraph', async () => {
  const space = makeSpace();
  const statusBefore = git(space, ...STATUS);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await addPartToChapter5(browser);
    await eventually(() => page(browser, 'editor'), (e) => e.exists && e.title === 'Parte (III)' && e.focused, {
      timeout: 5000,
      message: 'part 3 open in the editor, ready to write',
    });
    await type(browser, PARAGRAPH, { gap: 40 });
    await sleep(2500);
    await closeWork(browser);
    await sleep(500);

    await openWork(browser);
    await expandAll(browser);
    const reopened = await openBranch(browser, 'Parte (III)');
    assert.deepEqual(reopened.blocks.map((b) => b.text).filter(Boolean), [PARAGRAPH], 'the editor shows part 3 with exactly one paragraph, "El faro seguía apagado."');
    await sleep(2500);
  } finally {
    await app.close();
  }
  const { body } = splitBranch(bytes(space, `${CHAPTER_5}/part-3.md`));
  assert.match(body, /^(\r?\n)*El faro seguía apagado\.(\r?\n)?$/, `the prose of part-3.md after its front matter is exactly that paragraph: ${JSON.stringify(body)}`);
  // Corrected for versions-2: closing the work records what was saved as a version, so the new part is no longer
  // untracked. The session still writes nothing but the author's changes: that version holds the new part alone.
  const statusAfter = git(space, ...STATUS);
  assert.equal(statusAfter, statusBefore, 'git status prints a line it did not print before the session');
  assert.deepEqual(
    git(space, 'show', '--name-only', '--format=', 'HEAD').split('\n').filter(Boolean),
    [`${CHAPTER_5}/part-3.md`],
    'the version recorded when the work closed holds the new part, and nothing else',
  );
  removeSpace(space);
});

// Files that already lie beside the ones Vivarium writes, named the way programs name their temporary
// or backup files. They are the author's (or another program's) and Vivarium never touches them,
// whatever name it uses for its own scratch file.
const LOOKALIKES = (name) => [
  `.${name}.vivarium-tmp`, `.${name}.tmp`, `.${name}.swp`, `.${name}.new`, `.${name}.part`, `.${name}.partial`,
  `.${name}.lock`, `.${name}.autosave`, `.${name}.writing`, `.${name}.vivarium`, `.#${name}`, `.vivarium-${name}.tmp`,
  `${name}.tmp`, `${name}.new`, `${name}.bak`, `${name}.orig`, `${name}.vivarium-tmp`, `${name}~`,
];

test('writing-14 · variation: files named like temporary ones beside part-2.md and beside the part it adds are still there, byte for byte, after a session that edits part 2 and adds part 3', async () => {
  const space = makeSpace();
  const decoys = [...LOOKALIKES('part-2.md'), ...LOOKALIKES('part-3.md')].map((name, n) => [`${CHAPTER_5}/${name}`, `Esto no es de Vivarium (${n}): ${name}\n`]);
  for (const [rel, content] of decoys) writeFileSync(path.join(space, rel), content);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'Files that look like temporary ones');
  const statusBefore = git(space, ...STATUS);
  assert.equal(statusBefore, '', 'the prepared space is clean');
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)');
    await sleep(500);
    await typeAtEnd(browser, -1, ' Se hizo de noche.', { gap: 30 });
    await sleep(3000);
    await addPartToChapter5(browser);
    await eventually(() => page(browser, 'editor'), (e) => e.exists && e.title === 'Parte (III)' && e.focused, {
      timeout: 5000,
      message: 'part 3 open in the editor, ready to write',
    });
    await sleep(1000);
  } finally {
    await app.close();
  }
  for (const [rel, content] of decoys) {
    const now = (() => {
      try {
        return bytes(space, rel).toString('utf8');
      } catch {
        return null;
      }
    })();
    assert.equal(now, content, `${rel} was already there and Vivarium ${now === null ? 'removed it' : 'changed it'}`);
  }
  assert.equal(
    snapshotDiff(before, snapshot(space)),
    `changed ${PART_2}\nadded ${CHAPTER_5}/part-3.md`,
    'the session changed part 2 and added part 3, and nothing else in the space',
  );
  assert.equal(
    git(space, ...STATUS),
    ` M ${PART_2}\n?? ${CHAPTER_5}/part-3.md\n`,
    'git status prints exactly the edited part and the added one',
  );
  removeSpace(space);
});
