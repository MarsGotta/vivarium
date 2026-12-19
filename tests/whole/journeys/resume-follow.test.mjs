// gdd:resume-2, gdd:resume-9 — Following the thread opens the last branch at the end of its last paragraph and keeps
// anything the author typed and has not saved yet; the resume offer belongs to opening the work, so pressing
// "Seguir en…" or choosing a branch in the navigator ends it.
//
// resume-2 types "Ahora." at the start of part 2's first paragraph and presses the offer less than 2 seconds
// later, before the pause that saves; a solution that reopens the file from disk loses the text, one that saves it
// twice or somewhere else leaves another file, and one that moves the cursor elsewhere is seen where the cursor is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { removeSpace, snapshot, snapshotDiff, text } from '../support/space.mjs';
import { eventually, openBranch, openWork, page, showsPhrase, type } from '../support/ui.mjs';
import {
  CLOSE_PART_2, NOW, PART_1, PART_2, PROSE_1, PROSE_2, TEXT, WHERE, WORK, at, branchesChangedAt, commitAt, launchAt, prepareSpace, readResume, resumePage,
  shownWords, touch, waitForOffer, writeWhereWeAre,
} from '../support/resume.mjs';

const OFFER = 'Seguir en la parte (II)';

/** A work closed on part 2 today, with part 2 the branch changed last: the prepared work of resume-2 and resume-9. */
function prepareClosedWork() {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT);
  commitAt(space, CLOSE_PART_2, at(9, 20, 5));
  branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });
  touch(space, 'tidewater/where-we-are.md', at(9, 20, 5));
  return space;
}

/**
 * Waits until neither "Dónde estamos" nor the offer is in the editor's area, and returns what is. Corrected for docs-1: the
 * navigator lists the document "Dónde estamos" as a row of its own, so the section is looked for in the editor, where the
 * resume draws it.
 */
function waitForResumeToEnd(browser, message) {
  return eventually(
    async () => ({ view: await readResume(browser, TEXT), words: (await page(browser, 'shownWords', 'editor')) ?? [] }),
    ({ view, words }) => view.offers.length === 0 && view.headings.filter((hit) => hit.inMain).length === 0 && !showsPhrase(words, 'Dónde estamos') && !showsPhrase(words, OFFER),
    { timeout: 6000, message },
  );
}

test('resume-2 · typing "Ahora." at the start of part 2 ends the resume view, keeps it there with the cursor after it, and 2 seconds later part-2.md holds "Ahora." once', async () => {
  const space = prepareClosedWork();
  const original = text(space, PART_2);
  assert.ok(original.includes(PROSE_2[0]), 'the prepared part 2 starts as the fixture says');
  const before = snapshot(space);
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await waitForOffer(browser, TEXT, { message: 'resume-2: the screen offering "Seguir en la parte (II)" above part 2' });

    // "Ahora." at the start of the first paragraph, less than 2 seconds before the button is pressed.
    await eventually(
      async () => {
        await page(browser, 'caretAfterText', 0, 0);
        await sleep(120);
        return resumePage(browser, 'caret');
      },
      (caret) => caret.placed && caret.block === 0 && caret.offset === 0 && caret.focused,
      { timeout: 6000, message: 'resume-2: the cursor at the start of part 2\'s first paragraph' },
    );
    const typedAt = await type(browser, 'Ahora.', { gap: 20 });
    assert.ok(!text(space, PART_2).includes('Ahora.'), 'part-2.md already holds "Ahora." before the author paused: the check cannot see unsaved text');
    // Corrected for the author's first use: typing in the text ends the resume view by itself, so the offer is no longer there
    // to press. What resume-2 protects stays: the typed words are kept where they were typed, the cursor stays after them,
    // and the file holds them once, after the pause that saves.
    const { view, words } = await waitForResumeToEnd(browser, 'resume-2: the screen no longer showing "Dónde estamos" or "Seguir en la parte (II)"');
    assert.ok(!showsPhrase(words, 'Dónde estamos') && !showsPhrase(words, OFFER), 'resume-2: the resume is still shown after typing');
    assert.equal(view.editor.title, 'Parte (II)', 'resume-2: part 2 is not open in the editor');
    assert.deepEqual(
      view.editor.blocks.map((b) => b.text),
      [`Ahora.${PROSE_2[0]}`, ...PROSE_2.slice(1)],
      'resume-2: the editor shows part 2 with "Ahora." where it was typed, at the start of the first paragraph, and the rest of the prose as it was',
    );
    const caret = await resumePage(browser, 'caret');
    assert.ok(caret.placed && caret.collapsed && caret.focused, `resume-2: the editor has no cursor with the focus: ${JSON.stringify(caret)}`);
    assert.equal(caret.block, 0, 'resume-2: the cursor moved out of the paragraph that was typed in');
    assert.equal(caret.offset, 'Ahora.'.length, 'resume-2: the cursor is not right after what was typed');

    // 2 seconds after the key, with no more typing, the file holds "Ahora." once, at the start of its first paragraph.
    const expected = original.replace(PROSE_2[0], `Ahora.${PROSE_2[0]}`);
    // resume-minors: following the thread neither saves the typing at once nor leaves it past the pause. The first poll that
    // sees "Ahora." in the file says when it was written: after the 2-second pause that follows the last key, not before it.
    let wroteAt = null;
    const saved = await eventually(() => {
      const source = text(space, PART_2);
      if (wroteAt === null && source.includes('Ahora.')) wroteAt = Date.now();
      return source;
    }, (source) => source.includes('Ahora.'), {
      timeout: Math.max(1000, typedAt + 4500 - Date.now()),
      interval: 50,
      message: 'resume-2: part-2.md holding "Ahora." after the pause that saves',
    });
    assert.ok(wroteAt - typedAt >= 1700, `resume-2: part-2.md held "Ahora." ${wroteAt - typedAt} ms after the last key, before the 2-second pause ended`);
    assert.ok(wroteAt - typedAt <= 3500, `resume-2: part-2.md held "Ahora." only ${wroteAt - typedAt} ms after the last key, well after the 2-second pause`);
    assert.equal(saved, expected, 'resume-2: part-2.md holds "Ahora." somewhere else, more than once, or changed other text');
    await sleep(3000);
    assert.equal(text(space, PART_2), expected, 'resume-2: part-2.md changed again with no more typing');
  } finally {
    await app.close();
  }
  assert.equal(snapshotDiff(before, snapshot(space)), `changed ${PART_2}`, 'resume-2: the session changed another file of the space, or none');
  removeSpace(space);
});

test('resume-reload-edges · choosing the part that is already open while the offer shows only ends the offer: the editor is not read again', async () => {
  const space = prepareClosedWork();
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await waitForOffer(browser, TEXT, { message: 'resume-reload-edges: the screen offering "Seguir en la parte (II)"' });
    // Reading the part again takes the editor off the screen for a moment and puts it back: that is watched, not the text.
    await browser.execute(() => {
      window.hiddenChanges = 0;
      new MutationObserver((records) => { window.hiddenChanges += records.length; }).observe(document.querySelector('.vv-prose').parentElement, { attributes: true, attributeFilter: ['hidden'] });
    });
    await openBranch(browser, 'Parte (II)');
    await waitForResumeToEnd(browser, 'resume-reload-edges: the offer ending');
    await sleep(300);
    assert.equal(await browser.execute(() => window.hiddenChanges), 0, 'resume-reload-edges: choosing the open part read it again');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('resume-2 · variation: pressing "Seguir en la parte (II)" with nothing typed puts the cursor at the end of the last paragraph and changes no byte of the space', async () => {
  const space = prepareClosedWork();
  const before = snapshot(space);
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await waitForOffer(browser, TEXT, { message: 'resume-2 (nothing typed): the screen offering "Seguir en la parte (II)"' });
    await page(browser, 'click', OFFER, null);
    const { view } = await waitForResumeToEnd(browser, 'resume-2 (nothing typed): the screen no longer showing "Dónde estamos" or "Seguir en la parte (II)"');
    assert.deepEqual(view.editor.blocks.map((b) => b.text), PROSE_2, 'resume-2 (nothing typed): the editor shows part 2 with another prose');
    const caret = await resumePage(browser, 'caret');
    assert.ok(caret.placed && caret.collapsed && caret.focused, `resume-2 (nothing typed): the editor has no cursor with the focus: ${JSON.stringify(caret)}`);
    assert.equal(caret.block, PROSE_2.length - 1, 'resume-2 (nothing typed): the cursor is not in the last paragraph');
    assert.equal(caret.offset, caret.length, 'resume-2 (nothing typed): the cursor is not at the end of the last paragraph');
    await sleep(3000);
  } finally {
    await app.close();
  }
  assert.equal(snapshotDiff(before, snapshot(space)), '', 'resume-2 (nothing typed): following the thread changed a file of the space');
  removeSpace(space);
});

test('resume-9 · choosing part 1 in the navigator opens part 1 with its prose and ends "Dónde estamos" and "Seguir en la parte (II)"', async () => {
  const space = prepareClosedWork();
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await waitForOffer(browser, TEXT, { message: 'resume-9: the screen offering "Seguir en la parte (II)" above part 2' });
    const shown = await openBranch(browser, 'Parte (I)');
    assert.deepEqual(shown.blocks.map((b) => b.text), PROSE_1, 'resume-9: part 1 is not open in the editor with its prose');
    const { view, words } = await waitForResumeToEnd(browser, 'resume-9: the screen no longer showing "Dónde estamos" or "Seguir en la parte (II)"');
    assert.ok(!showsPhrase(words, 'Dónde estamos'), 'resume-9: "Dónde estamos" is still shown after choosing a branch');
    assert.ok(!showsPhrase(words, OFFER), 'resume-9: "Seguir en la parte (II)" is still offered after choosing a branch');
    assert.deepEqual(view.lasts, [], 'resume-9: "Lo último que escribiste" is still shown after choosing a branch');
    assert.deepEqual(view.marked.map((row) => row.label), ['Parte (I)'], 'resume-9: the navigator does not mark part 1');
    assert.equal(view.editor.title, 'Parte (I)', 'resume-9: the editor does not show part 1 under its title');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('resume-9 · variation: choosing part 2, the branch already open below the offer, ends it too', async () => {
  const space = prepareClosedWork();
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    await waitForOffer(browser, TEXT, { message: 'resume-9 (part 2): the screen offering "Seguir en la parte (II)" above part 2' });
    await openBranch(browser, 'Parte (II)');
    const { view } = await waitForResumeToEnd(browser, 'resume-9 (part 2): the screen no longer showing "Dónde estamos" or "Seguir en la parte (II)" after choosing part 2');
    assert.deepEqual(view.editor.blocks.map((b) => b.text), PROSE_2, 'resume-9 (part 2): the editor does not show part 2 with its prose');
    assert.deepEqual(view.marked.map((row) => row.label), ['Parte (II)'], 'resume-9 (part 2): the navigator does not mark part 2');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('resume-1 · variation: «Dónde estamos» shows a link as its text, opens the part a link names and leaves any other target as plain text', async () => {
  const space = prepareSpace();
  const branch = PART_1.replace(`${WORK}/`, '');
  writeWhereWeAre(space, `Sigue [la parte I de Nora](${branch}#inicio) y también [una nota suelta](../../etc/passwd.md) en [la web](https://example.org/x).`);
  commitAt(space, CLOSE_PART_2, at(9, 20, 5));
  branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });
  touch(space, WHERE, at(9, 20, 5));
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    const shown = await eventually(
      () => browser.execute(() => document.querySelector('vv-resume-section .text')?.textContent.replace(/\s+/g, ' ').trim()),
      (value) => value?.includes('parte I de Nora'),
      { message: 'the text of «Dónde estamos»' },
    );
    assert.equal(shown, 'Sigue la parte I de Nora y también una nota suelta en la web.');
    await page(browser, 'click', 'la parte I de Nora', null);
    const opened = await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (I)', { message: 'the part the link names' });
    assert.deepEqual(opened.blocks.map((b) => b.text), PROSE_1);
  } finally {
    await app.close();
  }
  removeSpace(space);
});

test('resume-1 · variation: «Dónde estamos» shows its strong and emphasised words as such, never their Markdown markers', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, 'Sigue **la parte II** con *calma* y _sin prisa_.');
  commitAt(space, CLOSE_PART_2, at(9, 20, 5));
  branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });
  touch(space, WHERE, at(9, 20, 5));
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    const shown = await eventually(
      () => browser.execute(() => {
        const text = document.querySelector('vv-resume-section .text');
        return text && {
          text: text.textContent.replace(/\s+/g, ' ').trim(),
          strong: [...text.querySelectorAll('strong')].map((el) => el.textContent),
          em: [...text.querySelectorAll('em')].map((el) => el.textContent),
        };
      }),
      (value) => value?.text.includes('la parte II'),
      { message: 'the text of «Dónde estamos»' },
    );
    assert.equal(shown.text, 'Sigue la parte II con calma y sin prisa.');
    assert.deepEqual(shown.strong, ['la parte II']);
    assert.deepEqual(shown.em, ['calma', 'sin prisa']);
  } finally {
    await app.close();
  }
  removeSpace(space);
});
