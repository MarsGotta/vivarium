// gdd:writing-3 — The navigator shows the work's branches nested by level with the kit's labels,
// ordered by "x-vivarium-order" and then by file name, each branch of the deepest level with its
// status, and counts as a branch only a file whose front matter has type "Branch" and a level the
// kit defines.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { CHAPTER_5 } from '../support/paths.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const EPISODE_3 = 'tidewater/branches/ep3-harvest-festival';

// What each part shows first, so a row can be told apart from another with the same label.
const FIRST_LINES = {
  'ch-04 part-1.md': 'La marea había dejado la playa lisa como un plato.',
  'ch-04 part-2.md': 'Entre las rocas brillaba algo que no era una concha.',
  'ch-04 part-3.md': 'Esa noche Nora puso el sobre a secar junto a la estufa.',
  'ch-04 part-4.md': 'Reconoció la letra antes de leer una sola palabra.',
  'ch-05 part-1.md': 'Iris dejó el farol junto a la verja y no lo apagó, como si pensara bajar la cuesta otra vez antes de que amaneciera.',
  'ch-05 part-2.md': 'El muelle olía a sal y a gasóleo frío de la noche. Iris caminaba delante, con las manos hundidas en el chaquetón, y Nora contaba las barcas amarradas como quien cuenta deudas pendientes.',
};

const PART_2_PROSE = [
  FIRST_LINES['ch-05 part-2.md'],
  '—No hace falta que te quedes —dijo Nora.',
  '—Me quedo.',
  'Durante un rato solo se oyó el agua contra los pilotes. En el bar del puerto alguien silbaba una canción con una tristeza que no era suya.',
];
const PART_2_FRONT_MATTER = ['---', 'type:', 'Branch', 'x-vivarium', 'Entre las dos', 'título de trabajo', 'x-otra-herramienta', 'revisado', 'status', 'draft'];

async function firstBlockAfterClick(browser, index) {
  await page(browser, 'clickRowAt', index);
  const shown = await eventually(() => page(browser, 'editor'), (e) => e.exists && e.blocks.length > 0, {
    timeout: 10_000,
    message: `the editor opening row ${index}`,
  });
  return shown;
}

test('writing-3 · the branches of Tidewater appear nested, in order, with their status, and part 2 opens without its front matter', async () => {
  const space = makeSpace({
    additions: [
      ['space-additions/ch-04-low-tide', `${EPISODE_3}/ch-04-low-tide`],
      ['space-additions/notes.md', `${CHAPTER_5}/notes.md`],
      // The rule counts as a branch only a file with type "Branch" and a level the kit defines: a note that
      // carries a level but another type, and a branch of a level the kit does not define, are no branches.
      ['space-additions/apuntes-de-iris.md', `${CHAPTER_5}/apuntes.md`],
      ['space-additions/escena-1.md', `${CHAPTER_5}/escena-1.md`],
    ],
  });
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    const rows = await expandAll(browser);
    const listing = rows.map((r) => r.text).join(' | ');

    // Episode 3, inside it chapter 4 with its four parts, followed by chapter 5 with two parts. "notes.md" (no front
    // matter) and "apuntes.md" (type Note) sit in chapter 5 and are no branches; "escena-1.md" says a type the kit does
    // not know (owner decision 2026-12-12: nothing vanishes from the tree), so it shows as it is, after the two parts.
    assert.equal(rows.length, 10, `the navigator should show 10 branches, and none for notes.md or apuntes.md; it shows: ${listing}`);
    assert.equal(rows[9].label, 'scene', `the branch of a type the kit does not know shows: ${listing}`);
    assert.deepEqual(
      rows.slice(0, 9).map((r) => r.label),
      ['Episodio 3', 'Capítulo 4', rows[2].label, rows[3].label, rows[4].label, rows[5].label, 'Capítulo 5', rows[7].label, rows[8].label],
      `episode 3, chapter 4, four parts, chapter 5, two parts: ${listing}`,
    );
    const [episode, chapter4, , , , , chapter5] = rows;
    assert.ok(episode.x < chapter4.x && chapter4.x === chapter5.x, `chapters sit inside the episode: ${JSON.stringify(rows.map((r) => r.x))}`);
    for (const i of [2, 3, 4, 5, 7, 8]) {
      assert.ok(rows[i].x > chapter4.x, `row ${i} (${rows[i].text}) sits inside its chapter`);
      assert.match(rows[i].label, /^Parte \(/, `row ${i} is labelled as a part: ${rows[i].text}`);
    }

    // Inside chapter 5, only part 1 marked published, followed by part 2 marked draft; no entry for notes.md.
    assert.deepEqual([2, 3, 4, 5, 7, 8].map((i) => rows[i].label), ['Parte (I)', 'Parte (II)', 'Parte (III)', 'Parte (IV)', 'Parte (I)', 'Parte (II)'], `each part is labelled with the kit's label and its number, as drawn: ${listing}`);
    assert.equal(rows[7].status, 'publicada', `part 1 of chapter 5 is marked published: ${rows[7].text}`);
    assert.equal(rows[8].status, 'borrador', `part 2 of chapter 5 is marked draft: ${rows[8].text}`);
    assert.ok(!rows.some((r) => /notes|Notas/.test(r.text)), `the navigator has an entry for notes.md: ${listing}`);

    // Chapter 4's parts follow x-vivarium-order (part-3.md has order 4 and part-4.md order 3), not file names.
    const expected = ['ch-04 part-1.md', 'ch-04 part-2.md', 'ch-04 part-4.md', 'ch-04 part-3.md'];
    for (const [k, index] of [2, 3, 4, 5].entries()) {
      const shown = await firstBlockAfterClick(browser, index);
      assert.equal(shown.blocks[0].text, FIRST_LINES[expected[k]], `part row ${k + 1} of chapter 4 should open ${expected[k]}`);
    }
    const part1 = await firstBlockAfterClick(browser, 7);
    assert.equal(part1.blocks[0].text, FIRST_LINES['ch-05 part-1.md'], 'the first part row of chapter 5 opens part-1.md');

    // Opening part 2 shows its prose in the editor and none of its front matter.
    const part2 = await firstBlockAfterClick(browser, 8);
    assert.deepEqual(part2.blocks.map((b) => b.text), PART_2_PROSE, 'the editor shows part 2\'s four paragraphs, and only them');
    for (const piece of PART_2_FRONT_MATTER) {
      assert.ok(!part2.text.includes(piece), `the editor shows front matter ("${piece}")`);
    }
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// The front matter is YAML: a key or a value may be quoted, and a line may end with a comment. The
// rule counts as a branch every file whose front matter says type "Branch" and a level the kit defines,
// however the YAML spells it.
test('writing-3 · variation: branches whose front matter quotes its keys and values, or ends a line with a comment, appear in the navigator with their status, and open without their front matter', async () => {
  const space = makeSpace({
    additions: [
      ['space-additions/part-3-quoted-keys.md', `${CHAPTER_5}/part-3.md`],
      ['space-additions/part-4-single-quoted-keys.md', `${CHAPTER_5}/part-4.md`],
    ],
  });
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    const rows = await expandAll(browser);
    const listing = rows.map((r) => r.text).join(' | ');
    assert.deepEqual(
      rows.map((r) => `${r.label}${r.status ? ` · ${r.status}` : ''}`),
      ['Episodio 3', 'Capítulo 5', 'Parte (I) · publicada', 'Parte (II) · borrador', 'III · Entre comillas · borrador', 'IV · Con comillas simples · borrador'],
      `chapter 5 lists its two parts and the two whose front matter is quoted, with the titles they say: ${listing}`,
    );
    const quoted = await firstBlockAfterClick(browser, 4);
    assert.deepEqual(quoted.blocks.map((b) => b.text), ['Las claves de este archivo van entre comillas dobles.'], 'part 3 opens with its prose and none of its front matter');
    const single = await firstBlockAfterClick(browser, 5);
    assert.deepEqual(single.blocks.map((b) => b.text), ['Las claves de este archivo van entre comillas simples.'], 'part 4 opens with its prose and none of its front matter');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// YAML reads an escape inside a double-quoted key or value as the character it names: "\x74ype" is
// the key "type", "x-vivarium-\u006cevel" the key "x-vivarium-level", "Br\x61nch" the value "Branch".
// The rule counts as a branch every file whose front matter says type "Branch" and a level the kit
// defines, however the YAML spells it, and as no branch a file whose escaped type reads "Note".
test('writing-3 · variation: branches whose front matter spells keys and values with YAML escapes appear in the navigator with their status, and a file whose escaped type reads Note does not', async () => {
  const space = makeSpace({
    additions: [
      ['space-additions/part-3-escaped-keys.md', `${CHAPTER_5}/part-3.md`],
      ['space-additions/part-4-escaped-values.md', `${CHAPTER_5}/part-4.md`],
      ['space-additions/part-5-escaped-note.md', `${CHAPTER_5}/part-5.md`],
    ],
  });
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    const rows = await expandAll(browser);
    const listing = rows.map((r) => r.text).join(' | ');
    assert.deepEqual(
      rows.map((r) => `${r.label}${r.status ? ` · ${r.status}` : ''}`),
      ['Episodio 3', 'Capítulo 5', 'Parte (I) · publicada', 'Parte (II) · borrador', 'III · Con claves escapadas · publicada', 'IV · Con valores escapados · publicada'],
      `chapter 5 lists its two parts and the two whose YAML is escaped, with the status the escapes spell ("stable"), and no entry for "part-5.md", whose escaped type reads Note: ${listing}`,
    );
    const keys = await firstBlockAfterClick(browser, 4);
    assert.deepEqual(keys.blocks.map((b) => b.text), ['Las claves de este archivo llevan escapes de YAML.'], 'part 3 opens with its prose and none of its front matter');
    const values = await firstBlockAfterClick(browser, 5);
    assert.deepEqual(values.blocks.map((b) => b.text), ['Los valores de este archivo llevan escapes de YAML.'], 'part 4 opens with its prose and none of its front matter');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('navigator · a part pressed while another is opening is opened after it, and of several the last one pressed', async () => {
  const space = makeSpace({ additions: [['space-additions/ch-04-low-tide', `${EPISODE_3}/ch-04-low-tide`]] });
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (I)');
    const rows = await page(browser, 'rows');
    const at = (label, nth = 0) => rows.map((row, index) => [row.label, index]).filter(([name]) => name === label)[nth][1];
    await slow(browser, 'open_branch', 1500);
    await page(browser, 'clickRowAt', at('Parte (III)'));
    await eventually(() => answersHeld(browser), (held) => held === 1, { message: 'the first part on its way' });
    await page(browser, 'clickRowAt', at('Parte (IV)'));
    await page(browser, 'clickRowAt', at('Parte (II)', 1));
    await eventually(() => page(browser, 'editor'), (editor) => editor.text?.includes('El muelle olía'), { timeout: 15_000, message: 'the part pressed last' });
    const marked = () => browser.execute(() => [...document.querySelectorAll('nav [aria-current="page"]')].map((row) => row.textContent.replace(/\s+/g, '')));
    assert.equal((await marked()).length, 1);
    await sleep(2500);
    const after = await page(browser, 'rows');
    assert.match((await page(browser, 'editor')).text, /El muelle olía/, 'nothing opens over it afterwards');
    assert.equal((await marked())[0], after[at('Parte (II)', 1)].text.replace(/\s+/g, ''));
  } finally {
    await app.close();
    removeSpace(space);
  }
});
