// gdd:writing-7 (@property) — Editing one paragraph changes only that paragraph's bytes, and the front
// matter never changes when the prose does.
// gdd:writing-8 — A block the editor cannot model is shown read-only and kept exactly as it was.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { assertSameBytes, explainDifference, insertAfterText, insertBeforeLastChar, seeded } from '../support/bytes.mjs';
import { CORPUS_CHAPTER, corpusRows, makeCorpusSpace } from '../support/corpus.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { bytes, makeSpace, removeSpace, snapshot, snapshotDiff, splitBranch } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openRow, openWork, page, type } from '../support/ui.mjs';

/** Opens corpus part `n` (1-7) and types `word` just before the last character of `paragraph`; returns when typed. */
async function editCorpusParagraph(browser, n, paragraph, word) {
  const rows = await corpusRows(browser);
  await openRow(browser, rows[1 + n]);
  await sleep(500);
  await page(browser, 'caretInBlock', paragraph, 'beforeLast');
  await sleep(100);
  return type(browser, word, { gap: 40 });
}

async function waitForSave(space, rel, original, lastKey) {
  return eventually(() => bytes(space, rel), (b) => !b.equals(original), {
    timeout: Math.max(0, lastKey + 4000 - Date.now()),
    message: `${rel} saved after the 2-second pause`,
  }).catch(() => bytes(space, rel));
}

const THIRD = '—¿Vienes o no? —preguntó Iris desde la puerta, y bajó la escalera.';

test('writing-7 · adding "despacio" to the third of five paragraphs changes only that word in the file: front matter, the other four paragraphs and line endings keep their bytes', async () => {
  const space = makeCorpusSpace();
  const rel = `${CORPUS_CHAPTER}/part-1.md`;
  const original = bytes(space, rel);
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    const lastKey = await editCorpusParagraph(browser, 1, THIRD, ' despacio');
    await waitForSave(space, rel, original, lastKey);
    await sleep(1000);
    assertSameBytes(bytes(space, rel), insertBeforeLastChar(original, THIRD, ' despacio'), 'the only difference in part-1.md is "despacio" inside the third paragraph');
    assert.equal(snapshotDiff(before, snapshot(space)), `changed ${rel}`, 'no other file of the space changed');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// Other inputs within the rule's range: a paragraph of a CRLF file, of a file with a byte order mark,
// of a file without a final newline, an NFC paragraph between NFD ones, a paragraph with R&D and
// <etiqueta-x>, a hard-wrapped paragraph and one starting with "No.". Every one is edited, each with a
// word chosen with a fixed seed, so that no kind of paragraph is left to the luck of a draw.
const CANDIDATES = [
  [4, 'Iris lo escribió en un ordenador viejo de la cofradía.'],
  [6, 'Este archivo empieza con una marca de orden de bytes.'],
  [5, 'Este archivo no termina con un salto de línea.'],
  [3, 'La canción del año pasado, escrita de la otra manera, también.'],
  [2, 'En el taller de R&D del puerto alguien había pegado una nota que decía <etiqueta-x> sin más explicación.'],
  [2, 'Iris leyó la carta despacio,\nsin saltarse una línea,\ny la dobló otra vez por los mismos pliegues.'],
  [1, 'No. Eso no fue lo que pasó en el puerto, por mucho que Theo lo repitiera.'],
];
const WORDS = ['despacio', 'también', 'quizá', 'otra vez', 'ñandú'];
const SEED = 20261208;

/** Whether `paragraph` is edited in the file exactly as the rule says: its bytes plus the word, nothing else. */
function assertOnlyTheWord(original, now, paragraph, word, what) {
  assertSameBytes(now, insertBeforeLastChar(original, paragraph, word), `${what}: the only difference is the word, in the edited paragraph (line endings, accents and every other byte as they were)`);
}

test('writing-7 · variation: every kind of paragraph of the corpus, edited with a word chosen with seed 20261208, differs from the original by that word and by no other byte', async () => {
  const random = seeded(SEED);
  const cases = random.shuffle(CANDIDATES).map(([n, paragraph]) => ({ n, paragraph, word: ` ${random.pick(WORDS)}` }));
  assert.equal(cases.length, 7, 'every candidate is edited');
  for (const { n, paragraph, word } of cases) {
    const space = makeCorpusSpace();
    const rel = `${CORPUS_CHAPTER}/part-${n}.md`;
    const original = bytes(space, rel);
    const before = snapshot(space);
    const app = await launchApp(space);
    try {
      const { browser } = app;
      const lastKey = await editCorpusParagraph(browser, n, paragraph.replace(/\r?\n/g, ' '), word);
      await waitForSave(space, rel, original, lastKey);
      await sleep(1000);
      const what = `seed ${SEED}, part-${n}.md, "${word.trim()}" in "${paragraph.slice(0, 40).replace(/\n/g, '⏎')}…"`;
      assert.ok(!bytes(space, rel).equals(original), `${what}: the edit was never saved`);
      assertOnlyTheWord(original, bytes(space, rel), paragraph, word, what);
      assert.equal(snapshotDiff(before, snapshot(space)), `changed ${rel}`, `${what}: no other file of the space changed`);
    } finally {
      await app.close();
      removeSpace(space);
    }
  }
});

// A hard-wrapped paragraph of a CRLF file: its two line endings inside the paragraph are CR LF, and
// stay so when a word is added to the paragraph.
const WRAPPED_CRLF = 'La lluvia empezó a media tarde,\r\nsin avisar a nadie,\r\ny el muelle quedó vacío.';

test('writing-7 · variation: a word added to a hard-wrapped paragraph of a CRLF file leaves its CR LF line endings as they were', async () => {
  const space = makeSpace({ additions: [['space-additions/part-3-crlf-wrapped.md', `${CHAPTER_5}/part-3.md`]] });
  const rel = `${CHAPTER_5}/part-3.md`;
  const original = bytes(space, rel);
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (III)');
    await sleep(500);
    await page(browser, 'caretInBlock', WRAPPED_CRLF.replace(/\r\n/g, ' '), 'beforeLast');
    await sleep(100);
    const lastKey = await type(browser, ' otra vez', { gap: 40 });
    await waitForSave(space, rel, original, lastKey);
    await sleep(1000);
    assert.ok(!bytes(space, rel).equals(original), 'the edit was never saved');
    assertOnlyTheWord(original, bytes(space, rel), WRAPPED_CRLF, ' otra vez', 'part-3.md of chapter 5');
    assert.equal(snapshotDiff(before, snapshot(space)), `changed ${rel}`, 'no other file of the space changed');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// The edit may also fall in the first line of a hard-wrapped paragraph, with line endings after it: a
// word typed there leaves the endings after it exactly as they were, in a CRLF file and in an LF one.
const MIDDLE = [
  { what: 'part-3.md of chapter 5, CRLF', anchor: 'La lluvia empezó', word: ' fuerte', paragraph: WRAPPED_CRLF },
  {
    what: 'part-2.md of the corpus, LF',
    anchor: 'Iris leyó la carta',
    word: ' con calma',
    paragraph: 'Iris leyó la carta despacio,\nsin saltarse una línea,\ny la dobló otra vez por los mismos pliegues.',
    corpusPart: 2,
  },
];

test('writing-7 · variation: a word typed in the first line of a hard-wrapped paragraph leaves the line endings after it as they were', async () => {
  for (const { what, anchor, word, paragraph, corpusPart } of MIDDLE) {
    const space = corpusPart ? makeCorpusSpace() : makeSpace({ additions: [['space-additions/part-3-crlf-wrapped.md', `${CHAPTER_5}/part-3.md`]] });
    const rel = corpusPart ? `${CORPUS_CHAPTER}/part-${corpusPart}.md` : `${CHAPTER_5}/part-3.md`;
    const original = bytes(space, rel);
    const before = snapshot(space);
    const app = await launchApp(space);
    try {
      const { browser } = app;
      const shownAs = paragraph.replace(/\r?\n/g, ' ');
      if (corpusPart) {
        const rows = await corpusRows(browser);
        await openRow(browser, rows[1 + corpusPart]);
      } else {
        await openWork(browser);
        await expandAll(browser);
        await openBranch(browser, 'Parte (III)');
      }
      await sleep(500);
      const block = await page(browser, 'caretInBlock', shownAs, 'end');
      await page(browser, 'caretAfterText', block, anchor.length);
      await sleep(100);
      const lastKey = await type(browser, word, { gap: 40 });
      await waitForSave(space, rel, original, lastKey);
      await sleep(1000);
      assert.ok(!bytes(space, rel).equals(original), `${what}: the edit was never saved`);
      assertSameBytes(bytes(space, rel), insertAfterText(original, anchor, word), `${what}: the only difference is "${word.trim()}" after "${anchor}" (the line endings after it as they were)`);
      assert.equal(snapshotDiff(before, snapshot(space)), `changed ${rel}`, `${what}: no other file of the space changed`);
    } finally {
      await app.close();
      removeSpace(space);
    }
  }
});

// Two edits in the same hard-wrapped paragraph before the autosave (the pause is 2 seconds, and the
// author keeps typing): the line endings that lie between the two words stay as they were, in a CRLF
// file and in an LF one. Only the two words are different in the file.
const TWO_EDITS = [
  {
    what: 'part-3.md of chapter 5, CRLF: "lluvia" → "niebla" and "vacío" → "oscuro"',
    paragraph: WRAPPED_CRLF,
    swaps: [['lluvia', 'niebla'], ['vacío', 'oscuro']],
  },
  {
    what: 'part-2.md of the corpus, LF: "despacio" → "con calma" and "pliegues" → "dobleces"',
    paragraph: 'Iris leyó la carta despacio,\nsin saltarse una línea,\ny la dobló otra vez por los mismos pliegues.',
    swaps: [['despacio', 'con calma'], ['pliegues', 'dobleces']],
    corpusPart: 2,
  },
];

test('writing-7 · variation: two words replaced in one hard-wrapped paragraph before the autosave change only those two words: the line endings between them keep their bytes', async () => {
  for (const { what, paragraph, swaps, corpusPart } of TWO_EDITS) {
    const space = corpusPart ? makeCorpusSpace() : makeSpace({ additions: [['space-additions/part-3-crlf-wrapped.md', `${CHAPTER_5}/part-3.md`]] });
    const rel = corpusPart ? `${CORPUS_CHAPTER}/part-${corpusPart}.md` : `${CHAPTER_5}/part-3.md`;
    const original = bytes(space, rel);
    const before = snapshot(space);
    const app = await launchApp(space);
    try {
      const { browser } = app;
      if (corpusPart) {
        const rows = await corpusRows(browser);
        await openRow(browser, rows[1 + corpusPart]);
      } else {
        await openWork(browser);
        await expandAll(browser);
        await openBranch(browser, 'Parte (III)');
      }
      await sleep(500);
      const block = await page(browser, 'caretInBlock', paragraph.replace(/\r?\n/g, ' '), 'end');
      let lastKey = Date.now();
      let expected = original.toString('utf8');
      for (const [from, to] of swaps) {
        assert.equal(await page(browser, 'selectWord', block, from), true, `${what}: the check could not select "${from}"`);
        await sleep(50);
        lastKey = await type(browser, to, { gap: 30 });
        assert.equal(expected.split(from).length, 2, `${what}: "${from}" is in the file once`);
        expected = expected.replace(from, to);
      }
      await waitForSave(space, rel, original, lastKey);
      await sleep(1000);
      assert.ok(!bytes(space, rel).equals(original), `${what}: the edit was never saved`);
      assertSameBytes(bytes(space, rel), Buffer.from(expected, 'utf8'), `${what}: the only differences are the two words (the line endings between them as they were)`);
      assert.equal(snapshotDiff(before, snapshot(space)), `changed ${rel}`, `${what}: no other file of the space changed`);
    } finally {
      await app.close();
      removeSpace(space);
    }
  }
});

// Formatting is an edit too. Bolding or italicising a stretch of a hard-wrapped paragraph writes the marks
// around that stretch and changes nothing else in the file: the line endings the paragraph had, inside the
// stretch or outside it, keep their bytes. The author does it with Command-B and Command-I.
const LF_WRAPPED = 'Iris leyó la carta despacio,\nsin saltarse una línea,\ny la dobló otra vez por los mismos pliegues.';
const FORMATS = [
  { what: 'part-3.md of chapter 5, CRLF: bold "lluvia"', paragraph: WRAPPED_CRLF, shown: 'lluvia', source: 'lluvia', key: 'b' },
  { what: 'part-3.md of chapter 5, CRLF: italic "muelle"', paragraph: WRAPPED_CRLF, shown: 'muelle', source: 'muelle', key: 'i' },
  { what: 'part-3.md of chapter 5, CRLF: bold "tarde, sin" across a line ending', paragraph: WRAPPED_CRLF, shown: 'tarde, sin', source: 'tarde,\r\nsin', key: 'b' },
  { what: 'part-2.md of the corpus, LF: bold "carta"', paragraph: LF_WRAPPED, shown: 'carta', source: 'carta', key: 'b', corpusPart: 2 },
  { what: 'part-2.md of the corpus, LF: italic "línea,\ny la"', paragraph: LF_WRAPPED, shown: 'línea, y la', source: 'línea,\ny la', key: 'i', corpusPart: 2 },
];
const MARKS = { b: ['**', '__'], i: ['*', '_'] };
const TAGS = { b: 'strong|b', i: 'em|i' };

test('writing-7 · variation: bolding or italicising a stretch of a hard-wrapped paragraph writes only the marks around it: the line endings keep their bytes', async () => {
  for (const { what, paragraph, shown, source, key, corpusPart } of FORMATS) {
    const space = corpusPart ? makeCorpusSpace() : makeSpace({ additions: [['space-additions/part-3-crlf-wrapped.md', `${CHAPTER_5}/part-3.md`]] });
    const rel = corpusPart ? `${CORPUS_CHAPTER}/part-${corpusPart}.md` : `${CHAPTER_5}/part-3.md`;
    const original = bytes(space, rel);
    const before = snapshot(space);
    const app = await launchApp(space);
    try {
      const { browser } = app;
      if (corpusPart) {
        const rows = await corpusRows(browser);
        await openRow(browser, rows[1 + corpusPart]);
      } else {
        await openWork(browser);
        await expandAll(browser);
        await openBranch(browser, 'Parte (III)');
      }
      await sleep(500);
      const block = await page(browser, 'caretInBlock', paragraph.replace(/\r?\n/g, ' '), 'end');
      assert.equal(await page(browser, 'selectWord', block, shown), true, `${what}: the check could not select "${shown}"`);
      await sleep(50);
      await page(browser, 'shortcut', key);
      const lastKey = Date.now();
      const html = await page(browser, 'blockHtml', block);
      assert.match(html, new RegExp(`<(${TAGS[key]})[^>]*>[^<]*${shown}`), `${what}: the editor shows the stretch marked: ${html}`);
      await waitForSave(space, rel, original, lastKey);
      await sleep(1000);
      const now = bytes(space, rel);
      assert.ok(!now.equals(original), `${what}: the formatting was never saved`);
      const written = MARKS[key].map((mark) => Buffer.from(original.toString('utf8').replace(source, `${mark}${source}${mark}`), 'utf8'));
      assert.ok(written.some((candidate) => candidate.equals(now)), `${what}: the only difference is the mark around "${source.replace(/\r?\n/g, '⏎')}", every line ending as it was: ${explainDifference(written[0], now)}`);
      assert.equal(snapshotDiff(before, snapshot(space)), `changed ${rel}`, `${what}: no other file of the space changed`);
    } finally {
      await app.close();
      removeSpace(space);
    }
  }
});

// Taking formatting off is an edit too, and it writes as little as putting it on. Removing bold or italic
// from a stretch of a hard-wrapped paragraph that already has it removes the marks around that stretch and
// changes nothing else in the file: the line endings inside the stretch and outside it keep their bytes,
// and so does a paragraph that is bold from its first line to its last.
const UNFORMATS = [
  { what: 'part-3.md of chapter 5, CRLF: bold off a whole paragraph of two lines', fixture: 'part-3-formatted-wrapped.md', block: 0, shown: 'Primera línea Segunda línea.', marked: '**Primera línea\r\nSegunda línea.**', plain: 'Primera línea\r\nSegunda línea.', key: 'b' },
  { what: 'part-3.md of chapter 5, CRLF: italic off the word "lluvia"', fixture: 'part-3-formatted-wrapped.md', block: 1, shown: 'lluvia', marked: '*lluvia*', plain: 'lluvia', key: 'i' },
  { what: 'part-3.md of chapter 5, CRLF: bold off "volvió a llover, sin ruido" across a line ending', fixture: 'part-3-formatted-wrapped.md', block: 2, shown: 'volvió a llover, sin ruido', marked: '**volvió a llover,\r\nsin ruido**', plain: 'volvió a llover,\r\nsin ruido', key: 'b' },
  { what: 'part-3.md of chapter 5, LF: bold off "carta despacio, sin saltarse" across a line ending', fixture: 'part-3-formatted-wrapped-lf.md', block: 0, shown: 'carta despacio, sin saltarse', marked: '**carta despacio,\nsin saltarse**', plain: 'carta despacio,\nsin saltarse', key: 'b' },
];

test('writing-7 · variation: removing bold or italic from a stretch of a hard-wrapped paragraph removes only the marks around it: the line endings keep their bytes', async () => {
  for (const { what, fixture, block, shown, marked, plain, key } of UNFORMATS) {
    const space = makeSpace({ additions: [[`space-additions/${fixture}`, `${CHAPTER_5}/part-3.md`]] });
    const rel = `${CHAPTER_5}/part-3.md`;
    const original = bytes(space, rel);
    assert.equal(original.toString('utf8').split(marked).length, 2, `${what}: the fixture holds "${marked.replace(/\r?\n/g, '⏎')}" once`);
    const before = snapshot(space);
    const app = await launchApp(space);
    try {
      const { browser } = app;
      await openWork(browser);
      await expandAll(browser);
      await openBranch(browser, 'Parte (III)');
      await sleep(500);
      const html = await page(browser, 'blockHtml', block);
      assert.match(html, new RegExp(`<(${TAGS[key]})[^>]*>[^<]*${shown}`), `${what}: the editor shows the stretch marked before the author takes the mark off: ${html}`);
      assert.equal(await page(browser, 'selectWord', block, shown), true, `${what}: the check could not select "${shown}"`);
      await sleep(50);
      await page(browser, 'shortcut', key);
      const lastKey = Date.now();
      assert.doesNotMatch(await page(browser, 'blockHtml', block), new RegExp(`<(${TAGS[key]})[^>]*>[^<]*${shown}`), `${what}: the editor still shows the stretch marked`);
      await waitForSave(space, rel, original, lastKey);
      await sleep(1000);
      const now = bytes(space, rel);
      assert.ok(!now.equals(original), `${what}: taking the formatting off was never saved`);
      const expected = Buffer.from(original.toString('utf8').replace(marked, plain), 'utf8');
      assertSameBytes(now, expected, `${what}: the only difference is the marks around "${plain.replace(/\r?\n/g, '⏎')}", every line ending as it was`);
      assert.equal(snapshotDiff(before, snapshot(space)), `changed ${rel}`, `${what}: no other file of the space changed`);
    } finally {
      await app.close();
      removeSpace(space);
    }
  }
});

const BEFORE_BREAK = '—No hace falta que te quedes —dijo Nora.';

test('writing-8 · editing the paragraph before a "* * *" scene break keeps the break and the footnote "[^1]: Fue en noviembre." byte for byte, both shown as blocks the author cannot type into', async () => {
  const space = makeSpace({ additions: [['space-additions/part-2-break-and-footnote.md', PART_2]] });
  const original = bytes(space, PART_2);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await expandAll(browser);
    const shown = await openBranch(browser, 'Parte (II)');
    const sceneBreak = shown.blocks.find((b) => b.hr || b.text.replace(/\s/g, '') === '***');
    const footnote = shown.blocks.find((b) => b.text.includes('Fue en noviembre.'));
    assert.ok(sceneBreak, `the editor shows the scene break as a block: ${JSON.stringify(shown.blocks)}`);
    assert.ok(footnote, `the editor shows the footnote definition as a block: ${JSON.stringify(shown.blocks)}`);
    assert.equal(sceneBreak.editable, false, 'the scene break is a block the author cannot type into');
    assert.equal(footnote.editable, false, 'the footnote definition is a block the author cannot type into');
    const after = await page(browser, 'typeInsideBlock', 'Fue en noviembre.', 'X');
    assert.ok(!after.includes('X'), `typing into the footnote definition changed it: ${after}`);

    await page(browser, 'caretInBlock', BEFORE_BREAK, 'end');
    await sleep(100);
    const lastKey = await type(browser, ' Nadie se movió.', { gap: 40 });
    await waitForSave(space, PART_2, original, lastKey);
    await sleep(1000);
    const now = bytes(space, PART_2);
    const { body } = splitBranch(now);
    assert.ok(body.includes('\n\n* * *\n\n'), `the scene break "* * *" is byte for byte as it was: ${JSON.stringify(body)}`);
    assert.ok(body.endsWith('\n\n[^1]: Fue en noviembre.\n'), `the footnote definition is byte for byte as it was: ${JSON.stringify(body)}`);
    assertSameBytes(now, Buffer.from(original.toString('utf8').replace(BEFORE_BREAK, `${BEFORE_BREAK} Nadie se movió.`), 'utf8'), 'part-2.md differs only by the edit before the scene break');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// An author's selection can run over a block they cannot type into: dragging from the middle of one
// paragraph into the next, or down to the end of the page, and typing over it. The rule keeps such a
// block exactly as it was, so the scene break and the footnote survive whatever the selection covers.
const AFTER_BREAK = 'En el bar del puerto alguien silbaba una canción con una tristeza que no era suya.';
const SELECTIONS = [
  {
    what: 'from the middle of the paragraph before the scene break to the middle of the paragraph after it',
    from: ['No hace falta', 3],
    to: [AFTER_BREAK, 12],
  },
  {
    what: 'from the middle of the paragraph after the scene break to the end of the footnote definition',
    from: [AFTER_BREAK, 12],
    to: ['Fue en noviembre.', 'Fue en noviembre.'.length],
  },
];

test('writing-8 · variation: typing over a selection that runs across the "* * *" scene break or the footnote definition leaves both byte for byte as they were', async () => {
  for (const { what, from, to } of SELECTIONS) {
    const space = makeSpace({ additions: [['space-additions/part-2-break-and-footnote.md', PART_2]] });
    const original = bytes(space, PART_2);
    const app = await launchApp(space);
    try {
      const { browser } = app;
      await openWork(browser);
      await expandAll(browser);
      await openBranch(browser, 'Parte (II)');
      await sleep(500);
      const selected = await page(browser, 'selectBetween', from[0], from[1], to[0], to[1]);
      assert.ok(selected.length > 0, `${what}: the check could not select anything`);
      await sleep(100);
      const lastKey = await type(browser, 'X', { gap: 0 }).catch(() => Date.now());
      await waitForSave(space, PART_2, original, lastKey);
      await sleep(1000);
      const now = bytes(space, PART_2);
      const { frontMatter, body } = splitBranch(now);
      assert.equal(frontMatter, splitBranch(original).frontMatter, `${what}: the front matter changed`);
      assert.ok(body.includes('\n\n* * *\n\n'), `${what}: the scene break "* * *" is gone or changed: ${JSON.stringify(body)}`);
      assert.ok(body.endsWith('\n\n[^1]: Fue en noviembre.\n'), `${what}: the footnote definition is gone or changed: ${JSON.stringify(body)}`);
    } finally {
      await app.close();
      removeSpace(space);
    }
  }
});
