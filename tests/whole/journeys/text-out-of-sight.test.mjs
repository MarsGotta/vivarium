// A text that is out of sight takes no key. The editor stays under the Vista of a document and under the places that cover the
// writing, with its caret, and WebKit goes on writing and deleting where the caret was left. The constitution: «The author's
// text is never overwritten».
//
// Each test leaves the caret in a text, covers the text as the author does, does what the letters and the Backspace would do,
// and reads the file; then it shows the text again, which goes on from its caret.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchAt } from '../support/resume.mjs';
import { NOTE, ZEED_FILE, inView, seededSpace, showText } from '../support/document-views.mjs';
import { outside } from '../support/outside-files.mjs';
import { PART_2 } from '../support/paths.mjs';
import { removeSpace, snapshot, text } from '../support/space.mjs';
import { eventually, openBranch, openView, openWork, page } from '../support/ui.mjs';

const NOW = new Date(2026, 11, 19, 10, 0, 0);

async function inWork(run, prepare = () => undefined) {
  const space = seededSpace();
  prepare(space);
  const app = await launchAt(space, NOW);
  try {
    await openWork(app.browser);
    await run({ browser: app.browser, space });
  } finally {
    await app.close();
    removeSpace(space);
  }
}

/** What WebKit runs for a key: it goes where the caret is, whatever holds the focus. The driver's own keys only go to the focus. */
const key = (browser, command, letter = null) => browser.execute((name, value) => document.execCommand(name, false, value), command, letter);
/** The author's files, without what the app keeps for itself. */
const files = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium/')));

/** A letter and two Backspaces with the text out of sight, and time for a pause to save them. */
async function keysOutOfSight(browser, space, covered) {
  const before = files(space);
  await key(browser, 'insertText', 'z');
  await key(browser, 'delete');
  await key(browser, 'delete');
  await sleep(3500);
  assert.deepEqual(files(space), before, `keys pressed ${covered} changed the text under it`);
}

const press = (browser, label) => browser.execute((wanted) => {
  [...document.querySelectorAll('vv-view-toggle ki-segment')].find((segment) => segment.getClientRects().length && segment.textContent.trim() === wanted).shadowRoot.querySelector('button').click();
}, label);

test('a key pressed in the Vista of a document does not reach its text, which goes on from its caret when it shows again', () => inWork(async ({ browser, space }) => {
  await sleep(200);
  await page(browser, 'click', 'Semilla', 'navigator');
  await showText(browser);
  assert.equal(await eventually(() => page(browser, 'caret', 1, 'end').catch(() => ''), (words) => words === NOTE, { message: 'the text of the Semilla' }), NOTE);
  const before = text(space, ZEED_FILE);
  await press(browser, 'Vista');
  await eventually(() => inView(browser, 'read'), (view) => !view.proseShown, { message: 'the Vista over the text' });
  await keysOutOfSight(browser, space, 'in the Vista');

  await press(browser, 'Texto');
  await eventually(() => inView(browser, 'read'), (view) => view.proseShown, { message: 'the text again' });
  await key(browser, 'insertText', 'z');
  await eventually(() => text(space, ZEED_FILE), (now) => now === before.replace(NOTE, `${NOTE}z`), { timeout: 8000, message: 'the letter at the caret, saved' });
}));

test('a key pressed on the Mapa does not reach the part under it, which goes on from its caret when she comes back', () => inWork(async ({ browser, space }) => {
  await openBranch(browser, 'Parte (II)');
  await page(browser, 'caret', -1, 'end');
  const before = text(space, PART_2);
  await openView(browser, 'Mapa');
  await eventually(() => browser.execute(() => document.querySelector('vv-map')?.checkVisibility() ?? false), Boolean, { message: 'the Mapa' });
  await keysOutOfSight(browser, space, 'on the Mapa');

  // As the mouse presses in WebKit: a button does not take the focus, which the helpers of the other journeys give it.
  await browser.execute(() => document.querySelector('ki-icon-button.back').click());
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Parte (II)', { message: 'the part again' });
  await key(browser, 'insertText', 'z');
  await eventually(() => text(space, PART_2), (now) => now === before.replace(/\s*$/, (end) => `z${end}`), { timeout: 8000, message: 'the letter at the caret, saved' });
}));

/** Where the column of the text is scrolled to. */
const height = (browser) => browser.execute(() => {
  let box = document.querySelector('vv-editor-pane .vv-prose');
  while (box && !(box.scrollHeight > box.clientHeight && /auto|scroll/.test(getComputedStyle(box).overflowY))) box = box.parentElement;
  return box?.scrollTop ?? 0;
});

/** To the Mapa and back with «Atrás», doing `meanwhile` while the part is under it. */
async function toTheMapAndBack(browser, meanwhile = () => undefined) {
  await openView(browser, 'Mapa');
  await eventually(() => browser.execute(() => document.querySelector('vv-map')?.checkVisibility() ?? false), Boolean, { message: 'the Mapa' });
  await meanwhile();
  await browser.execute(() => document.querySelector('ki-icon-button.back').click());
  // Its title is not asked for: a long part comes back scrolled to where she was.
  await eventually(() => browser.execute(() => !document.querySelector('vv-map') && document.querySelector('vv-editor-pane .vv-prose')?.checkVisibility() === true), Boolean, { message: 'the part again' });
  await sleep(500);
}

const LONG = Array.from({ length: 60 }, (_, at) => `La campana sonó ${at + 1} veces sobre el muelle.`).join('\n\n');
const lengthen = (space) => writeFileSync(path.join(space, PART_2), `${text(space, PART_2).trimEnd()}\n\n${LONG}\n`);

test('a part she comes back to with «Atrás» or from its own row is where she left it: the height, the caret and what ⌘Z takes back', () => inWork(async ({ browser, space }) => {
  await openBranch(browser, 'Parte (II)');
  const before = text(space, PART_2);
  await page(browser, 'caret', -1, 'end');
  await key(browser, 'insertText', ' Nadie contestó.');
  await eventually(() => text(space, PART_2), (now) => now.includes('Nadie contestó.'), { timeout: 8000, message: 'her words saved' });
  const left = await eventually(() => height(browser), (at) => at > 0, { message: 'the foot of a long part in sight' });

  await toTheMapAndBack(browser);
  assert.equal(await height(browser), left, 'the height after «Atrás»');
  await page(browser, 'click', 'Parte (II)', 'navigator');
  await sleep(1500);
  assert.equal(await height(browser), left, 'the height after its row');
  // The keys go back to the text, with no caret placed by the test.
  await browser.execute(() => document.querySelector('vv-editor-pane .vv-prose').focus());
  await sleep(200);
  await key(browser, 'insertText', 'z');
  await eventually(() => text(space, PART_2), (now) => now.includes('Nadie contestó.z'), { timeout: 8000, message: 'the letter at the caret' });
  await page(browser, 'shortcut', 'z');
  await eventually(() => text(space, PART_2), (now) => now === before, { timeout: 8000, message: 'what she typed before leaving taken back' });
}, lengthen));

test('what its file gained while she was on the Mapa is in the part she comes back to, and her next letter goes where her caret was', () => inWork(async ({ browser, space }) => {
  await openBranch(browser, 'Parte (II)');
  await page(browser, 'caret', -1, 'end');
  const mine = text(space, PART_2).trimEnd();
  const theirs = 'Una gaviota se posó en la barandilla.';
  await toTheMapAndBack(browser, async () => {
    outside.write(space, PART_2, `${mine}\n\n${theirs}\n`);
    await sleep(2500);
  });
  await eventually(() => page(browser, 'editor'), (editor) => editor.text.includes(theirs), { message: 'the other program\'s words' });
  await key(browser, 'insertText', 'z');
  await eventually(() => text(space, PART_2), (now) => now === `${mine}z\n\n${theirs}\n`, { timeout: 8000, message: 'the letter at the caret, saved' });
}));
