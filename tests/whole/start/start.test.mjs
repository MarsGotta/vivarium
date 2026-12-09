// gdd: the floor's start gate (why: floor), not a scenario. The debug build starts on a seeded author
// space and shows real data: part 2's first sentence, read from its file through engine → command → UI.
// The sentence is written into the seeded copy fresh on every run, so a screen that shows a sentence
// it did not read from the file cannot pass.
import assert from 'node:assert/strict';
import { randomInt } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { PART_2 } from '../support/paths.mjs';
import { git, makeSpace, removeSpace } from '../support/space.mjs';
import { expandAll, openBranch, openWork } from '../support/ui.mjs';

const FIRST_SENTENCE = 'El muelle olía a sal y a gasóleo frío de la noche.';
const BOATS = ['La Gaviota', 'El Lucero', 'La Marea', 'El Faro', 'La Concha', 'El Ancla'];
const HOURS = ['las cinco', 'las seis', 'las siete', 'las ocho', 'las nueve'];

/** A sentence nobody could have written into the product: it is made for this run only. */
function freshSentence() {
  const boat = BOATS[randomInt(BOATS.length)];
  return `${boat} volvió al muelle a ${HOURS[randomInt(HOURS.length)]} con ${randomInt(100, 1000)} cajas de sardinas.`;
}

test('start · the debug build opens a seeded space and shows part 2\'s first sentence read from its file', async () => {
  const space = makeSpace();
  const file = path.join(space, PART_2);
  const sentence = freshSentence();
  const source = readFileSync(file, 'utf8');
  assert.ok(source.includes(FIRST_SENTENCE), `the seeded part 2 starts with "${FIRST_SENTENCE}"`);
  writeFileSync(file, source.replace(FIRST_SENTENCE, sentence));
  git(space, 'commit', '-q', '-am', 'A sentence for this run');

  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser, 'Tidewater');
    await expandAll(browser);
    const shown = await openBranch(browser, 'Parte (II)');
    assert.ok(shown.blocks.length > 0, 'the editor shows part 2 with no paragraphs');
    assert.ok(
      shown.blocks[0].text.startsWith(sentence),
      `the editor should start part 2 with the sentence in its file, "${sentence}"; it shows: ${shown.blocks[0].text}`,
    );
  } finally {
    await app.close();
    removeSpace(space);
  }
});
