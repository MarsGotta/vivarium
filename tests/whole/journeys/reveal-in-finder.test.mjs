// gdd:reveal-in-finder-1, reveal-in-finder-2
import assert from 'node:assert/strict';
import { mkdtempSync, existsSync, realpathSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openerEnv, openerRequests } from '../support/opener.mjs';
import { openSection } from '../support/settings.mjs';
import { makeSpace, removeSpace, snapshot } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

/** An app on a prepared space whose requests to macOS are logged, with the Settings window open on the author space. */
async function withSettings(run) {
  const home = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-opener-')));
  const space = makeSpace({ root: home });
  const env = { HOME: home, ...openerEnv(home) };
  let app;
  try {
    app = await launchApp(space, { env });
    await waitForLibrary(app.browser);
    await openSection(app.browser, 'Espacio de autoría', 'Elegir otra carpeta…');
    await run({ app, browser: app.browser, space, env });
  } finally {
    await app?.close();
    rmSync(home, { recursive: true, force: true });
    removeSpace(space);
  }
}

const note = (browser) => browser.execute(() => document.querySelector('vv-space-settings [role="status"]')?.textContent.trim() ?? '');

test('reveal-in-finder-1 · «Mostrar en el Finder» asks the Mac to show the author space\'s own folder and writes nothing', () => withSettings(async ({ browser, space, env }) => {
  const shown = await eventually(() => browser.execute(() => document.querySelector('vv-space-settings .path')?.textContent.trim()), Boolean);
  assert.equal(shown, `~/${path.basename(space)}`, 'the folder is written with ~ for the home folder');
  const before = snapshot(space);
  await page(browser, 'click', 'Mostrar en el Finder');
  const requests = await eventually(() => openerRequests(env), (list) => list.length > 0, { message: 'the request to the Mac' });
  assert.deepEqual(requests, [{ kind: 'reveal', target: realpathSync(space) }]);
  assert.deepEqual(snapshot(space), before, 'showing a folder writes nothing');
}));

test('reveal-in-finder-2 · a folder that is no longer there says so, asks nothing of the Mac and creates nothing', () => withSettings(async ({ browser, space, env }) => {
  rmSync(space, { recursive: true, force: true });
  await page(browser, 'click', 'Mostrar en el Finder');
  await eventually(() => note(browser), (text) => text === 'Esa carpeta ya no está en tu Mac.', { message: 'the calm line' });
  assert.deepEqual(openerRequests(env), []);
  assert.ok(!existsSync(space), 'no folder was created');
}));
