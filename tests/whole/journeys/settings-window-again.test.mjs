// The window of Ajustes closes on its own and opens again as often as she likes, and the app stays: its main window may hold words
// that are not saved yet.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openSettings } from '../support/appearance.mjs';
import { stillOpen } from '../support/forms.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

test('closing Ajustes and opening it again, several times, leaves the app running', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    for (let time = 1; time <= 5; time += 1) {
      await openSettings(browser);
      await browser.closeWindow();
      await browser.switchToWindow('main');
      await eventually(() => browser.getWindowHandles(), (handles) => !handles.includes('settings'), { message: `Ajustes closed, time ${time}` });
      assert.ok(stillOpen(app), `the app is still open, time ${time}`);
    }
  } finally {
    await app.close();
    removeSpace(space);
  }
});
