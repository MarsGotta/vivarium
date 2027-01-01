// What a window may ask of Tauri itself: src-tauri/capabilities/default.json. Everything else goes through Vivarium's own commands.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { waitForLibrary } from '../support/ui.mjs';

/** What the title bar and the pictures need. No window has this label, so the two that move one move nothing. */
const NEEDED = ['scale_factor', 'is_fullscreen', 'start_dragging', 'internal_toggle_maximize'].map((name) => [`plugin:window|${name}`, { label: 'nobody' }]);
/** One of each set Tauri gives by default. */
const NOT_NEEDED = [
  ['plugin:app|version', {}],
  ['plugin:image|size', { rid: 1 }],
  ['plugin:menu|create_default', {}],
  ['plugin:path|normalize', { path: '/' }],
  ['plugin:resources|close', { rid: 1 }],
  ['plugin:tray|get_by_id', { id: 'none' }],
  ['plugin:webview|get_all_webviews', {}],
  ['plugin:window|title', { label: 'main' }],
];

test('a window asks Tauri for nothing but its events, its scale, whether it fills the screen, and to be moved', async () => {
  const space = makeSpace();
  let app;
  try {
    app = await launchApp(space);
    const { browser } = app;
    await waitForLibrary(browser);
    const refused = (asks) => browser.execute((all) => Promise.all(all.map(([command, args]) => window.__TAURI_INTERNALS__.invoke(command, args)
      .then(() => '', (error) => (String(error).includes('not allowed') ? command : '')))).then((names) => names.filter(Boolean)), asks);
    assert.deepEqual(await refused(NEEDED), []);
    assert.deepEqual(await refused(NOT_NEEDED), NOT_NEEDED.map(([command]) => command));
  } finally {
    await app?.close();
    removeSpace(space);
  }
});
