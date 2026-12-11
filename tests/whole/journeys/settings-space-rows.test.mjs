// gdd:space-rows-1
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { openSection } from '../support/settings.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

const versionsRow = (browser) => browser.execute(() => {
  const row = [...document.querySelectorAll('vv-space-settings .line')].find((line) => line.textContent.includes('Versiones'));
  return row ? { text: row.textContent.replace(/\s+/g, ' ').trim(), tone: row.querySelector('ki-status')?.getAttribute('tone'), buttons: row.querySelectorAll('ki-button').length } : null;
});

for (const [name, gitRepo, text, tone] of [
  ['a space that keeps versions', true, 'VersionesSe guardan en esta carpeta', 'success'],
  ['a space that is not a git repository', false, 'VersionesEsta carpeta no guarda versiones', 'neutral'],
]) {
  test(`space-rows-1 · ${name} says what is true about its versions`, async () => {
    const space = makeSpace({ gitRepo });
    let app;
    try {
      app = await launchApp(space);
      await waitForLibrary(app.browser);
      await openSection(app.browser, 'Espacio de autoría', 'Elegir otra carpeta…');
      const row = await eventually(() => versionsRow(app.browser), (found) => found?.text === text, { message: text });
      assert.deepEqual(row, { text, tone, buttons: 0 }, 'a green dot when kept, a neutral one when not, and no button that does nothing');
    } finally {
      await app?.close();
      removeSpace(space);
    }
  });
}
