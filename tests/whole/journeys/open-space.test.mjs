// gdd:writing-1, gdd:writing-2 — Vivarium opens a folder as an author space only when "vivarium.yml"
// is at its root, and lists every OKF work in it.
import assert from 'node:assert/strict';
import { randomBytes } from 'node:crypto';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { git, makeSpace, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

test('writing-1 · a prepared space opens, its library lists "Tidewater" and no file in the space changes', async () => {
  const space = makeSpace();
  const before = snapshot(space);
  const app = await launchApp(space);
  try {
    await waitForLibrary(app.browser, 'Tidewater');
    await sleep(3000); // time for anything the app would write on opening
    assert.equal(snapshotDiff(before, snapshot(space)), '', 'opening the space changed files in it');
    assert.equal(git(space, 'status', '--porcelain', '--untracked-files=all', '--ignored'), '', 'git sees changes in the space');
  } finally {
    await app.close();
  }
  assert.equal(snapshotDiff(before, snapshot(space)), '', 'closing the app changed files in the space');
  removeSpace(space);
});

test('writing-1 · the library lists every work by the title in its index.md, so a second work with a title made up for this run appears beside Tidewater', async () => {
  const space = makeSpace();
  const title = `Mareas ${randomBytes(3).toString('hex')}`;
  mkdirSync(path.join(space, 'mareas'));
  writeFileSync(path.join(space, 'mareas', 'index.md'), `---\nokf_version: "0.3"\ntitle: ${title}\n---\n\nUna segunda obra.\n`);
  git(space, 'add', '-A');
  git(space, 'commit', '-q', '-m', 'A second work');
  const app = await launchApp(space);
  try {
    await waitForLibrary(app.browser, 'Tidewater');
    await waitForLibrary(app.browser, title);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('writing-2 · a folder without vivarium.yml is not opened and nothing is created in it', async () => {
  const folder = makeSpace({ from: 'plain-notes', gitRepo: false });
  const before = snapshot(folder, { skipGit: false });
  const app = await launchApp(folder);
  try {
    await eventually(
      () => page(app.browser, 'shownText', null),
      // The copy is not drawn; any shown sentence saying the folder is not a (Vivarium) space counts.
      (shown) => /no es un espacio\b/i.test(shown ?? ''),
      { timeout: 30_000, message: 'Vivarium saying that "plain-notes" is not a Vivarium space' },
    );
    assert.equal((await page(app.browser, 'editor')).exists, false, 'an editor is open on a folder that is not a space');
    assert.equal(await page(app.browser, 'regionExists', 'navigator'), false, 'a navigator is open on a folder that is not a space');
    await sleep(2000);
    assert.equal(snapshotDiff(before, snapshot(folder, { skipGit: false })), '', 'something was created inside "plain-notes"');
  } finally {
    await app.close();
  }
  assert.equal(snapshotDiff(before, snapshot(folder, { skipGit: false })), '', 'something was created inside "plain-notes"');
  assert.equal(existsSync(path.join(folder, 'vivarium.yml')), false);
  removeSpace(folder);
});
