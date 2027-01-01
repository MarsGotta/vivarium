// A screen that has gone leaves nobody listening to the engine: otherwise each visit answers every later change once more.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { countListeners, listening } from '../support/listeners.mjs';
import { inSearch, press, until } from '../support/search.mjs';
import { goToSection, openSection } from '../support/settings.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

test('listeners-1 · «Espacio de autoría» visited three times leaves nobody listening', async () => {
  const space = makeSpace();
  let app;
  try {
    app = await launchApp(space);
    const { browser } = app;
    await waitForLibrary(browser);
    await openSection(browser, 'Apariencia', 'Tamaño');
    await countListeners(browser);
    for (let visit = 0; visit < 3; visit += 1) {
      await goToSection(browser, 'Espacio de autoría', 'Elegir otra carpeta…');
      await eventually(() => listening(browser, 'space-changed'), (count) => count > 0, { message: 'the section listening' });
      await goToSection(browser, 'Apariencia', 'Tamaño');
    }
    await eventually(async () => [await listening(browser, 'space-changed'), await listening(browser, 'cloud-changed')],
      (left) => left.every((count) => count === 0), { message: 'nobody listening once she is in another section' });
  } finally {
    await app?.close();
    removeSpace(space);
  }
});

test('listeners-2 · «Buscar» left before it could listen leaves nobody listening', async () => {
  await inSearch(async ({ browser }) => {
    await countListeners(browser);
    await slow(browser, 'plugin:event|listen', 1_500);
    await press(browser, 'vv-navigator .search-row button', 'Buscar');
    await until(browser, (now) => now.focused, 'the search page');
    assert.ok(await answersHeld(browser) > 0, 'the page is not listening yet');
    await page(browser, 'click', 'Atrás', 'titleBar');
    await eventually(() => answersHeld(browser), (held) => held === 0, { message: 'the engine answering that it can listen' });
    await eventually(() => listening(browser, 'outside-files'), (count) => count === 0, { message: 'nobody listening for a page that has gone' });
  });
});
