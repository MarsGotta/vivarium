// The passing notice, which the window draws once for whoever says it: it goes with the work it speaks of, it says a thing
// is undone only when it is, and no screen reader hears the gaps of its copy.
import assert from 'node:assert/strict';
import { appendFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { BLOCKS_PART, hoverBlock } from '../support/blocks.mjs';
import { chooseFromRootMenu, inRootActions } from '../support/root-actions.mjs';
import { openRoot } from '../support/roots.mjs';
import { text } from '../support/space.mjs';
import { closeWork, eventually, openBranch, openWork, page } from '../support/ui.mjs';
import { PART_2_ID, chooseFromBranchMenu, openBranchMenu, withWork } from '../support/workspace-shell.mjs';

/** A draft chapter beside the published one, whose parts take blocks. */
const CH6 = 'tidewater/branches/ep3-harvest-festival/ch-06-draft';
const CH6_PART = 'branches/ep3-harvest-festival/ch-06-draft/part-1.md';

/** The words of every notice on screen. */
const notices = (browser) => browser.execute(() => [...document.querySelectorAll('ki-toast')].map((toast) => toast.textContent.replace(/\s+/g, ' ').trim()));

/** The mark beside the words of the notice on screen. */
const mark = (browser) => browser.execute(() => document.querySelector('ki-toast ki-icon.icon')?.name ?? null);

/** Keeps every notice the window shows from now on, however briefly. */
const hearNotices = (browser) => browser.execute(() => {
  window.__said = [];
  const read = () => document.querySelectorAll('ki-toast').forEach((toast) => {
    const words = toast.textContent.replace(/\s+/g, ' ').trim();
    if (window.__said.at(-1) !== words) window.__said.push(words);
  });
  new MutationObserver(read).observe(document.body, { subtree: true, childList: true, characterData: true });
});

/** Drags the grip of the handle that shows onto a row of the navigator. */
async function dropOnRow(browser, id) {
  await browser.execute((id) => {
    const grip = document.querySelector('.vv-handle-grip');
    const from = grip.getBoundingClientRect();
    const to = document.querySelector(`[data-branch="${CSS.escape(id)}"]`).getBoundingClientRect();
    const init = (x, y) => ({ bubbles: true, composed: true, button: 0, pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 1, clientX: x, clientY: y });
    grip.dispatchEvent(new PointerEvent('pointerdown', init(from.left + 4, from.top + 4)));
    window.dispatchEvent(new PointerEvent('pointermove', init(from.left + 4, from.top + 24)));
    window.dispatchEvent(new PointerEvent('pointermove', init(to.left + to.width / 2, to.top + to.height / 2)));
    window.dispatchEvent(new PointerEvent('pointerup', init(to.left + to.width / 2, to.top + to.height / 2)));
  }, id);
}

test('notices-1 · a notice goes with its work: what was archived is not offered back once the work is closed', () => withWork(async ({ browser }) => {
  await openBranchMenu(browser, PART_2_ID);
  await chooseFromBranchMenu(browser, 'archive');
  await page(browser, 'click', 'Archivar', 'dialog');
  await eventually(() => notices(browser), (said) => said.some((words) => words.includes('Deshacer')), { message: 'the notice with its way back' });
  await closeWork(browser);
  await openWork(browser);
  assert.deepEqual(await notices(browser), [], 'no notice of the work she closed');
}));

test('notices-2 · an undo that cannot be made never says it was', () => withWork(async ({ browser, space }) => {
  await openBranch(browser, 'Parte (II)');
  await hoverBlock(browser, 0);
  await dropOnRow(browser, CH6_PART);
  await eventually(() => notices(browser), (said) => said.some((words) => words.startsWith('Bloque movido')), { message: 'the move and its way back' });
  assert.equal(await mark(browser), 'check', 'what was done has its tick');
  appendFileSync(path.join(space, CH6, 'part-1.md'), '\nEscrito desde otro programa.\n');
  const changed = text(space, `${CH6}/part-1.md`);
  await sleep(500);
  await hearNotices(browser);
  await browser.execute(() => [...document.querySelectorAll('ki-toast ki-button')].find((button) => button.textContent.trim() === 'Deshacer').click());
  const said = await eventually(() => browser.execute(() => window.__said), (words) => words.some((one) => one.startsWith('No se ha podido')), { message: 'the refusal' });
  assert.ok(!said.some((words) => words.includes('de vuelta en su sitio')), `never said undone: ${said.join(' | ')}`);
  assert.equal(await mark(browser), null, 'what failed has no mark');
  assert.equal(text(space, `${CH6}/part-1.md`), changed, 'and nothing was written over what the other program wrote');
}, { additions: [...BLOCKS_PART, ['space-additions/ch-06-draft', CH6]] }));

test('notices-3 · the notice of an obsolete root is read by its words, with no gap of the copy', () => inRootActions(async ({ browser }) => {
  await openRoot(browser, 'Theo');
  await chooseFromRootMenu(browser, 'Theo', 'Marcar como obsoleta…');
  await page(browser, 'click', 'Marcar como obsoleta', 'dialog');
  await eventually(() => notices(browser), (said) => said.some((words) => words.includes('está marcada como obsoleta')), { message: 'the notice' });
  const names = await browser.execute(() => [...document.querySelectorAll('ki-toaster')].map((toaster) => toaster.shadowRoot.querySelector('[part="stack"]').getAttribute('aria-label')));
  assert.deepEqual(names.filter((name) => name.includes('{')), [], 'no toaster is named by a raw template');
}));
