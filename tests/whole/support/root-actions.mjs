// The roots and the map when the author relates, retires, fixes or asks the AI about a root.
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { fakeClaude } from './claude-review.mjs';
import { openerEnv } from './opener.mjs';
import { ROOTS, openRoot, unfoldRootTypes } from './roots.mjs';
import { git, makeSpace, removeSpace } from './space.mjs';
import { eventually, openWork, page } from './ui.mjs';

export const WORK = 'tidewater';
export const THEO = `${ROOTS}/characters/theo.md`;
export const NORA = `${ROOTS}/characters/nora-vance.md`;
export const IRIS = `${ROOTS}/characters/iris-calloway.md`;
export const MOTHER = `${ROOTS}/characters/la-madre-de-theo.md`;
export const THEO_SOURCE = '---\ntype: Character\ntitle: Theo\nstatus: draft\nx-vivarium-alias: []\n---\n\nTheo cerró el cuaderno.\n';
export const MOTHER_SOURCE = '---\ntitle: La madre de Theo\nx-vivarium-alias: []\n---\n\nSe fue antes del invierno.\n';

/** The Tidewater roots, Theo, and a root without a type, with a fake Claude and a logged opener. */
export async function inRootActions(run, { appearance, claude = {}, prepare = () => {} } = {}) {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  const fake = fakeClaude({ state: 'connected', review: 'ok', ...claude });
  const logs = mkdtempSync(path.join(tmpdir(), 'vivarium-opener-'));
  const env = { ...fake.env, ...openerEnv(logs) };
  let app;
  try {
    writeFileSync(path.join(space, THEO), THEO_SOURCE);
    writeFileSync(path.join(space, MOTHER), MOTHER_SOURCE);
    prepare(space);
    git(space, 'add', '-A');
    git(space, 'commit', '-qm', 'Prepare Theo and a root without a type');
    app = await launchApp(space, { appearance, env });
    const { browser } = app;
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    // The lateral opens with the people and their ties only, two roots in each type (S37): the checks here reach roots of every type.
    await eventually(() => browser.execute(() => document.querySelectorAll('nav .group-toggle').length), (types) => types > 0, { message: 'the roots in the navigator' });
    await unfoldRootTypes(browser);
    await eventually(() => page(browser, 'find', 'Theo', 'navigator'), (hits) => hits.length > 0, { message: 'the roots in the navigator' });
    return await run({ browser, space, fake, env, restart: async () => {
      await app.close();
      app = await launchApp(space, { appearance, env });
      await openWork(app.browser);
      await page(app.browser, 'click', 'Raíces', 'navigator');
      await unfoldRootTypes(app.browser);
      return app.browser;
    } });
  } finally {
    try {
      await app?.close();
    } finally {
      fake.close();
      rmSync(logs, { recursive: true, force: true });
      removeSpace(space);
    }
  }
}

/** Opens the context menu of a root row of the navigator and chooses an entry. */
export async function chooseFromRootMenu(browser, name, entry) {
  // The row may not be drawn yet (the roots list is drawn again after a file change), and a menu opened while the
  // list is redrawn can close under the pointer: each try opens the menu on the row as it is now.
  for (let attempt = 1; ; attempt++) {
    try {
      await eventually(
        () => browser.execute((name) => {
          const row = [...document.querySelectorAll('.root-row')].find((row) => row.textContent.trim() === name);
          if (!row) return false;
          row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
          return true;
        }, name),
        Boolean,
        { message: `the root row ${name}`, timeout: 10_000, interval: 100 },
      );
      await eventually(() => page(browser, 'find', entry, 'navigator'), (hits) => hits.length > 0, { message: `the entry ${entry}`, timeout: 4000, interval: 100 });
      await page(browser, 'click', entry, 'navigator');
      return;
    } catch (error) {
      if (attempt === 3) throw error;
    }
  }
}

/** Sets a Kimen select of the open dialog the way choosing an option does. */
export function pick(browser, label, value) {
  return browser.execute((label, value) => {
    const select = document.querySelector(`dialog ki-select[label="${label}"]`);
    if (!select) throw new Error(`no select ${label}`);
    select.value = value;
    select.dispatchEvent(new Event('change', { bubbles: true }));
  }, label, value);
}

/** The relationship root files of the work, as relative paths. */
export function relationshipFiles(space) {
  return git(space, 'ls-files', '--others', '--cached', '--exclude-standard', `${ROOTS}/relationships`).split('\n').filter(Boolean).sort();
}

export { mkdirSync, openRoot };

/** Opens the menu of a node of the map (a secondary click) and chooses an entry (by its value) the way a press on its row does. */
export async function chooseFromNodeMenu(browser, name, value) {
  await eventually(() => browser.execute((name) => Boolean([...document.querySelectorAll('vv-map .vv-node button')].find((node) => node.textContent.trim() === name)),
    name), Boolean, { message: `the node ${name} on the map` });
  await browser.execute((name) => [...document.querySelectorAll('vv-map .vv-node button')].find((node) => node.textContent.trim() === name)
    .dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true })), name);
  await eventually(() => browser.execute((value) => {
    const menu = document.querySelector('vv-map-graph ki-menu');
    if (!menu?.open) return false;
    menu.querySelector(`ki-menu-item[value="${value}"]`)?.shadowRoot?.querySelector('[part~=item]')?.click();
    return true;
  }, value), Boolean, { message: `the node menu entry ${value}` });
}
