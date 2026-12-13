// What the workspace shell checks share: a row's right-click menu, the «+» that shows on a container row, the dialogs of a
// branch (its name, archiving it, naming a version) and the practice guide.
import { mkdtempSync, realpathSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from './app.mjs';
import { openerEnv } from './opener.mjs';
import { editInput } from './roots.mjs';
import { makeSpace, removeSpace } from './space.mjs';
import { eventually, expandAll, openWork, page } from './ui.mjs';

/** The branch ids the engine gives the parts of chapter 5, relative to the work. */
export const CH5 = 'branches/ep3-harvest-festival/ch-05-iris';
export const CH5_ID = `${CH5}/branch.md`;
export const PART_1_ID = `${CH5}/part-1.md`;
export const PART_2_ID = `${CH5}/part-2.md`;

/** An app on a prepared space under a home folder whose requests to macOS are logged, with the work open and every row out. */
export async function withWork(run, { additions = [], env = {}, beforeOpen = () => {} } = {}) {
  const home = realpathSync(mkdtempSync(path.join(tmpdir(), 'vivarium-shell-')));
  const space = makeSpace({ root: home, additions });
  beforeOpen(space);
  const opener = openerEnv(home);
  let app;
  try {
    app = await launchApp(space, { env: { HOME: home, ...opener, ...env } });
    await openWork(app.browser);
    await expandAll(app.browser);
    await run({ app, browser: app.browser, space, home, env: opener });
  } finally {
    await app?.close();
    rmSync(home, { recursive: true, force: true });
    removeSpace(space);
  }
}

/** Right-clicks the row of a branch, as the pointer does. */
export function rightClick(browser, id) {
  return browser.execute((id) => {
    const row = document.querySelector(`[data-branch="${CSS.escape(id)}"]`);
    if (!row) throw new Error(`no row for ${id}`);
    const box = row.getBoundingClientRect();
    row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: box.left + 20, clientY: box.top + 10, button: 2 }));
  }, id);
}

/** The entries of the row menu on screen, in order, each with whether it is unavailable and why. */
export function branchMenuItems(browser) {
  return browser.execute(() => [...document.querySelectorAll('.branch-menu [role="menuitem"]')].map((item) => ({
    id: item.getAttribute('data-menu'),
    label: item.textContent.trim(),
    blocked: item.getAttribute('aria-disabled') === 'true',
    reason: item.getAttribute('title'),
    separated: item.previousElementSibling?.classList.contains('vv-sep') ?? false,
  })));
}

export async function chooseFromBranchMenu(browser, id) {
  await browser.execute((id) => document.querySelector(`.branch-menu [data-menu="${id}"]`).click(), id);
}

/** Opens the menu of a row and waits for it. */
export async function openBranchMenu(browser, id) {
  await rightClick(browser, id);
  return eventually(() => branchMenuItems(browser), (items) => items.length > 0, { message: `the menu of ${id}` });
}

/** The dialog of a branch on screen, by its kind, or null. */
export const branchDialog = (browser) => browser.execute(() => {
  const dialog = document.querySelector('dialog[data-branch-dialog]');
  return dialog?.open ? { kind: dialog.getAttribute('data-branch-dialog'), text: dialog.textContent.replace(/\s+/g, ' ').trim() } : null;
});

export async function typeInDialog(browser, value) {
  await editInput(browser, 'dialog[data-branch-dialog] ki-input', value);
  await sleep(250); // the button that saves follows what was typed on the next turn of the screen
}

/** The selectors of the rules that show the «+» of a row (opacity 1): when the pointer is over it, when the button has the focus. */
export function addRevealedBy(browser) {
  return browser.execute(() => [...document.styleSheets].flatMap((sheet) => {
    try {
      return [...sheet.cssRules].filter((rule) => /vv-row-add/.test(rule.selectorText ?? '') && rule.style.opacity === '1').map((rule) => rule.selectorText);
    } catch {
      return [];
    }
  }).join(' | '));
}

/** The labels of the rows of the navigator that are on screen, in order. */
export async function rowLabels(browser) {
  return (await page(browser, 'rows')).map((row) => row.label);
}
