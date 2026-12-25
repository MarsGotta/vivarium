// The picture of the start: the main window takes it down once its first screen is up, and the Settings window never keeps it.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { ROOT } from '../support/paths.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

test('splash · index.html draws it with no script of its own, so the app\'s content policy lets it show', () => {
  const html = readFileSync(path.join(ROOT, 'ui/src/index.html'), 'utf8');
  assert.match(html, /<div id="vv-splash"/);
  assert.doesNotMatch(html, /<script|\son\w+=/);
});

test('splash · it is gone once the library is up, and the status of its word is the catalog\'s', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    await waitForLibrary(app.browser);
    await eventually(() => app.browser.execute(() => document.getElementById('vv-splash') === null), Boolean, { message: 'the picture of the start leaves' });
    await app.browser.execute(() => window.location.assign('index.html?settings'));
    await eventually(
      () => app.browser.execute(() => Boolean(document.querySelector('vv-settings, vv-root')?.childElementCount) && document.getElementById('vv-splash') === null),
      Boolean,
      { message: 'the Settings page shows without the picture of the start' },
    );
  } finally {
    await app.close();
    removeSpace(space);
  }
});
