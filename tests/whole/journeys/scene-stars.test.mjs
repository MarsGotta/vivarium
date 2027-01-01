// The author, 29 December 2026: a change of scene is «***», as she writes it, and not a line drawn across that the sites
// where a part is pasted drop. In the page, typed, pasted and copied by hand.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { chooseEntry, hoverBlock, openMenu, press } from '../support/blocks.mjs';
import { WORK, showText } from '../support/document-views.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const ONE = 'El muelle olía a sal y a gasóleo frío de la noche.';
const TWO = 'Cuando la campana dio las diez, Iris se volvió por fin.';

/** Opens the part with this body, and gives how to read its file. */
async function inPart(t, body, run) {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const file = path.join(space, PART_2);
  const original = readFileSync(file, 'utf8');
  writeFileSync(file, `${original.slice(0, original.indexOf('\n---', 4) + 5)}\n${body}`);
  const app = await launchApp(space);
  t.after(() => app.close());
  await openPart(app.browser);
  await eventually(() => page(app.browser, 'editor'), (editor) => editor.exists, { message: 'the editor is ready' });
  const written = () => readFileSync(file, 'utf8').split('\n---\n').slice(1).join('\n---\n');
  await run(app.browser, written);
}

const drawn = (browser) => browser.execute(() => [...document.querySelectorAll('.vv-prose hr')].map((row) => {
  const line = getComputedStyle(row);
  return { stars: getComputedStyle(row, '::before').content, border: line.borderTopWidth, middle: line.textAlign, tall: row.getBoundingClientRect().height };
}));

/** What the page puts in the clipboard for the whole text, without touching the Mac's own. */
const copied = (browser) => browser.execute(() => {
  const prose = document.querySelector('.vv-prose.ProseMirror');
  const range = document.createRange();
  range.selectNodeContents(prose);
  const selection = getSelection();
  selection.removeAllRanges();
  selection.addRange(range);
  return new Promise((done) => setTimeout(() => {
    const clipboardData = new DataTransfer();
    prose.dispatchEvent(new ClipboardEvent('copy', { clipboardData, bubbles: true, cancelable: true }));
    done({ html: clipboardData.getData('text/html'), plain: clipboardData.getData('text/plain') });
  }, 100));
});

const paste = (browser, type, text) => browser.execute((kind, words) => {
  const clipboardData = new DataTransfer();
  clipboardData.setData(kind, words);
  document.querySelector('.vv-prose.ProseMirror').dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
}, type, text);

const saved = (written, want) => eventually(written, (now) => now === want, { timeout: 8000, message: `the part reads ${JSON.stringify(want)}` });

/** Backspace or Delete with the caret at one edge of the paragraph that reads this. */
const keyAt = async (browser, words, key) => {
  const index = await page(browser, 'caretInBlock', words, 'end');
  if (key === 'Backspace') await page(browser, 'caretAfterText', index, 0);
  await sleep(100);
  await browser.keys(key);
};

/** «Eliminar» of the menu of the block at this place. */
const removeFromMenu = async (browser, index) => {
  await hoverBlock(browser, index);
  await openMenu(browser);
  await chooseEntry(browser, 'Eliminar');
};

test('scene-stars-1 · a change of scene is three asterisks in the page and in what is copied from it; a separator is a line', (t) => (
  inPart(t, `${ONE}\n\n* * *\n\n${TWO}\n\n---\n\nTres.\n`, async (browser, written) => {
    const before = written();
    const [scene, line] = await eventually(() => drawn(browser), (rows) => rows.length === 2);
    assert.match(scene.stars, /\*\*\*/);
    assert.deepEqual([scene.border, scene.middle], ['0px', 'center']);
    assert.ok(scene.tall >= 18, `the asterisks have a line of their own: ${scene.tall}`);
    assert.equal(line.stars, 'none');
    assert.equal(line.border, '1px');
    const tabs = await browser.execute(() => [...document.querySelectorAll('.vv-prose .vv-scene-tab')].map((tab) => tab.textContent));
    assert.deepEqual(tabs, ['Escena 2'], 'no scene starts under the separator');
    const { html, plain } = await copied(browser);
    assert.match(html, /<p style="text-align: center;?">\*\*\*<\/p>/);
    assert.equal(html.match(/<hr/g)?.length, 1, 'only the separator is a line');
    assert.match(plain, /noche\.\n+\*\*\*\n+Cuando/);
    await sleep(1500);
    assert.equal(written(), before, 'looking and copying write nothing');
  })
));

test('scene-stars-2 · «* * *» typed on an empty line is a change of scene, also after its first asterisk made a list', (t) => (
  inPart(t, `${ONE}\n\n${TWO}\n`, async (browser, written) => {
    await page(browser, 'caretInBlock', ONE, 'end');
    await browser.keys(['Enter']);
    for (const key of '* * *') await browser.keys([key]);
    await eventually(() => drawn(browser), (rows) => rows.length === 1 && /\*\*\*/.test(rows[0].stars));
    await browser.keys('Dos.'.split(''));
    await saved(written, `\n${ONE}\n\n***\n\nDos.\n\n${TWO}\n`);
  })
));

test('scene-stars-3 · asterisks pasted on their own line are a change of scene, from a page or as plain text', (t) => (
  inPart(t, `${ONE}\n`, async (browser, written) => {
    await page(browser, 'caretInBlock', ONE, 'end');
    await browser.keys(['Enter']);
    await paste(browser, 'text/html', '<p>Uno.</p><p style="text-align:center">* * *</p><p>Dos con 3 * 4 * 5.</p>');
    await eventually(() => drawn(browser), (rows) => rows.length === 1);
    await browser.keys(['Enter']);
    await paste(browser, 'text/plain', '***');
    await eventually(() => drawn(browser), (rows) => rows.length === 2);
    await browser.keys('Fin.'.split(''));
    await saved(written, `\n${ONE}\n\nUno.\n\n***\n\nDos con 3 \\* 4 \\* 5.\n\n***\n\nFin.\n`);
  })
));

test('scene-stars-4 · a line of dashes written on file is taken away by the keys beside it, its menu and the keys on it selected, and not one other byte changes', (t) => {
  const body = 'Uno.\n\n---\n\nDos.\n';
  return inPart(t, body, async (browser, written) => {
    const ways = {
      'Backspace under it': () => keyAt(browser, 'Dos.', 'Backspace'),
      'Delete over it': () => keyAt(browser, 'Uno.', 'Delete'),
      '«Eliminar»': () => removeFromMenu(browser, 1),
      'Backspace on it selected': async () => {
        await page(browser, 'caretInBlock', 'Uno.', 'end');
        await press(browser, 'Escape');
        await press(browser, 'ArrowDown');
        await eventually(() => browser.execute(() => document.querySelector('.vv-prose hr').classList.contains('vv-block-selected')), Boolean, { message: 'the line selected' });
        await press(browser, 'Backspace');
      },
    };
    for (const [way, remove] of Object.entries(ways)) {
      await remove();
      await eventually(written, (now) => now === '\nUno.\n\nDos.\n', { timeout: 8000, message: `${way} takes the line away` });
      await browser.keys(['Meta', 'z']);
      await saved(written, `\n${body}`);
    }
  });
});

test('scene-stars-5 · a line of dashes with its scene marker just below is a change of scene, and goes with its marker', (t) => (
  inPart(t, 'Uno.\n\n---\n\n<!-- scene: bbb222 -->\n\nDos.\n', async (browser, written) => {
    await keyAt(browser, 'Uno.', 'Delete');
    await saved(written, '\nUno.\n\nDos.\n');
  })
));

test('scene-stars-6 · in a document of the work, which has no scenes, the keys beside a change of scene take it out like any other row', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const file = path.join(space, WORK, 'tone.md');
  const front = '---\ntype: Tone\n---\n\n';
  const body = 'Uno.\n\n***\n\nDos.\n';
  writeFileSync(file, `${front}${body}`);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await page(browser, 'click', 'Tono', 'navigator');
  await showText(browser);
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Tono', { message: 'the text of the Tono' });
  const written = () => readFileSync(file, 'utf8').slice(front.length);
  for (const [key, words] of [['Backspace', 'Dos.'], ['Delete', 'Uno.']]) {
    await keyAt(browser, words, key);
    await saved(written, '\nUno.\n\nDos.\n'.slice(1));
    await browser.keys(['Meta', 'z']);
    await saved(written, body);
  }
});

test('scene-stars-7 · the «Solo para mí» line left over a change of scene goes with it, and keeps no paragraph back', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const file = path.join(space, WORK, 'tone.md');
  const front = '---\ntype: Tone\n---\n\n';
  const body = 'Uno.\n\n<!-- vivarium: only-me -->\n***\n\nDos.\n';
  writeFileSync(file, `${front}${body}`);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await page(browser, 'click', 'Tono', 'navigator');
  await showText(browser);
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Tono', { message: 'the text of the Tono' });
  const written = () => readFileSync(file, 'utf8').slice(front.length);
  const ways = {
    'Backspace under it': () => keyAt(browser, 'Dos.', 'Backspace'),
    '«Eliminar»': () => removeFromMenu(browser, 2),
  };
  for (const [way, remove] of Object.entries(ways)) {
    await remove();
    await eventually(written, (now) => now === 'Uno.\n\nDos.\n', { timeout: 8000, message: `${way} takes the line and its mark away` });
    await browser.keys(['Meta', 'z']);
    await saved(written, body);
  }
});

test('scene-stars-8 · a «Solo para mí» line over a change of scene that names its scene is of the text after it, and stays with it', async (t) => {
  const mark = '<!-- vivarium: only-me -->';
  const row = '* * *\n<!-- scene: bbb222 -->';
  const body = `Uno.\n\n${mark}\n${row}\n\nDos.\n`;
  const joined = `\nUno.\n\n${mark}\n\nDos.\n`;
  const ways = [
    ['Backspace under the row', (browser) => keyAt(browser, 'Dos.', 'Backspace')],
    ['«Eliminar» on the row', (browser) => removeFromMenu(browser, 2)],
  ];
  for (const [way, remove] of ways) {
    await inPart(t, body, async (browser, written) => {
      await remove(browser);
      await eventually(written, (now) => now === joined, { timeout: 8000, message: `${way} joins the scenes and keeps the mark` });
    });
  }
  await inPart(t, body, async (browser, written) => {
    await hoverBlock(browser, 2);
    await openMenu(browser);
    await chooseEntry(browser, 'Duplicar');
    // The copy of the row has no scene of its own: under the mark it would have taken it from «Dos.».
    await eventually(written, (now) => now.includes(`\n${mark}\n${row}\n\nDos.\n`) && now.split('* * *').length === 3, {
      timeout: 8000,
      message: 'the copy stands above the mark',
    });
  });
});
