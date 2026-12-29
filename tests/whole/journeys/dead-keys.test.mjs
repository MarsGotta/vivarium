// The author, 29 December 2026: «when I try to put the accent on the o it does not let me». The accent key and its vowel are
// one letter whatever the page draws meanwhile: the spelling of the half-written word, the names, the marks of a review.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { deadKeys } from '../support/dead-keys.mjs';
import { PART_2 } from '../support/paths.mjs';
import { ROOTS } from '../support/roots.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

async function inPart(t, run, additions = []) {
  const space = makeSpace({ additions });
  t.after(() => removeSpace(space));
  const keys = deadKeys();
  t.after(() => keys.dispose());
  const app = await launchApp(space, { env: keys.env });
  t.after(() => app.close());
  await openPart(app.browser);
  await eventually(() => page(app.browser, 'editor'), (editor) => editor.exists, { message: 'the editor is ready' });
  await page(app.browser, 'caret', -1, 'end');
  await app.browser.keys(['Enter']);
  await run(app.browser, keys, () => readFileSync(path.join(space, PART_2), 'utf8'));
}

const last = (browser) => browser.execute(() => [...document.querySelectorAll('.vv-prose.ProseMirror > p')].at(-1).textContent);
const slow = async (browser, words) => { for (const key of words) { await browser.keys([key]); await sleep(30); } };

const underlined = (browser, word) => eventually(
  () => browser.execute((wanted) => [...document.querySelectorAll('.vv-prose.ProseMirror > p:last-child [data-spelling]')].some((mark) => mark.dataset.spelling === wanted), word),
  Boolean, { message: `«${word}» is underlined as a misspelling` },
);

/** Writes the start of a word, waits until it is underlined, and gives it its accent. */
async function accented(browser, keys, start, [plain, vowel], wait) {
  await slow(browser, start);
  await underlined(browser, start.split(' ').at(-1));
  await keys.accent('´');
  await sleep(wait);
  return keys.letter(plain, vowel);
}

for (const wait of [0, 150, 2500]) {
  test(`dead-keys-1 · a word underlined before it is finished takes its accent, ${wait} ms after the key`, (t) => inPart(t, async (browser, keys, file) => {
    const how = [await accented(browser, keys, 'Ella no se lo pens', ['o', 'ó'], wait), await accented(browser, keys, ' dos veces, porque habl', ['a', 'á'], wait)];
    await slow(browser, ' bajo.');
    await sleep(200);
    assert.equal(await last(browser), 'Ella no se lo pensó dos veces, porque hablá bajo.', how.join(', '));
    await eventually(file, (now) => now.trimEnd().endsWith('Ella no se lo pensó dos veces, porque hablá bajo.'), { timeout: 8000, message: 'the file has the accents' });
  }));
}

for (const wait of [0, 150, 2500]) {
  test(`dead-keys-2 · the accent goes into an underlined word with text after it, ${wait} ms after the key`, (t) => inPart(t, async (browser, keys) => {
    await slow(browser, 'Ella no se lo dos veces y abrió la puerta.');
    await page(browser, 'caretAfterText', -1, 'Ella no se lo'.length);
    const how = [await accented(browser, keys, ' pens', ['o', 'ó'], wait)];
    await slow(browser, ' casi');
    await page(browser, 'caretAfterText', -1, 'Ella no se lo pensó casi dos veces'.length);
    how.push(await accented(browser, keys, ' cancin', ['a', 'á'], wait));
    await sleep(200);
    assert.equal(await last(browser), 'Ella no se lo pensó casi dos veces canciná y abrió la puerta.', how.join(', '));
  }));
}

test('dead-keys-3 · the accent goes in the middle of an underlined word, and in one that is not', (t) => inPart(t, async (browser, keys) => {
  await slow(browser, 'Una cancin');
  await underlined(browser, 'cancin');
  await page(browser, 'caretAfterText', -1, 'Una canci'.length);
  await keys.accent('´');
  await sleep(700);
  const how = await keys.letter('o', 'ó');
  await page(browser, 'caret', -1, 'end');
  await slow(browser, ' y ');
  await keys.accent('´');
  await sleep(700);
  const again = await keys.letter('e', 'é');
  await sleep(200);
  assert.equal(await last(browser), 'Una canción y é', `${how}, ${again}`);
}));

// What she saw: the names of a paragraph that has just changed are linked again a moment later, under the half-written letter.
for (const wait of [150, 400, 1500]) {
  test(`dead-keys-4 · the accent goes into a word of a paragraph with names, ${wait} ms after the key`, (t) => inPart(t, async (browser, keys, file) => {
    await slow(browser, 'Nora dejó las llaves con Iris Calloway y salió con Nora.');
    const named = () => browser.execute(() => document.querySelectorAll('.vv-prose.ProseMirror > p:last-child .vv-mention').length);
    await eventually(named, (count) => count === 3, { message: 'the three names are linked' });
    await page(browser, 'caretAfterText', -1, 'Nora dejó las llaves con Iris Calloway'.length);
    const how = [await accented(browser, keys, ' cancin', ['a', 'á'], wait)];
    await page(browser, 'caretAfterText', -1, 'Nora dejó'.length);
    how.push(await accented(browser, keys, ' habl', ['o', 'ó'], wait));
    const whole = 'Nora dejó habló las llaves con Iris Calloway canciná y salió con Nora.';
    assert.equal(await last(browser), whole, how.join(', '));
    // Once the letter is whole, everything is drawn again: the names, and the word that is still misspelled.
    await eventually(named, (count) => count === 3, { message: 'the names are linked again' });
    await underlined(browser, 'canciná');
    await eventually(file, (now) => now.trimEnd().endsWith(whole), { timeout: 8000, message: 'the file has the accents' });
  }, [['roots', ROOTS]]));
}
