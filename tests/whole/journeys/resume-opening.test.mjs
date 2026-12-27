// gdd:resume-1, gdd:resume-7, gdd:resume-3, gdd:resume-8 — Opening a work shows "Dónde estamos" with the day it
// was written, and offers to follow the thread at the branch whose file changed last, with the day and time it
// changed, or at no branch when the work has none.
//
// Each test prepares the work as its scenario says (the history of "where-we-are.md" in git, the times its
// branch files were changed), starts the debug build with the clock fixed by VIVARIUM_DEBUG_NOW, opens the
// work from the library, and reads what the screen shows: the section, the offer, the part open below them and
// the row the navigator marks. A wrong solution that takes the day from the wrong place, follows the wrong
// branch or shows the offer in the wrong place fails the exact text, the exact time or the order on screen.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { openWork, showsPhrase } from '../support/ui.mjs';
import {
  CLOSE_PART_2, NOW, PROSE_1, PROSE_2, TEXT, WHERE, at, branchesChangedAt, chooseWork, commitAt, git, launchAt, prepareSpace,
  readResume, modifiedTimes, removeBranches, shownWords, touch, waitForOffer, waitForSection, writeWhereWeAre,
} from '../support/resume.mjs';

const middle = (box) => (box.top + box.bottom) / 2;

/**
 * "Dónde estamos" with `day` beside its name, then the text, then the offer with its time, all above the title of the part
 * open in the editor, and the navigator marking `marked`.
 */
function assertResume(view, { id, prose, day, offer, last, title, marked }) {
  const inMain = (list) => list.filter((hit) => hit.inMain);
  const [heading, ...otherHeadings] = inMain(view.headings);
  assert.ok(heading, `${id}: the editor's area shows no "Dónde estamos" section; it shows: ${JSON.stringify(view.headings.map((h) => h.text))}`);
  assert.equal(otherHeadings.length, 0, `${id}: "Dónde estamos" is shown more than once in the editor's area`);
  const days = inMain(view.days);
  assert.equal(days.length, 1, `${id}: "Dónde estamos" should say once when it was written or edited; the screen says: ${JSON.stringify(view.days.map((d) => d.text))}`);
  assert.equal(days[0].text.replace(/^·\s*/, ''), day, `${id}: "Dónde estamos" says when it was written or edited as "${days[0].text}"`);
  assert.ok(Math.abs(middle(days[0].box) - middle(heading.box)) < 12 && days[0].box.left >= heading.box.right - 1, `${id}: the day sits beside the name "Dónde estamos", on its line: ${JSON.stringify({ heading: heading.box, day: days[0].box })}`);
  const paragraphs = inMain(view.paragraphs);
  assert.equal(paragraphs.length, 1, `${id}: the section shows the text "${prose}" once; the screen shows it ${paragraphs.length} times`);
  assert.ok(paragraphs[0].box.top >= heading.box.bottom - 1, `${id}: the text sits below the name "Dónde estamos"`);

  const [button, ...otherOffers] = inMain(view.offers);
  assert.ok(button, `${id}: the editor's area offers no "Seguir en…"; the screen offers: ${JSON.stringify(view.offers.map((o) => o.text))}`);
  assert.equal(otherOffers.length, 0, `${id}: more than one "Seguir en…" is offered`);
  assert.equal(button.text, offer, `${id}: the offer reads "${button.text}"`);
  assert.ok(button.box.top >= paragraphs[0].box.bottom - 1, `${id}: the offer sits below the text of "Dónde estamos"`);
  const times = inMain(view.lasts);
  assert.equal(times.length, 1, `${id}: the offer should say when the author last wrote, once; the screen says: ${JSON.stringify(view.lasts.map((l) => l.text))}`);
  assert.equal(times[0].text, last, `${id}: the offer says "${times[0].text}"`);
  assert.ok(Math.abs(middle(times[0].box) - middle(button.box)) < 12 && times[0].box.left >= button.box.right - 1, `${id}: the time sits beside the offer, on its line`);

  assert.equal(view.title?.text, title, `${id}: the editor below shows "${view.title?.text}"`);
  assert.ok(button.box.bottom <= view.title.box.top + 1 && heading.box.bottom <= view.title.box.top + 1, `${id}: the section sits above the open part, not below it or beside it`);
  assert.deepEqual(view.marked.map((row) => row.label), [marked], `${id}: the navigator marks ${JSON.stringify(view.marked.map((row) => row.label))}`);
}

const assertEditorShows = (view, prose, id) =>
  assert.deepEqual(view.editor.blocks.map((b) => b.text), prose, `${id}: the editor below the section shows the prose of the part to follow, and only it`);

test('resume-1 · after the close of part 2, opening the work shows "Dónde estamos" written when the cycle closed today, and offers part 2 with the time it changed, above part 2 open', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT);
  commitAt(space, CLOSE_PART_2, at(9, 20, 5));
  branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });
  touch(space, WHERE, at(9, 20, 5));
  const before = snapshot(space);
  const times = modifiedTimes(space);
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await chooseWork(browser);
    await waitForSection(browser, TEXT, { message: 'resume-1: "Dónde estamos" with the text the close saved' });
    const view = await waitForOffer(browser, TEXT, { message: 'resume-1: the offer "Seguir en la parte (II)"' });
    assertResume(view, {
      id: 'resume-1', prose: TEXT, day: 'escrito al cerrar el ciclo, hoy', offer: 'Seguir en la parte (II)',
      last: 'Lo último que escribiste, hoy a las 19:40', title: 'Parte (II)', marked: 'Parte (II)',
    });
    assertEditorShows(view, PROSE_2, 'resume-1');
    await sleep(2500);
  } finally {
    await app.close();
  }
  // Vivarium writes nothing to remember where the author is: no file changed, nor was it touched, so the thread is still there next time.
  assert.equal(snapshotDiff(before, snapshot(space)), '', 'resume-1: opening the work changed a file of the space');
  assert.deepEqual(modifiedTimes(space), times, 'resume-1: opening the work touched a file of the space: its modification time moved, and the next resume would follow another thread');
  removeSpace(space);
});

test('resume-1 · variation: with the clock shortly after midnight, a close finished the evening before reads "ayer", and part 2 changed at 23:50 reads "ayer a las 23:50"', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT);
  commitAt(space, CLOSE_PART_2, at(9, 20, 5));
  branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 23, 50) });
  touch(space, WHERE, at(9, 20, 5));
  const app = await launchAt(space, at(10, 0, 10));
  try {
    const { browser } = app;
    await chooseWork(browser);
    const view = await waitForOffer(browser, TEXT, { message: 'resume-1 (the day after): the offer "Seguir en la parte (II)"' });
    assertResume(view, {
      id: 'resume-1 (the day after)', prose: TEXT, day: 'escrito al cerrar el ciclo, ayer', offer: 'Seguir en la parte (II)',
      last: 'Lo último que escribiste, ayer a las 23:50', title: 'Parte (II)', marked: 'Parte (II)',
    });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('resume-7 · a published part is not followed while another is still to publish, even when it changed last: "Seguir en la parte (II)" at yesterday 23:00, above part 2 open and marked', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT);
  commitAt(space, CLOSE_PART_2, at(9, 20, 5));
  // Part 1 is published (its status is "stable" in the prepared space); part 2 is the draft, changed yesterday at 23:00.
  branchesChangedAt(space, { part1: at(9, 18, 10), part2: at(8, 23, 0) });
  touch(space, WHERE, at(9, 20, 5));
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await chooseWork(browser);
    const view = await waitForOffer(browser, TEXT, { message: 'resume-7: the offer "Seguir en la parte (II)"' });
    assertResume(view, {
      id: 'resume-7', prose: TEXT, day: 'escrito al cerrar el ciclo, hoy', offer: 'Seguir en la parte (II)',
      last: 'Lo último que escribiste, ayer a las 23:00', title: 'Parte (II)', marked: 'Parte (II)',
    });
    assertEditorShows(view, PROSE_2, 'resume-7');
    assert.ok(!showsPhrase(await shownWords(browser), 'Seguir en la parte (I)'), 'resume-7: part 1 is offered too');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('resume-3 · a work without "where-we-are.md" shows no "Dónde estamos" and offers only "Seguir en la parte (II)" with today 19:40, above part 2 open', async () => {
  const space = prepareSpace();
  branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await openWork(browser);
    const view = await waitForOffer(browser, null, { message: 'resume-3: the offer "Seguir en la parte (II)"' });
    const [button, ...others] = view.offers.filter((hit) => hit.inMain);
    assert.ok(button && others.length === 0, `resume-3: the editor's area should offer "Seguir en…" once; the screen offers: ${JSON.stringify(view.offers.map((o) => o.text))}`);
    assert.equal(button.text, 'Seguir en la parte (II)', 'resume-3: the offer reads differently');
    const times = view.lasts.filter((hit) => hit.inMain);
    assert.deepEqual(times.map((t) => t.text), ['Lo último que escribiste, hoy a las 19:40'], 'resume-3: the offer says when the author last wrote');
    assert.ok(Math.abs(middle(times[0].box) - middle(button.box)) < 12 && times[0].box.left >= button.box.right - 1, 'resume-3: the time sits beside the offer, on its line');
    assert.equal(view.title?.text, 'Parte (II)', 'resume-3: the editor below shows another part');
    assert.ok(button.box.bottom <= view.title.box.top + 1, 'resume-3: the offer sits above the open part');
    assertEditorShows(view, PROSE_2, 'resume-3');
    assert.deepEqual(view.marked.map((row) => row.label), ['Parte (II)'], 'resume-3: the navigator does not mark part 2');
    await sleep(800);
    const settled = await readResume(browser, null);
    assert.deepEqual(settled.headings, [], 'resume-3: a "Dónde estamos" is shown');
    assert.ok(!showsPhrase(await shownWords(browser), 'Dónde estamos'), 'resume-3: "Dónde estamos" is shown somewhere on the screen of a work that has none');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('resume-8 · a work with "Dónde estamos" and no branch shows it as written when the cycle closed today, offers no "Seguir en…", opens no branch, and changes no file', async () => {
  const space = prepareSpace();
  removeBranches(space, at(8, 12, 0));
  writeWhereWeAre(space, TEXT);
  commitAt(space, CLOSE_PART_2, at(9, 20, 5));
  touch(space, WHERE, at(9, 20, 5));
  const before = snapshot(space);
  const head = git(space, 'rev-parse', 'HEAD');
  const refs = git(space, 'for-each-ref');
  const status = git(space, 'status', '--porcelain', '--untracked-files=all', '--ignored');
  const app = await launchAt(space, NOW);
  try {
    const { browser } = app;
    await chooseWork(browser);
    const view = await waitForSection(browser, TEXT, { message: 'resume-8: "Dónde estamos" with the text the close saved' });
    const [heading] = view.headings.filter((hit) => hit.inMain);
    assert.ok(heading, 'resume-8: the editor\'s area shows no "Dónde estamos" section');
    const days = view.days.filter((hit) => hit.inMain);
    assert.deepEqual(days.map((d) => d.text.replace(/^·\s*/, '')), ['escrito al cerrar el ciclo, hoy'], 'resume-8: "Dónde estamos" says when it was written');
    assert.equal(view.paragraphs.filter((hit) => hit.inMain).length, 1, 'resume-8: the section does not show the text of "where-we-are.md" once');
    await sleep(2500);
    const settled = await readResume(browser, TEXT);
    const words = await shownWords(browser);
    assert.deepEqual(settled.offers, [], `resume-8: "Seguir en…" is offered although the work has no branch: ${JSON.stringify(settled.offers.map((o) => o.text))}`);
    assert.deepEqual(settled.lasts, [], 'resume-8: "Lo último que escribiste" is shown although the work has no branch');
    assert.ok(!words.some((w) => /^Seguir en\b/.test(w)), 'resume-8: something on the screen reads "Seguir en…"');
    assert.equal(settled.editor.exists, false, 'resume-8: a branch is open in the editor although the work has none');
    assert.deepEqual(settled.marked, [], 'resume-8: the navigator marks a branch although the work has none');
  } finally {
    await app.close();
  }
  assert.equal(snapshotDiff(before, snapshot(space)), '', 'resume-8: opening the work changed a file of the space');
  assert.equal(git(space, 'rev-parse', 'HEAD'), head, 'resume-8: opening the work made a commit');
  assert.equal(git(space, 'for-each-ref'), refs, 'resume-8: opening the work changed a branch, tag or stash of the repository');
  assert.equal(git(space, 'status', '--porcelain', '--untracked-files=all', '--ignored'), status, 'resume-8: git sees changes in the space');
  removeSpace(space);
});
