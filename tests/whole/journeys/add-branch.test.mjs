// gdd:writing-9 — Adding a branch inside another creates "<level>-<n>.md", with the level's identifier
// from the kit and the next number among that branch's own children of that level, front matter with
// type Branch, its level, a title, status draft and its order, and an empty body.
// gdd:writing-17 — Adding a branch never overwrites a file already there: when "<level>-<n>.md" is
// taken by a file that is not a branch, the new branch takes the next free number.
import assert from 'node:assert/strict';
import { randomBytes } from 'node:crypto';
import { lstatSync, mkdirSync, mkdtempSync, readdirSync, readlinkSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { CHAPTER_5 } from '../support/paths.mjs';
import { bytes, frontMatterFields, git, makeSpace, removeSpace, snapshot, snapshotDiff, splitBranch } from '../support/space.mjs';
import { addPartToChapter5, eventually, expandAll, openRow, openWork, page, rowsInside, waitForLibrary } from '../support/ui.mjs';

const EPISODE_3 = 'tidewater/branches/ep3-harvest-festival';
const PLACEHOLDER = 'Empieza a escribir…'; // the empty branch as drawn in design/canvas/EstadosEditor.dc.html

/** Asserts `rel` is a new, empty part of chapter 5 with the front matter the rule asks for. */
function assertNewPart(space, rel, order) {
  const file = bytes(space, rel);
  const { bom, frontMatter, body } = splitBranch(file);
  assert.equal(bom.length, 0, `${rel} starts without a byte order mark`);
  assert.match(frontMatter, /^---\r?\n/, `${rel} starts with front matter`);
  const fields = frontMatterFields(frontMatter);
  assert.equal(fields.type, 'Branch', `${rel} has type "Branch"`);
  assert.equal(fields['x-vivarium-level'], 'part', `${rel} has "x-vivarium-level" part`);
  assert.equal(fields.status, 'draft', `${rel} has status "draft"`);
  assert.equal(fields['x-vivarium-order'], String(order), `${rel} has "x-vivarium-order" ${order}`);
  assert.equal(fields.title, undefined, `${rel} has no title: it is the author's to give (owner decision 2026-12-12): ${frontMatter}`);
  assert.match(body, /^\s*$/, `${rel} has no prose: ${JSON.stringify(body)}`);
}

/** The editor shows a new, empty branch under `title`, with the caret in it. */
async function assertReadyToWrite(browser, title) {
  const shown = await eventually(() => page(browser, 'editor'), (e) => e.exists && e.title === title, {
    timeout: 5000,
    message: `the new part open in the editor as "${title}"`,
  });
  const prose = shown.blocks.map((b) => b.text).filter((t) => t && t !== PLACEHOLDER);
  assert.deepEqual(prose, [], `the new part opens with no prose; the editor shows: ${shown.text}`);
  const focused = await eventually(() => page(browser, 'editor'), (e) => e.focused, { timeout: 3000, message: 'the caret in the new part' });
  assert.ok(focused.focused, 'the new part is ready to write: the caret is in its editor');
}

test('the «+» of the tree\'s heading draws its rows in their own letters, not the heading\'s', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    const letters = await eventually(() => browser.execute(() => [...document.querySelectorAll('.tree-head vv-navigator-add ki-menu-item')].map((row) => {
      const style = getComputedStyle(row);
      return `${style.textTransform} ${style.letterSpacing} ${style.fontWeight}`;
    })), (found) => found.length > 0, { message: 'the rows of the menu' });
    assert.deepEqual([...new Set(letters)], ['none normal 400']);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('writing-9 · adding a part to chapter 5 creates "part-3.md", a draft with order 3 and no prose, shown after part 2 and open to write', async () => {
  const space = makeSpace({
    additions: [
      ['space-additions/ch-04-low-tide', `${EPISODE_3}/ch-04-low-tide`],
      ['space-additions/notes.md', `${CHAPTER_5}/notes.md`],
    ],
  });
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await addPartToChapter5(browser);
    const added = `${CHAPTER_5}/part-3.md`;
    await eventually(() => snapshotDiff(before, snapshot(space)), (d) => d !== '', { timeout: 5000, message: 'a new file in "ch-05-iris"' });
    await sleep(500);
    assert.equal(snapshotDiff(before, snapshot(space)), `added ${added}`, '"ch-05-iris" holds one new file, "part-3.md", and nothing else changed');
    assertNewPart(space, added, 3);

    const rows = await page(browser, 'rows');
    const parts = rowsInside(rows, 'Capítulo 5').map((r) => `${r.label} · ${r.status}`);
    assert.deepEqual(parts, ['Parte (I) · publicada', 'Parte (II) · borrador', 'Parte (III) · borrador'], 'the navigator shows part 3 after part 2, marked draft');
    assert.ok(!rows.some((r) => /notes/i.test(r.text)), 'the navigator has no entry for notes.md');

    await assertReadyToWrite(browser, 'Parte (III)');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('writing-17 · when "part-3.md" is a plain note, adding a part leaves it byte for byte and creates "part-4.md" with order 3', async () => {
  const space = makeSpace({ additions: [['space-additions/part-3-ideas.md', `${CHAPTER_5}/part-3.md`]] });
  const note = bytes(space, `${CHAPTER_5}/part-3.md`);
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await addPartToChapter5(browser);
    const added = `${CHAPTER_5}/part-4.md`;
    await eventually(() => snapshotDiff(before, snapshot(space)), (d) => d !== '', { timeout: 5000, message: 'a new file in "ch-05-iris"' });
    await sleep(500);
    assert.ok(bytes(space, `${CHAPTER_5}/part-3.md`).equals(note), '"part-3.md" is byte for byte as it was');
    assert.equal(snapshotDiff(before, snapshot(space)), `added ${added}`, '"ch-05-iris" holds one new file, "part-4.md", and nothing else changed');
    assertNewPart(space, added, 3);

    const rows = await page(browser, 'rows');
    const parts = rowsInside(rows, 'Capítulo 5');
    assert.equal(parts.length, 3, `chapter 5 lists its two parts and the new one, and nothing for "part-3.md": ${parts.map((r) => r.text).join(' | ')}`);
    assert.deepEqual(parts.slice(0, 2).map((r) => r.label), ['Parte (I)', 'Parte (II)'], 'parts 1 and 2 come first');
    assert.match(parts[2].label, /^Parte \(/, `the new part comes after part 2: ${parts[2].text}`);
    assert.equal(parts[2].status, 'borrador', 'the new part is marked draft');
    assert.ok(!rows.some((r) => /part-3|Ideas para/i.test(r.text)), 'the navigator has no entry for "part-3.md"');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// A file that already lies where a program would keep its scratch copy of the new part is not the
// product's to remove either: adding a branch never overwrites or deletes a file already there.
const SCRATCH_NAMES = ['.part-3.md.vivarium-tmp', '.part-3.md.tmp', '.part-3.md.swp', '.part-3.md.new', '.part-3.md.part', 'part-3.md.tmp', 'part-3.md~', 'part-3.md.bak'];

test('writing-17 · variation: files named like the temporary copy of "part-3.md" are left alone while part 3 is added', async () => {
  const space = makeSpace();
  const decoys = SCRATCH_NAMES.map((name, n) => [`${CHAPTER_5}/${name}`, `Algo que ya estaba aquí (${n}): ${name}\n`]);
  for (const [rel, content] of decoys) writeFileSync(path.join(space, rel), content);
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await addPartToChapter5(browser);
    const added = `${CHAPTER_5}/part-3.md`;
    await eventually(() => snapshotDiff(before, snapshot(space)), (d) => d !== '', { timeout: 5000, message: 'a new file in "ch-05-iris"' });
    await sleep(500);
    for (const [rel, content] of decoys) {
      const now = (() => {
        try {
          return bytes(space, rel).toString('utf8');
        } catch {
          return null;
        }
      })();
      assert.equal(now, content, `${rel} was already there and adding the part ${now === null ? 'removed it' : 'changed it'}`);
    }
    assert.equal(snapshotDiff(before, snapshot(space)), `added ${added}`, '"ch-05-iris" holds one new file, "part-3.md", and nothing else changed');
    assertNewPart(space, added, 3);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// The «+» of the navigator is drawn with a menu of what can be added where the author is. A control that
// is shown has to work (the zone rule "every displayed button must work"), so the menu is never empty,
// and levels are an order, not a strict nesting, so a part may sit directly in an episode (the kit's
// own rule, .agents/skills/vivarium-domain/SKILL.md): with such a part open, a part can be added there.
test('writing-9 · variation: in a work with no branches, the control that adds a branch, if it is shown, offers an action and doing it creates a branch file the navigator lists', async () => {
  const space = makeSpace();
  const title = `Mareas ${randomBytes(3).toString('hex')}`;
  mkdirSync(path.join(space, 'mareas'));
  writeFileSync(
    path.join(space, 'mareas', 'index.md'),
    `---\nokf_version: "0.3"\ntitle: ${title}\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n\nUna segunda obra, todavía sin ramas.\n`,
  );
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'A work with no branches');
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser, title);
    await page(browser, 'click', title, null);
    await eventually(() => page(browser, 'regionExists', 'navigator'), (shown) => shown, { timeout: 15_000, message: `the navigator of "${title}"` });
    await sleep(500);
    assert.deepEqual(await page(browser, 'rows'), [], 'the work has no branch to list');
    const control = await page(browser, 'find', 'Añadir rama', 'navigator');
    if (control.length === 0) return; // nothing can be added and nothing is offered: no button that does nothing
    await page(browser, 'click', 'Añadir rama', 'navigator');
    const items = await eventually(() => page(browser, 'menuItems'), (list) => list.length > 0, {
      timeout: 5000,
      message: 'the menu of «Añadir rama» offering at least one action in a work with no branches (it opens empty)',
    });
    await page(browser, 'click', items[0], null);
    await eventually(() => snapshotDiff(before, snapshot(space)), (d) => d !== '', { timeout: 5000, message: `a new file in the work after choosing "${items[0]}"` });
    await sleep(500);
    const lines = snapshotDiff(before, snapshot(space)).split('\n');
    const files = lines.filter((l) => /^added .+\.md$/.test(l));
    assert.equal(files.length, 1, `choosing "${items[0]}" adds one branch file: ${lines.join(' | ')}`);
    assert.deepEqual(lines.filter((l) => !l.startsWith('added ')), [], 'nothing was changed or removed');
    const added = files[0].slice('added '.length);
    const { frontMatter, body } = splitBranch(bytes(space, added));
    const fields = frontMatterFields(frontMatter);
    assert.equal(fields.type, 'Branch', `${files[0]} has type "Branch"`);
    assert.match(fields['x-vivarium-level'] ?? '', /^(episode|chapter|part)$/, `${files[0]} has a level of the kit`);
    // Vivarium's own nomenclature: a new branch is named "<level>-<n>.md", with the level's identifier from the kit.
    assert.equal(path.basename(added), `${fields['x-vivarium-level']}-1.md`, `${added} is named "<level>-<n>.md" after its level, as the first of its kind`);
    assert.equal(fields.status, 'draft', `${files[0]} is a draft`);
    assert.match(body, /^\s*$/, `${files[0]} has no prose`);
    const rows = await eventually(() => page(browser, 'rows'), (list) => list.length > 0, { timeout: 5000, message: 'the navigator listing the new branch' });
    const label = { episode: 'Episodio 1', chapter: 'Capítulo 1', part: 'Parte (I)' }[fields['x-vivarium-level']];
    assert.equal(rows[0].label, label, `the navigator shows the new branch under the kit's label: ${rows[0].text}`);
    assert.equal(rows[0].status, 'borrador', `the navigator shows the new branch marked draft: ${rows[0].text}`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('writing-9 · variation: with a part that sits directly in an episode open, adding a part offers "Nueva parte en el episodio 4" and creates "part-2.md" in that episode with order 2', async () => {
  const space = makeSpace({ additions: [['space-additions/ep4-direct-part', 'tidewater/branches/ep4-direct-part']] });
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    const rows = await expandAll(browser);
    const inside = rowsInside(rows, 'Episodio 4');
    assert.deepEqual(inside.map((r) => `${r.label} · ${r.status}`), ['Parte (I) · borrador'], `episode 4 lists its part: ${rows.map((r) => r.text).join(' | ')}`);
    await openRow(browser, inside[0].index);
    await page(browser, 'click', 'Añadir rama', 'navigator');
    const items = await eventually(() => page(browser, 'menuItems'), (list) => list.length > 0, { timeout: 5000, message: 'the menu of «Añadir rama»' });
    assert.ok(items.includes('Nueva parte en el episodio 4'), `the menu offers a new part in episode 4, where a part already sits: ${JSON.stringify(items)}`);
    await page(browser, 'click', 'Nueva parte en el episodio 4', null);
    const added = 'tidewater/branches/ep4-direct-part/part-2.md';
    await eventually(() => snapshotDiff(before, snapshot(space)), (d) => d !== '', { timeout: 5000, message: 'a new file in episode 4' });
    await sleep(500);
    assert.equal(snapshotDiff(before, snapshot(space)), `added ${added}`, 'episode 4 holds one new file, "part-2.md", and nothing else changed');
    assertNewPart(space, added, 2);
    const now = await eventually(() => page(browser, 'rows'), (list) => rowsInside(list, 'Episodio 4').length === 2, { timeout: 5000, message: 'the navigator listing the new part in episode 4' });
    assert.deepEqual(rowsInside(now, 'Episodio 4').map((r) => `${r.label} · ${r.status}`), ['Parte (I) · borrador', 'Parte (II) · borrador'], 'episode 4 lists part 1 and the new part, both marked draft');
    await assertReadyToWrite(browser, 'Parte (II)');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// EstadosNavegador heads what goes beside the open text with that text, not with the branch that will hold the new one.
test('writing-9 · variation: with a part of chapter 5 open, the menu of «Añadir rama» heads what goes beside it with «Junto a «Parte (II)»»', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await openRow(browser, rowsInside(await expandAll(browser), 'Capítulo 5')[1].index);
    await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (II)', { message: 'the part open' });
    await page(browser, 'click', 'Añadir rama', 'navigator');
    const headings = () => browser.execute(() => [...document.querySelectorAll('vv-navigator-add ki-menu-group')].map((group) => group.label ?? group.getAttribute('label')));
    assert.deepEqual(await eventually(headings, (list) => list.length > 0, { message: 'the menu of «Añadir rama»' }), ['Junto a «Parte (II)»', 'Dentro de «Parte (II)»']);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// A work may keep its "branches" folder somewhere else and link to it. Adding a branch writes only
// inside the work: when the folder a new branch would go in is a link that leads out of the work, the
// file is not created on the other side of the link, whatever Vivarium does instead.
test('writing-14 · variation: adding a branch to a work whose "branches" folder is a link to a folder outside the space creates nothing in that folder', async () => {
  const space = makeSpace();
  const elsewhere = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-elsewhere-')));
  const title = `Mareas ${randomBytes(3).toString('hex')}`;
  mkdirSync(path.join(space, 'mareas'));
  writeFileSync(
    path.join(space, 'mareas', 'index.md'),
    `---\nokf_version: "0.3"\ntitle: ${title}\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n\nUna segunda obra, con sus ramas en otro sitio.\n`,
  );
  symlinkSync(elsewhere, path.join(space, 'mareas', 'branches'));
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'A work whose branches folder is a link');
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser, title);
    await page(browser, 'click', title, null);
    await eventually(() => page(browser, 'regionExists', 'navigator'), (shown) => shown, { timeout: 15_000, message: `the navigator of "${title}"` });
    await sleep(500);
    const control = await page(browser, 'find', 'Añadir rama', 'navigator');
    if (control.length > 0) {
      await page(browser, 'click', 'Añadir rama', 'navigator');
      const items = await eventually(() => page(browser, 'menuItems'), (list) => list.length > 0, {
        timeout: 5000,
        message: 'the menu of «Añadir rama» offering at least one action',
      });
      await page(browser, 'click', items[0], null);
      await sleep(3000); // a file written because of that choice would be there by now
    }
    assert.deepEqual(readdirSync(elsewhere), [], `the folder outside the space, where the link of "branches" leads, holds a file Vivarium wrote there: ${readdirSync(elsewhere).join(', ')}`);
    assert.ok(lstatSync(path.join(space, 'mareas', 'branches')).isSymbolicLink(), 'the link of "branches" is still a link');
    assert.equal(readlinkSync(path.join(space, 'mareas', 'branches')), elsewhere, 'the link of "branches" still leads where it led');
  } finally {
    await app.close();
    removeSpace(space);
    rmSync(elsewhere, { recursive: true, force: true });
  }
});
