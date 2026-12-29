// A paragraph the author edits where a Vista draws it (P19) is text of the document like any other: what she types there is saved
// on a pause and before anything leaves it, and it goes to the paragraph she opened, wherever that paragraph is now. When the
// paragraph itself changed elsewhere, or it cannot be told where it is, nothing is written and she is asked, with her words still
// on the screen.
//
// Each test opens the Semilla of an invented work, or the practice guide, in its Vista, types in a paragraph and then leaves it,
// or changes the file as another program would.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { removeSpace, text } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, openWork, page, type } from '../support/ui.mjs';
import { launchAt } from '../support/resume.mjs';
import { WORDS, dictationApp, modelFolder, pressShortcut, serveModel } from '../support/dictation.mjs';
import { DECISION, PROPOSAL, SEED, ZEED_FILE, inView, seededSpace } from '../support/document-views.mjs';

const NOW = new Date(2026, 11, 19, 10, 0, 0);
const TYPED = ' Y nada más.';
const EDITED = `${DECISION}${TYPED}`;
const CARD = 'Solo lo que dicen las cartas';
const FOLLOW = /^Seguir con (el|la) de fuera$/;
const KEEP = /^Mantener (el mío|la mía)$/;
/** A paragraph another program puts above the decisions: every paragraph under it moves one place down. */
const ARRIVED = 'Una nota que llega de fuera.';
const moved = (source) => source.replace('## Las dos', `${ARRIVED}\n\n## Las dos`);

const holds = (space, wanted, message) => eventually(() => text(space, ZEED_FILE), (source) => source === wanted, { timeout: 9000, message });
const writeOutside = (space, source) => writeFileSync(path.join(space, ZEED_FILE), source);

/** The question about a file changed outside, when it is on the screen: what its buttons say. */
const question = (browser) => browser.execute(() => [...document.querySelectorAll('ki-dialog[open] ki-button')].filter((button) => button.getClientRects().length).map((button) => button.textContent.trim()));

const press = (browser, label) => browser.execute((wanted) => {
  const button = [...document.querySelectorAll('ki-dialog[open] ki-button')].find((one) => new RegExp(wanted).test(one.textContent.trim()));
  button.click();
}, label.source);

const key = (browser, name, code) => browser.execute((pressed, place) => {
  const target = document.activeElement ?? document.body;
  target.dispatchEvent(new KeyboardEvent('keydown', { key: pressed, code: place, metaKey: true, bubbles: true, cancelable: true, composed: true }));
}, name, code);

/** Runs `journey` with the Semilla open in its Vista; `journey` says it quit the app by answering true. */
async function inSeed(journey, source = SEED, launch = (space) => launchAt(space, NOW)) {
  const space = seededSpace();
  writeFileSync(path.join(space, ZEED_FILE), source);
  const app = await launch(space);
  let quit = false;
  try {
    const { browser } = app;
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await sleep(200);
    await page(browser, 'click', 'Semilla', 'navigator');
    await eventually(() => inView(browser, 'read'), (view) => view.view === 'vv-doc-zeed-view' && view.cards.length > 0, { message: 'the Semilla in its Vista' });
    quit = (await journey({ browser, space, app })) === true;
  } finally {
    if (!quit) await app.close();
    removeSpace(space);
  }
}

/** Opens the card's paragraph in place and types at its end. */
async function typeInCard(browser, title = CARD, words = TYPED) {
  await inView(browser, 'dblclickCard', title);
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: `«${title}» open in place` });
  await inView(browser, 'caretAtEndOfInPlace');
  await type(browser, words);
  const view = await inView(browser, 'read');
  assert.ok(view.editing[0].endsWith(words.trim()), `the small editor reads ${JSON.stringify(view.editing)}`);
}

test('quitting with a paragraph open in place keeps what was typed in it', () => inSeed(async ({ browser, space, app }) => {
  await typeInCard(browser);
  await app.quit();
  assert.equal(text(space, ZEED_FILE), SEED.replace(DECISION, EDITED));
  return true;
}));

test('a pause saves the paragraph open in place, which stays open with the caret in it', () => inSeed(async ({ browser, space }) => {
  await typeInCard(browser);
  await holds(space, SEED.replace(DECISION, EDITED), 'the words saved on a pause');
  await sleep(600);
  await type(browser, ' De momento.');
  const view = await inView(browser, 'read');
  assert.equal(view.editing.length, 1, 'the paragraph closed when it was saved');
  assert.ok(view.editing[0].endsWith('Y nada más. De momento.'), `the typing went on in ${JSON.stringify(view.editing)}`);
  await inView(browser, 'pressEscapeInPlace');
  await holds(space, SEED.replace(DECISION, `${EDITED} De momento.`), 'the rest saved by Escape');
  await eventually(() => inView(browser, 'read'), (read) => read.editing.length === 0 && read.cards[0].body.endsWith('De momento.'), { message: 'the card with the new text' });
}));

test('going back with ⌘[ and choosing another document keep what was typed in place', () => inSeed(async ({ browser, space }) => {
  await typeInCard(browser);
  await key(browser, '[', 'BracketLeft');
  await holds(space, SEED.replace(DECISION, EDITED), 'the words saved on ⌘[');
  await eventually(() => inView(browser, 'read'), (view) => view.view === null && view.proseShown, { message: 'the part she came from' });
  await key(browser, ']', 'BracketRight');
  await eventually(() => inView(browser, 'read'), (view) => view.view === 'vv-doc-zeed-view' && view.editing.length === 0 && view.cards.length > 0, { message: 'the Semilla again' });
  await typeInCard(browser, 'La duda de Iris', ' Luego no.');
  await page(browser, 'click', 'Tono', 'navigator');
  await eventually(() => inView(browser, 'read'), (view) => view.view === 'vv-doc-tone-view', { message: 'the Tono' });
  assert.ok(text(space, ZEED_FILE).includes('cada carta que encuentra. Luego no.'), 'the words typed before choosing the Tono are not in zeed.md');
}));

test('a paragraph that only moved outside takes her words where it is now, with no question', () => inSeed(async ({ browser, space }) => {
  await typeInCard(browser);
  writeOutside(space, moved(SEED));
  await holds(space, moved(SEED).replace(DECISION, EDITED), 'the edit in the paragraph she opened, below the one that arrived');
  assert.deepEqual(await question(browser), [], 'she was asked about a paragraph that only moved');
  await type(browser, ' De momento.');
  await inView(browser, 'pressEscapeInPlace');
  await holds(space, moved(SEED).replace(DECISION, `${EDITED} De momento.`), 'what she typed after the move');
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0 && view.notes.includes(ARRIVED), { message: 'the Vista with the note that arrived' });
}));

test('a paragraph saved in place and then moved outside still takes what she types next', () => inSeed(async ({ browser, space }) => {
  await typeInCard(browser);
  const saved = SEED.replace(DECISION, EDITED);
  await holds(space, saved, 'the words saved on a pause');
  await sleep(500);
  writeOutside(space, moved(saved));
  await sleep(1500);
  await type(browser, ' De momento.');
  await inView(browser, 'pressEscapeInPlace');
  await holds(space, moved(saved).replace(EDITED, `${EDITED} De momento.`), 'the second edit in the same paragraph');
}));

/** Another program writes `outside` while the decision is open: nothing may be written, and she is asked with her words on the screen. */
async function asksAbout({ browser, space }, outside) {
  await typeInCard(browser);
  writeOutside(space, outside);
  const buttons = await eventually(() => question(browser), (shown) => shown.length > 0, { timeout: 9000, message: 'the question about the file changed outside' });
  assert.ok([FOLLOW, KEEP].every((label) => buttons.some((button) => label.test(button))), `the question offers ${JSON.stringify(buttons)}`);
  await sleep(2500);
  assert.equal(text(space, ZEED_FILE), outside, 'something was written before she answered');
  const view = await inView(browser, 'read');
  assert.ok(view.editing[0]?.endsWith('Y nada más.'), `her words are not on the screen: ${JSON.stringify(view.editing)}`);
}

test('a paragraph changed outside while it is open is never written over: she is asked, and keeps hers if she says so', () => inSeed(async (seed) => {
  const { browser, space } = seed;
  await asksAbout(seed, SEED.replace('Lo demás lo cuenta el farero.', 'Lo demás lo cuenta Nora.'));
  await press(browser, KEEP);
  await holds(space, SEED.replace(DECISION, EDITED), 'her version once she chose it');
  assert.equal((await inView(browser, 'read')).editing.length, 1, 'the paragraph closed under her');
}));

test('a paragraph deleted outside while it is open is not brought back over another one, and following the outside version closes it', () => inSeed(async (seed) => {
  const { browser, space } = seed;
  const outside = SEED.replace(`${DECISION}\n\n`, '');
  await asksAbout(seed, outside);
  await press(browser, FOLLOW);
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0 && view.cards.length === 4, { message: 'the Vista of the outside version' });
  await sleep(2500);
  assert.equal(text(space, ZEED_FILE), outside, 'the paragraph came back after she followed the outside version');
}));

test('of two identical paragraphs none is guessed when the file changes outside', () => {
  const twice = SEED.replace('## Las dos', `${DECISION}\n\n## Las dos`);
  return inSeed(async (seed) => asksAbout(seed, moved(twice)), twice);
});

test('«Añadir» puts the new paragraph after the one it was added to, wherever that one is now, and asks when it is gone', () => inSeed(async ({ browser, space }) => {
  const add = () => browser.execute(() => [...document.querySelectorAll('vv-zeed-decisions .sec-add ki-button')][0].click());
  await add();
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'the new decision open in place' });
  await inView(browser, 'caretAtEndOfInPlace');
  await type(browser, ' Nora calla.');
  writeOutside(space, moved(SEED));
  const written = await eventually(() => text(space, ZEED_FILE), (source) => source.includes('Nora calla.'), { timeout: 9000, message: 'the new decision saved' });
  const blocks = written.split('\n\n');
  const at = blocks.findIndex((block) => block.includes('Nora calla.'));
  assert.equal(blocks[at - 1], PROPOSAL, 'the new decision is not after the last one');
  assert.equal(written.replace(`${blocks[at]}\n\n`, ''), moved(SEED), 'something else changed');
  assert.deepEqual(await question(browser), []);
  await inView(browser, 'pressEscapeInPlace');
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0 && view.cards.length === 6, { message: 'the new decision as a card' });
  await sleep(500);

  await add();
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'another new decision open in place' });
  await inView(browser, 'caretAtEndOfInPlace');
  await type(browser, ' Iris también.');
  const without = text(space, ZEED_FILE).replace(`${blocks[at]}\n\n`, '');
  writeOutside(space, without);
  await eventually(() => question(browser), (shown) => shown.some((button) => KEEP.test(button)), { timeout: 9000, message: 'the question when the paragraph it goes after is gone' });
  assert.equal(text(space, ZEED_FILE), without, 'the new decision was put somewhere else');
}));

test('a word made bold in place is saved, though the words are the same', () => inSeed(async ({ browser, space }) => {
  await inView(browser, 'dblclickCard', CARD);
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'the paragraph open in place' });
  await browser.execute(() => {
    const editor = document.querySelector('.vv-in-place-editor [contenteditable="true"]');
    editor.focus();
    const last = editor.querySelector('p').lastChild;
    const at = last.textContent.indexOf('farero');
    getSelection().setBaseAndExtent(last, at, last, at + 'farero'.length);
  });
  await sleep(200);
  await key(browser, 'b', 'KeyB');
  await sleep(200);
  await inView(browser, 'pressEscapeInPlace');
  await holds(space, SEED.replace(DECISION, DECISION.replace('farero', '**farero**')), 'the bold word');
}));

const OTHER = '**Iris Calloway se queda el farol (propuesta).** Que lo apague ella al final.';

test('«Descartar» asked about one proposal never takes another one that slid into its place', () => {
  const source = SEED.replace(PROPOSAL, `${PROPOSAL}\n\n${OTHER}`);
  return inSeed(async ({ browser, space }) => {
    await inView(browser, 'pressOnCard', 'Iris Calloway, más cerca del faro', 'Descartar');
    await eventually(() => inView(browser, 'read'), (view) => view.asking !== null, { message: 'the question before discarding' });
    // Another program takes a paragraph above away: each proposal is now named as the one before it was.
    const outside = source.replace(`${DECISION}\n\n`, '');
    writeOutside(space, outside);
    await eventually(() => inView(browser, 'read'), (view) => view.cards.length === 5, { timeout: 9000, message: 'the Vista of the outside version' });
    await sleep(500);
    const asking = (await inView(browser, 'read')).asking;
    if (asking !== null) {
      await browser.execute(() => [...document.querySelectorAll('[role="alertdialog"] ki-button')].at(-1).click());
      await sleep(1500);
    }
    assert.ok(text(space, ZEED_FILE).includes(OTHER), 'the proposal she never discarded left the file');
  }, source);
});

test('the practice guide keeps what was typed in one of its paragraphs in place when the app quits', async () => {
  const space = seededSpace();
  const app = await launchAt(space, NOW);
  let quit = false;
  try {
    const { browser } = app;
    await openWork(browser);
    await chooseFromSpaceMenu(browser, 'Guía de práctica');
    await page(browser, 'click', 'Crear la guía', null);
    const view = await eventually(() => inView(browser, 'read'), (read) => read.view === 'vv-doc-guide-view' && read.notes.length > 0, { message: 'the guide in its Vista' });
    await typeInCard(browser, view.notes[0], ' Con calma.');
    await app.quit();
    quit = true;
    const files = readdirSync(space, { recursive: true }).filter((name) => name.endsWith('.md'));
    assert.ok(files.some((name) => readFileSync(path.join(space, name), 'utf8').includes('Con calma.')), 'the guide does not hold what she typed in place');
  } finally {
    if (!quit) await app.close();
    removeSpace(space);
  }
});

test('words dictated with the caret in a paragraph open in place go into that paragraph', async (t) => {
  const server = await serveModel();
  const model = modelFolder(server.manifest(), { ready: true });
  t.after(async () => {
    await server.close();
    model.remove();
  });
  await inSeed(async ({ browser, space }) => {
    await typeInCard(browser);
    await pressShortcut(browser);
    await eventually(() => page(browser, 'shownText', null), (shown) => shown.includes('Dictando en'), { message: 'the dictation' });
    await pressShortcut(browser);
    await holds(space, SEED.replace(DECISION, `${EDITED} ${WORDS}`), 'the dictated words after hers');
  }, SEED, (space) => dictationApp(space, model));
});
