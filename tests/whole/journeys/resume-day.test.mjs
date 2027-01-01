// gdd:resume-4, gdd:resume-5 (and the day phrases of resume-1) — "Dónde estamos" says "escrito al cerrar el ciclo",
// with the day that close finished, only while its text is the one a finished close saved in its version;
// otherwise it says "editado" with the day it last changed: the day of the last commit that changed it, or, when it
// has changed since that commit, the day its file changed.
//
// The history of "where-we-are.md" is prepared with git directly, on the dates each scenario names (the close
// comes in a later change), and the debug build reads its clock from VIVARIUM_DEBUG_NOW. The tests that follow
// the two scenarios' own examples vary the dates, so that a solution that reads the wrong date (the file's time
// where the commit's counts, the author date where the committer date counts, the last commit of the repository
// where the last commit that changed the file counts), or that writes the day wrongly at a boundary
// (yesterday, 2 and 6 days ago, the date from the 7th day), cannot pass.
import assert from 'node:assert/strict';
import { appendFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { removeSpace } from '../support/space.mjs';
import { chooseWork, CLOSE_PART_1, CLOSE_PART_2, NOW, OLDER_TEXT, TEXT, at, branchesChangedAt, commitAt, launchAt, prepareSpace, shownWords, touch, waitForSection, writeWhereWeAre } from '../support/resume.mjs';
import { eventually, showsPhrase } from '../support/ui.mjs';

/** Opens the work the space holds on the clock `now` and returns what "Dónde estamos" says: its text and its day line. */
async function openAndRead(space, now, prose, id) {
  const app = await launchAt(space, now);
  try {
    const { browser } = app;
    await chooseWork(browser);
    const view = await waitForSection(browser, prose, { message: `${id}: "Dónde estamos" with the text "${prose}"` });
    const days = view.days.filter((hit) => hit.inMain).map((hit) => hit.text.replace(/^·\s*/, ''));
    const words = await shownWords(browser);
    const row = await eventually(() => browser.execute(() => {
      const button = document.querySelector('vv-navigator [data-document="whereWeAre"]');
      const when = button?.querySelector('.vv-row-meta')?.textContent.trim();
      return when ? { when, height: Math.round(button.getBoundingClientRect().height) } : null;
    }), Boolean, { message: `${id}: the day on the row of the lateral` });
    return { view, days, words, row };
  } finally {
    await app.close();
  }
}

const settle = (space) => branchesChangedAt(space, { part1: at(8, 18, 0), part2: at(9, 19, 40) });

test('resume-4 · "Dónde estamos" accepted today in a close left for later, over the text the close of part 1 saved, reads "editado hoy" and shows the accepted text', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, OLDER_TEXT);
  commitAt(space, CLOSE_PART_1, at(5, 18, 30));
  // Today at 21:15 the file took the new text, as when the author accepts it in a close of part 2 left for later; no commit holds it.
  writeWhereWeAre(space, TEXT, at(9, 21, 15));
  settle(space);
  try {
    const { days, words } = await openAndRead(space, NOW, TEXT, 'resume-4');
    assert.deepEqual(days, ['editado hoy'], `resume-4: "Dónde estamos" says ${JSON.stringify(days)}`);
    assert.ok(!showsPhrase(words, 'escrito al cerrar el ciclo'), 'resume-4: "Dónde estamos" says "escrito al cerrar el ciclo" of a text no close saved');
    assert.ok(!words.some((w) => w.includes(OLDER_TEXT)), 'resume-4: "Dónde estamos" shows the text the earlier close saved instead of the file\'s');
  } finally {
    removeSpace(space);
  }
});

test('resume-4 · variation: a "where-we-are.md" that no commit holds reads "editado ayer" when its file changed yesterday', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT, at(8, 18, 0));
  settle(space);
  try {
    const { days, words } = await openAndRead(space, NOW, TEXT, 'resume-4 (never committed)');
    assert.deepEqual(days, ['editado ayer'], `resume-4 (never committed): "Dónde estamos" says ${JSON.stringify(days)}`);
    assert.ok(!showsPhrase(words, 'escrito al cerrar el ciclo'), 'resume-4 (never committed): "Dónde estamos" says "escrito al cerrar el ciclo" of a file no close saved');
  } finally {
    removeSpace(space);
  }
});

test('resume-5 · a hand edit made on Monday and committed yesterday at 22:10 as "Retoco dónde estamos" reads "editado ayer", with the edited text', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT);
  commitAt(space, CLOSE_PART_2, at(6, 20, 0));
  // Monday 7 December at 21:50 the author changed the text by hand; the commit that holds it is yesterday's, 22:10.
  writeWhereWeAre(space, 'Nora quema las cartas.', at(7, 21, 50));
  commitAt(space, 'Retoco dónde estamos', at(8, 22, 10));
  touch(space, 'tidewater/where-we-are.md', at(7, 21, 50));
  settle(space);
  try {
    const { days, words } = await openAndRead(space, NOW, 'Nora quema las cartas.', 'resume-5');
    assert.deepEqual(days, ['editado ayer'], `resume-5: "Dónde estamos" says ${JSON.stringify(days)}`);
    assert.ok(!showsPhrase(words, 'escrito al cerrar el ciclo'), 'resume-5: "Dónde estamos" says "escrito al cerrar el ciclo" after a hand edit was committed over the close');
  } finally {
    removeSpace(space);
  }
});

test('resume-5 · variation: the day of the commit is its committer date: a hand edit authored on Monday and committed yesterday at 22:10 reads "editado ayer"', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT);
  commitAt(space, CLOSE_PART_2, at(6, 20, 0));
  writeWhereWeAre(space, 'Nora quema las cartas.', at(7, 21, 50));
  commitAt(space, 'Retoco dónde estamos', at(8, 22, 10), at(7, 21, 50));
  touch(space, 'tidewater/where-we-are.md', at(7, 21, 50));
  settle(space);
  try {
    const { days } = await openAndRead(space, NOW, 'Nora quema las cartas.', 'resume-5 (author date)');
    assert.deepEqual(days, ['editado ayer'], `resume-5 (author date): "Dónde estamos" says ${JSON.stringify(days)}`);
  } finally {
    removeSpace(space);
  }
});

test('resume-5 · variation: the day is the last commit that changed the file, not the last commit of the work: a later commit that changes another file does not move it', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, 'Nora quema las cartas.');
  commitAt(space, 'Retoco dónde estamos', at(5, 22, 10));
  // Another commit, today, that does not touch "where-we-are.md".
  appendFileSync(path.join(space, 'tidewater/branches/ep3-harvest-festival/branch.md'), '\nUna línea más.\n');
  commitAt(space, 'Una línea más en el episodio', at(9, 20, 0));
  touch(space, 'tidewater/where-we-are.md', at(5, 22, 10));
  settle(space);
  try {
    const { days } = await openAndRead(space, NOW, 'Nora quema las cartas.', 'resume-5 (last commit of the file)');
    assert.deepEqual(days, ['editado hace 4 días'], `resume-5 (last commit of the file): "Dónde estamos" says ${JSON.stringify(days)}`);
  } finally {
    removeSpace(space);
  }
});

// The day, as Retomar.dc.html draws it: "hoy", "ayer", "hace 2 días" to "hace 6 días", then the date.
// At the end of the lateral's row the date is said short, so that the row stays one line.
for (const [age, said, onRow] of [[2, 'editado hace 2 días', 'hace 2 días'], [6, 'editado hace 6 días', 'hace 6 días'], [7, 'editado el 2 de diciembre', '2 dic']]) {
  test(`resume-5 · variation: a hand edit committed ${age} days ago reads "${said}", although its file says it changed today`, async () => {
    const space = prepareSpace();
    writeWhereWeAre(space, 'Nora quema las cartas.');
    commitAt(space, 'Retoco dónde estamos', at(9 - age, 21, 0));
    touch(space, 'tidewater/where-we-are.md', at(9, 21, 0));
    settle(space);
    try {
      const { days, row } = await openAndRead(space, NOW, 'Nora quema las cartas.', `resume-5 (${age} days)`);
      assert.deepEqual(days, [said], `resume-5 (${age} days): "Dónde estamos" says ${JSON.stringify(days)}`);
      assert.equal(row.when, onRow);
      assert.ok(row.height <= 29, `the row of the lateral is one line: ${row.height}`);
    } finally {
      removeSpace(space);
    }
  });
}

test('resume-5 · variation: a commit whose message only mentions a closed cycle is no close: "Retoques tras Ciclo cerrado: capítulo 5, parte II" reads "editado hace 3 días"', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT);
  commitAt(space, 'Retoques tras Ciclo cerrado: capítulo 5, parte II', at(6, 20, 0));
  settle(space);
  try {
    const { days, words } = await openAndRead(space, NOW, TEXT, 'resume-5 (a message that only mentions a close)');
    assert.deepEqual(days, ['editado hace 3 días'], `resume-5 (a message that only mentions a close): "Dónde estamos" says ${JSON.stringify(days)}`);
    assert.ok(!showsPhrase(words, 'escrito al cerrar el ciclo'), 'resume-5: a commit that only mentions a close makes "escrito al cerrar el ciclo"');
  } finally {
    removeSpace(space);
  }
});

test('resume-1 · variation: a close finished a week ago reads "escrito al cerrar el ciclo, el 2 de diciembre"', async () => {
  const space = prepareSpace();
  writeWhereWeAre(space, TEXT);
  commitAt(space, CLOSE_PART_2, at(2, 20, 5));
  settle(space);
  try {
    const { days } = await openAndRead(space, NOW, TEXT, 'resume-1 (a week ago)');
    assert.deepEqual(days, ['escrito al cerrar el ciclo, el 2 de diciembre'], `resume-1 (a week ago): "Dónde estamos" says ${JSON.stringify(days)}`);
  } finally {
    removeSpace(space);
  }
});
