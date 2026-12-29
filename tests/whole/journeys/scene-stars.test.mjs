// The author, 29 December 2026: a change of scene is «***», as she writes it, and not a line drawn across that the sites
// where a part is pasted drop. In the page, typed, pasted and copied by hand.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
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

test('scene-stars-1 · a change of scene is three asterisks in the page and in what is copied from it; a separator is a line', (t) => (
  inPart(t, `${ONE}\n\n* * *\n\n${TWO}\n\n---\n\nTres.\n`, async (browser, written) => {
    const before = written();
    const [scene, line] = await eventually(() => drawn(browser), (rows) => rows.length === 2);
    assert.match(scene.stars, /\*\*\*/);
    assert.deepEqual([scene.border, scene.middle], ['0px', 'center']);
    assert.ok(scene.tall >= 18, `the asterisks have a line of their own: ${scene.tall}`);
    assert.equal(line.stars, 'none');
    assert.equal(line.border, '1px');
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
