// gdd:editor-blocks-10 (owner decision of 2026-12-20): a comment of the file (<!-- … -->) is edited as raw text in its block and
// saved byte for byte. gdd:block-handles-20, block-handles-21 (round 11): a block dragged onto another part of the navigator goes
// there in one step, both files or neither, and the move can be taken back.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { BLOCKS_PART, hoverBlock, order } from '../support/blocks.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, openBranch, page, typeAtEnd } from '../support/ui.mjs';

const NOTE = '<!-- nota suelta del archivo -->';
const CHAPTER = `${CHAPTER_5}/branch.md`;
const PART_1 = `${CHAPTER_5}/part-1.md`;

async function start(t) {
  const space = makeSpace({ additions: BLOCKS_PART });
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await openPart(app.browser);
  await eventually(() => order(app.browser), (blocks) => blocks.length === 7, { message: 'the part shows its blocks' });
  return { space, browser: app.browser };
}

/** The field of the comment block, once the author pressed it. */
const field = (browser) => browser.execute(() => {
  const area = document.querySelector('.vv-prose .vv-fixed-field');
  return area ? { value: area.value, focused: document.activeElement === area, invalid: area.getAttribute('aria-invalid') } : null;
});

/** Presses the comment block as a mouse does, and waits for its plain text field. */
async function openComment(browser) {
  await browser.execute((note) => {
    const block = [...document.querySelectorAll('.vv-prose > div.vv-fixed')].find((el) => el.textContent.trim() === note);
    block.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true, button: 0 }));
  }, NOTE);
  return eventually(() => field(browser), Boolean, { message: 'the comment opens as a plain text field' });
}

/** Types into the field as the author does, one insertion at a time. */
async function typeInField(browser, chars) {
  for (const ch of chars) {
    await browser.execute((c) => document.execCommand('insertText', false, c), ch);
    await sleep(30);
  }
}

test('editor-blocks-10 · a comment of the file is edited as raw text and saved just as it is typed', async (t) => {
  const { space, browser } = await start(t);
  const original = text(space, PART_2);
  const opened = await openComment(browser);
  assert.equal(opened.value, NOTE);
  assert.equal(opened.focused, true, 'the field has the focus');
  // The caret goes before the closing «-->» and the author adds words, with the spaces she types.
  await browser.execute(() => {
    const area = document.querySelector('.vv-prose .vv-fixed-field');
    area.setSelectionRange(area.value.length - 4, area.value.length - 4);
  });
  await typeInField(browser, ' y  más');
  const expected = original.replace(NOTE, '<!-- nota suelta del archivo y  más -->');
  await eventually(() => text(space, PART_2), (source) => source === expected, { timeout: 12_000, message: 'the comment is saved as typed' });
  await sleep(600);
  assert.equal(text(space, PART_2), expected, 'every other byte of the part stays');
  await browser.keys(['Escape']);
  await eventually(() => browser.execute(() => !document.querySelector('.vv-prose .vv-fixed-field')), Boolean, { message: 'Esc leaves the field' });
  assert.equal((await order(browser)).length, 7, 'the part still shows its seven blocks');
});

test('editor-blocks-10 · what is typed in the field is saved only while it is still one comment', async (t) => {
  const { space, browser } = await start(t);
  const original = text(space, PART_2);
  await openComment(browser);
  // Taking the closing «-->» away would make the comment swallow the paragraphs after it: nothing is saved.
  await browser.execute(() => {
    const area = document.querySelector('.vv-prose .vv-fixed-field');
    area.setSelectionRange(area.value.length - 3, area.value.length);
  });
  await browser.execute(() => document.execCommand('delete'));
  const shown = await eventually(() => field(browser), (state) => state?.invalid === 'true', { message: 'the field says it is not a comment' });
  assert.equal(shown.value, '<!-- nota suelta del archivo ');
  await sleep(4500);
  assert.equal(text(space, PART_2), original, 'the file is as it was');
  // Leaving the field puts back the last text that was a comment.
  await browser.keys(['Escape']);
  await eventually(() => browser.execute(() => !document.querySelector('.vv-prose .vv-fixed-field')), Boolean);
  const blocks = await browser.execute(() => [...document.querySelectorAll('.vv-prose > div.vv-fixed')].map((el) => el.textContent.trim()));
  assert.deepEqual(blocks, [NOTE]);
  assert.equal(text(space, PART_2), original);
});

/** Drags the grip of the handle that shows to the navigator row ending in `row`; `release: false` stops over it. */
async function dragToRow(browser, row, { release = true } = {}) {
  await browser.execute((row, release) => {
    const grip = document.querySelector('.vv-handle-grip');
    const box = grip.getBoundingClientRect();
    const target = document.querySelector(`[data-takes-blocks][data-branch$="${row}"]`).getBoundingClientRect();
    const init = (x, y) => ({ bubbles: true, composed: true, button: 0, pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 1, clientX: x, clientY: y });
    grip.dispatchEvent(new PointerEvent('pointerdown', init(box.left + 8, box.top + 8)));
    window.dispatchEvent(new PointerEvent('pointermove', init(box.left + 8, box.top + 30)));
    const x = target.left + 80;
    const y = target.top + target.height / 2;
    window.dispatchEvent(new PointerEvent('pointermove', init(x, y)));
    if (release) window.dispatchEvent(new PointerEvent('pointerup', init(x, y)));
  }, row, release);
  await sleep(300);
}

const marked = (browser, row) => browser.execute((row) => document.querySelector(`[data-branch$="${row}"]`).hasAttribute('data-block-drop'), row);

test('block-handles-20 · a block dragged onto another part of the navigator goes there, both files change together, and Deshacer takes it back', async (t) => {
  const { space, browser } = await start(t);
  const [before, chapter] = [text(space, PART_2), text(space, CHAPTER)];
  await hoverBlock(browser, 1);
  await dragToRow(browser, 'ch-05-iris/branch.md', { release: false });
  assert.equal(await marked(browser, 'ch-05-iris/branch.md'), true, 'the row that takes the block wears its mark');
  assert.equal(await browser.execute(() => document.querySelector('.vv-block-drop').hidden), true, 'no drop line is drawn in the text');
  await browser.execute(() => {
    const row = document.querySelector('[data-block-drop]').getBoundingClientRect();
    window.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, button: 0, pointerId: 1, pointerType: 'mouse', clientX: row.left + 80, clientY: row.top + row.height / 2 }));
  });
  const block = 'Dos. La luz se rompía sobre el agua.';
  await eventually(() => text(space, CHAPTER), (source) => source.includes(block), { timeout: 12_000, message: 'the block reached the chapter' });
  assert.equal(text(space, CHAPTER), `${chapter.trimEnd()}\n\n${block}\n`);
  assert.equal(text(space, PART_2), before.replace(`${block}\n\n`, ''));
  assert.equal(await marked(browser, 'ch-05-iris/branch.md'), false, 'the mark goes once the block is dropped');
  await eventually(() => order(browser), (blocks) => blocks.length === 6 && !blocks.includes('Dos'), { message: 'the part shows what it holds now' });
  await eventually(() => page(browser, 'find', 'Deshacer'), (hits) => hits.length > 0, { message: 'the notice offers to take it back' });
  await page(browser, 'click', 'Deshacer');
  await eventually(() => text(space, PART_2), (source) => source === before, { timeout: 12_000, message: 'the part has its block again' });
  assert.equal(text(space, CHAPTER), chapter, 'the chapter is as it was');
  await eventually(() => order(browser), (blocks) => blocks.length === 7, { message: 'the part shows its block again' });
});

test('block-handles-20, E15 · «Deshacer» takes the block out of the text it went to with that text in the editor, and what she writes on there is saved', async (t) => {
  const { space, browser } = await start(t);
  const [before, chapter] = [text(space, PART_2), text(space, CHAPTER)];
  await hoverBlock(browser, 1);
  await dragToRow(browser, 'ch-05-iris/branch.md');
  await eventually(() => text(space, CHAPTER), (source) => source !== chapter, { timeout: 12_000, message: 'the block reached the chapter' });
  await openBranch(browser, 'Capítulo 5');
  await page(browser, 'click', 'Deshacer');
  await eventually(() => text(space, PART_2), (source) => source === before, { timeout: 12_000, message: 'the part has its block again' });
  assert.equal(text(space, CHAPTER), chapter, 'the chapter is as it was');
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && !editor.text.includes('La luz se rompía'), { message: 'the chapter shows what it holds now' });
  await typeAtEnd(browser, -1, ' Y nadie más.');
  await eventually(() => text(space, CHAPTER), (source) => source === `${chapter.trimEnd()} Y nadie más.\n`, { message: 'what she writes on is saved in the chapter' });
  assert.equal(text(space, PART_2), before);
});

test('block-handles-21 · a part whose text is protected takes no block, and neither file changes', async (t) => {
  const { space, browser } = await start(t);
  const [before, published] = [text(space, PART_2), text(space, PART_1)];
  await hoverBlock(browser, 1);
  await dragToRow(browser, 'ch-05-iris/part-1.md');
  await eventually(() => browser.execute(() => [...document.querySelectorAll('ki-toast')].map((toast) => toast.textContent).join(' ')), (said) => said.includes('protegido'), { message: 'the author is told the text is protected' });
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-notices ki-toast ki-icon').length), 0, 'what could not be done carries no icon');
  await sleep(1500);
  assert.deepEqual([text(space, PART_2), text(space, PART_1)], [before, published]);
  assert.equal((await order(browser)).length, 7, 'the part keeps its blocks');
});

test('editor-blocks-12 · HTML that is not one comment, a footnote definition and an underlined heading stay read-only', async (t) => {
  const space = makeSpace({ additions: [['space-additions/part-2-every-kind.md', PART_2]] });
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  const pressed = await eventually(() => browser.execute(() => {
    const blocks = [...document.querySelectorAll('.vv-prose > div.vv-fixed')];
    if (blocks.length < 2) return null;
    for (const block of blocks) block.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true, button: 0 }));
    return { count: blocks.length, fields: document.querySelectorAll('.vv-prose .vv-fixed-field').length, editable: blocks.filter((el) => el.hasAttribute('data-editable')).length };
  }), Boolean, { message: 'the part shows its read-only blocks' });
  assert.deepEqual([pressed.fields, pressed.editable], [0, 0], `no read-only block opens a field: ${JSON.stringify(pressed)}`);
  await sleep(4500);
  assert.equal(text(space, PART_2), original);
});
