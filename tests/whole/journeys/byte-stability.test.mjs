// gdd:writing-7 (@property) — Editing one paragraph changes only that paragraph's bytes, and the front
// matter never changes when the prose does.
// gdd:writing-8 — A block the editor cannot model is shown read-only and kept exactly as it was.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { assertSameBytes, insertBeforeLastChar, locate, seeded } from '../support/bytes.mjs';
import { CORPUS_CHAPTER, corpusRows, makeCorpusSpace } from '../support/corpus.mjs';
import { PART_2 } from '../support/paths.mjs';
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

// Other inputs within the rule's range, chosen with a fixed seed: a paragraph of a CRLF file, of a
// file with a byte order mark, of a file without a final newline, an NFC paragraph between NFD ones,
// a paragraph with R&D and <etiqueta-x>, a hard-wrapped paragraph and one starting with "No.".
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

test('writing-7 · variation: edits chosen with seed 20261208 change only the edited paragraph, never the front matter, the other paragraphs or the line endings', async () => {
  const random = seeded(SEED);
  const cases = random.shuffle(CANDIDATES).slice(0, 4).map(([n, paragraph]) => ({ n, paragraph, word: ` ${random.pick(WORDS)}` }));
  for (const { n, paragraph, word } of cases) {
    const space = makeCorpusSpace();
    const rel = `${CORPUS_CHAPTER}/part-${n}.md`;
    const original = bytes(space, rel);
    const before = snapshot(space);
    const app = await launchApp(space);
    try {
      const { browser } = app;
      const lastKey = await editCorpusParagraph(browser, n, paragraph.replace(/\n/g, ' '), word);
      await waitForSave(space, rel, original, lastKey);
      await sleep(1000);
      const now = bytes(space, rel);
      const { start, end } = locate(original, paragraph);
      const head = original.subarray(0, start);
      const tail = original.subarray(end - Buffer.from([...paragraph].pop()).length);
      const what = `seed ${SEED}, part-${n}.md, "${word.trim()}" in "${paragraph.slice(0, 40)}…"`;
      assert.ok(now.subarray(0, head.length).equals(head), `${what}: the bytes before the edited paragraph changed (front matter, BOM or earlier paragraphs)`);
      assert.ok(now.subarray(now.length - tail.length).equals(tail), `${what}: the bytes after the edit changed (later paragraphs, line endings or the final newline)`);
      // The edited paragraph, up to its last character (which belongs to `tail`), may change only by the word.
      const edited = now.subarray(head.length, now.length - tail.length).toString('utf8');
      const flat = (s) => s.replace(/\s+/g, ' ').normalize('NFC');
      assert.equal(flat(edited), flat(`${[...paragraph].slice(0, -1).join('')}${word}`), `${what}: the edited paragraph holds the word, and only it`);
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
