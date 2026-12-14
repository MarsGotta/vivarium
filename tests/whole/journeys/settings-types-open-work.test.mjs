// Ajustes › Tipos starts on the tree the author was in: the «Árbol» select of Tipos holds the work open in the main window
// when Ajustes is opened from it, and the first tree of the space when none is open (design review, section 4 of REVISION).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { goToSection } from '../support/settings.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, openWork } from '../support/ui.mjs';

const tree = (browser) => browser.execute(() => document.querySelector('vv-types-settings ki-select')?.value ?? null);

test('types-open-work · Tipos opens on the tree the author is in, not on the first of the space', async (t) => {
  const space = makeSpace({ additions: [['space-additions/orillas', 'orillas']] });
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openWork(browser, 'Tidewater');
  await chooseFromSpaceMenu(browser, 'Ajustes');
  await eventually(() => browser.getWindowHandles(), (handles) => handles.includes('settings'), { message: 'the Settings window' });
  await browser.switchToWindow('settings');
  await eventually(() => browser.execute(() => [...document.querySelectorAll('nav button')].some((button) => button.textContent.trim() === 'Tipos')),
    Boolean, { message: 'the sections of Settings' });
  await goToSection(browser, 'Tipos', 'Añadir un tipo');
  assert.equal(await eventually(() => tree(browser), (value) => Boolean(value), { message: 'the tree of Tipos' }), 'tidewater');
});
