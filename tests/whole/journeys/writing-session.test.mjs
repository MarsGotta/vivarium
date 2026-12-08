// gdd:writing-14 — Vivarium writes nothing in the author space except the parts the author edits or adds.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { CHAPTER_5 } from '../support/paths.mjs';
import { git, makeSpace, removeSpace, splitBranch, bytes } from '../support/space.mjs';
import { addPartToChapter5, closeWork, eventually, expandAll, openBranch, openWork, page, type } from '../support/ui.mjs';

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
  const statusAfter = git(space, ...STATUS);
  assert.equal(
    statusAfter,
    `${statusBefore}?? ${CHAPTER_5}/part-3.md\n`,
    'git status prints the lines it printed before the session plus exactly one, the new part',
  );
  removeSpace(space);
});
