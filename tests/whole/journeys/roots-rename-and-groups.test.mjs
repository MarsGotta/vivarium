// gdd:rename-1 rename-2 rename-3 rename-4 rename-5 rename-6
import assert from 'node:assert/strict';
import { writeFileSync, unlinkSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { DISMISSALS, marks, openMentionBranch, useMark } from '../support/mentions.mjs';
import { LEAVES, reviewComment, seedComments } from '../support/review-comments.mjs';
import { openRoot } from '../support/roots.mjs';
import { GROUP, INBOUND, PART_2, ROSE, ROSE_SOURCE, THEO, createGroup, dragRoot, inRenameSpace, renameRose } from '../support/roots-rename-and-groups.mjs';
import { bytes, git, splitBranch, text } from '../support/space.mjs';
import { eventually, page, typeAtEnd } from '../support/ui.mjs';

test('rename-1, rename-2, rename-6 · former names are continuity comments and prose bytes stay intact', async () => {
  await inRenameSpace(async (browser, space) => {
    const manuscript = bytes(space, PART_2);
    const inbound = bytes(space, INBOUND);
    await renameRose(browser);
    const expected = ROSE_SOURCE.replace('title: "Rose"', 'title: "Clara Whitfield"')
      .replace('\r\n---\r\n', '\r\nx-vivarium-former-names: ["Rose"]\r\n---\r\n');
    assert.equal(text(space, ROSE), expected);
    await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('El texto todavía dice «Rose» 6 veces'));
    // The notice names the comments as the panel does, after their reading (E25, Story).
    assert.ok((await page(browser, 'shownText', 'editor')).includes('Cada aparición está marcada como comentario de historia para que la revises en su sitio.'));
    await page(browser, 'click', 'Ver los 6 comentarios', 'editor');
    await eventually(() => browser.execute(() => [...document.querySelectorAll('.tiptap .vv-leaf')].map((leaf) => leaf.textContent)),
      (marks) => marks.length === 6 && marks.every((mark) => mark === 'Rose'), { message: 'six marked occurrences' });
    assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('.tiptap .vv-fixed .vv-leaf')].map((leaf) => leaf.textContent)), ['Rose', 'Rose']);
    const panel = await page(browser, 'shownText', 'panel');
    // Since 24 December 2026 a continuity comment is named after its reading, «Historia».
    assert.ok(panel.includes('Historia'));
    assert.deepEqual(bytes(space, PART_2), manuscript);
    assert.deepEqual(bytes(space, INBOUND), inbound);
    await eventually(() => git(space, 'show', `HEAD:${ROSE}`), (source) => source === expected, { message: 'rename recorded in the store version' });
  });
});

test('rename-3, rename-4, rename-5, rename-6 · a drop keeps the type, bytes and old links across a relaunch', async () => {
  await inRenameSpace(async (browser, space, restart) => {
    const original = text(space, THEO);
    const inbound = bytes(space, INBOUND);
    await renameRose(browser);
    await createGroup(browser, 'High school');
    await createGroup(browser, 'Harbour crew');
    const renamed = bytes(space, ROSE);
    await dragRoot(browser, 'Theo', 'High school');
    await dragRoot(browser, 'Clara Whitfield', 'High school');
    const rebased = original.replace('../../branches/', '/branches/');
    assert.equal(text(space, `${GROUP}/theo.md`), rebased);
    assert.deepEqual(bytes(space, `${GROUP}/rose.md`), renamed);
    assert.match(text(space, ROSE), /^superseded_by: ["']?\/roots\/characters\/high-school\/rose\.md["']?$/m);
    assert.deepEqual(bytes(space, INBOUND), inbound);
    const stub = text(space, THEO);
    assert.match(stub, /^status: deprecated$/m);
    assert.match(stub, /^superseded_by: ["']?\/roots\/characters\/high-school\/theo\.md["']?$/m);
    await eventually(() => git(space, 'ls-tree', '-r', '--name-only', 'HEAD', GROUP),
      (files) => files.includes(`${GROUP}/theo.md`), { message: 'the store versions the move' });

    browser = await restart();
    const nav = await page(browser, 'shownText', 'navigator');
    assert.ok(nav.includes('High school'));
    assert.ok(nav.includes('Harbour crew'));
    assert.equal(await browser.execute(() => [...document.querySelectorAll('.root-row')].filter((row) => row.textContent.trim() === 'Theo').length), 1);
    await openRoot(browser, 'Theo');
    assert.ok((await page(browser, 'shownText', 'editor')).includes('Personaje'));
  });
});

test('rename-1 and rename-6 · a titleless root can keep saving through a rename', async () => {
  const titleless = ROSE.replace('/rose.md', '/Rose.md');
  const removed = 'A paragraph to remove.';
  const source = `---\r\ntype: Character\r\n---\r\n\r\n${removed}\r\n\r\n* * *\r\n\r\nNo. Rose guardó la carta.`;
  await inRenameSpace(async (browser, space) => {
    await openRoot(browser, 'Rose');
    await page(browser, 'selectBetween', removed, 0, removed, removed.length);
    await browser.keys('Backspace');
    const before = await eventually(() => text(space, titleless), (value) => !value.includes(removed), { message: 'the deleted paragraph to save' });
    await renameRose(browser);
    const expected = before.replace('type: Character\r\n', 'type: Character\r\nx-vivarium-former-names: ["Rose"]\r\ntitle: "Clara Whitfield"\r\n');
    assert.equal(text(space, titleless), expected);
    await typeAtEnd(browser, -1, ' Volvió.', { gap: 0 });
    await eventually(() => text(space, titleless), (value) => value === expected + ' Volvió.', { message: 'typing after rename to save around the fixed block' });
  }, 'light', (space) => {
    unlinkSync(path.join(space, ROSE));
    writeFileSync(path.join(space, titleless), source);
  });
});

test('rename-3 · a moved root retains saved dismissals and review links', async () => {
  await inRenameSpace(async (browser, space, restart) => {
    await openMentionBranch(browser);
    await eventually(() => marks(browser), (items) => items.includes('Theo'));
    await useMark(browser, 'Theo', 'contextmenu');
    await page(browser, 'click', 'Esta no es Theo', null);
    await eventually(() => marks(browser), (items) => !items.includes('Theo'));
    const dismissal = bytes(space, DISMISSALS);
    const leaves = bytes(space, LEAVES);

    await page(browser, 'click', 'Raíces', 'navigator');
    await createGroup(browser, 'High school');
    await dragRoot(browser, 'Theo', 'High school');
    browser = await restart();

    await openMentionBranch(browser);
    await eventually(() => marks(browser), (items) => items.includes('Rose'));
    assert.ok(!(await marks(browser)).includes('Theo'));
    await page(browser, 'click', 'Comentarios', 'panel');
    await eventually(
      () => browser.execute(() => document.querySelector('.review-root')?.textContent.trim()),
      (label) => label === 'Theo',
      { message: 'the saved review card to link to the moved root' },
    );
    await page(browser, 'click', 'Theo', 'panel');
    await eventually(() => page(browser, 'editor'), (value) => value.title === 'Theo');
    assert.deepEqual(bytes(space, DISMISSALS), dismissal);
    assert.deepEqual(bytes(space, LEAVES), leaves);
  }, 'light', (space) => {
    const { body } = splitBranch(bytes(space, PART_2));
    seedComments(space, [reviewComment(body, 'Theo abrió la puerta.', {
      root: THEO.replace('tidewater/', ''), proposal: null,
    })]);
  });
});

async function reorderRow(browser, moved, target) {
  await browser.execute((moved, target) => {
    const rows = [...document.querySelectorAll('.root-row')];
    const row = rows.find((item) => item.textContent.trim() === moved);
    if (!target) {
      row.focus();
      row.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp', altKey: true, bubbles: true, cancelable: true }));
      return;
    }
    const sibling = rows.find((item) => item.textContent.trim() === target);
    const init = { bubbles: true, cancelable: true, dataTransfer: new DataTransfer(), clientY: sibling.getBoundingClientRect().top + 2 };
    row.querySelector('.vv-grip').dispatchEvent(new DragEvent('dragstart', init));
    sibling.dispatchEvent(new DragEvent('dragover', init));
    sibling.dispatchEvent(new DragEvent('drop', init));
  }, moved, target);
}

function expectBefore(browser, first, second) {
  return eventually(() => browser.execute((first, second) => {
    const names = [...document.querySelectorAll('.root-row')].map((row) => row.textContent.trim());
    return names.includes(first) && names.includes(second) && names.indexOf(first) < names.indexOf(second);
  }, first, second), Boolean, { message: `${first} before ${second}` });
}

test('rename-4 and rename-5 · sibling order changes by keyboard and drag and survives reopening', async () => {
  await inRenameSpace(async (browser, space, restart) => {
    await reorderRow(browser, 'Theo', null);
    await expectBefore(browser, 'Theo', 'Rose');
    await eventually(() => browser.execute(() => document.activeElement?.textContent.trim()),
      (label) => label === 'Theo', { message: 'the reordered root to retain keyboard focus' });
    await createGroup(browser, 'High school');
    await dragRoot(browser, 'Rose', 'High school');
    await dragRoot(browser, 'Theo', 'High school');
    const rose = splitBranch(bytes(space, `${GROUP}/rose.md`)).body;
    const theo = splitBranch(bytes(space, `${GROUP}/theo.md`)).body;
    await reorderRow(browser, 'Rose', 'Theo');
    await expectBefore(browser, 'Rose', 'Theo');
    browser = await restart();
    await expectBefore(browser, 'Rose', 'Theo');
    assert.equal(splitBranch(bytes(space, `${GROUP}/rose.md`)).body, rose);
    assert.equal(splitBranch(bytes(space, `${GROUP}/theo.md`)).body, theo);
  });
});
