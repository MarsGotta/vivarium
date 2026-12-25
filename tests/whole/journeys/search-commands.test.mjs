// «Buscar en toda la obra» (E87, E89, E95, E96, E97): the commands the screens are drawn on, asked of the built app.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { makeSpace, removeSpace, snapshot } from '../support/space.mjs';
import { waitForLibrary } from '../support/ui.mjs';

const ask = (browser, command, args) =>
  browser.executeAsync(
    (command, args, done) => {
      window.__TAURI_INTERNALS__.invoke(command, args).then(
        (value) => done({ value }),
        (error) => done({ error: error?.code ?? String(error) }),
      );
    },
    command,
    args,
  );

const answer = async (browser, command, args = {}) => {
  const said = await ask(browser, command, { workId: 'tidewater', ...args });
  assert.equal(said.error, undefined, `${command}: ${said.error}`);
  return said.value;
};

test('E89 E95 E97 · the search commands answer from the saved files and write nothing in the space', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    const before = snapshot(space);
    const report = await answer(browser, 'search_work', { text: 'nora' });
    assert.ok(report.counts.total > 0);
    assert.deepEqual(Object.keys(report).sort(), ['areas', 'counts', 'unread', 'words']);
    const page = await answer(browser, 'search_page', { text: 'nora', area: 'branches', group: null, offset: 0 });
    const [first] = page.results;
    assert.equal(first.place.area, 'branches');
    assert.equal(first.at.kind, 'block');
    const [match] = first.matches;
    assert.equal(first.text.slice(match.start, match.end).toLowerCase(), 'nora');

    assert.equal((await answer(browser, 'search_recheck', { text: 'nora', result: first })).state, 'same');
    const nowhere = await answer(browser, 'search_work', { text: 'nora bicicleta' });
    assert.equal(nowhere.counts.total, 0);
    assert.deepEqual(nowhere.words.map((one) => one.word), ['nora']);

    assert.deepEqual(await answer(browser, 'remember_search', { text: 'nora' }), ['nora']);
    assert.deepEqual(await answer(browser, 'recent_searches'), ['nora']);
    await answer(browser, 'forget_searches');
    assert.deepEqual(await answer(browser, 'recent_searches'), []);
    assert.deepEqual(snapshot(space), before);

    const part = path.join(space, 'tidewater', first.place.branchId);
    writeFileSync(part, readFileSync(part, 'utf8').replaceAll('Nora', 'Lena'));
    assert.equal((await answer(browser, 'search_recheck', { text: 'nora', result: first })).state, 'noLongerSays');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
