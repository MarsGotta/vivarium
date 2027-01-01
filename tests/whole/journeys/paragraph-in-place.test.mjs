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
import { chmodSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { removeSpace, text } from '../support/space.mjs';
import { notice, said, undo } from '../support/library-page.mjs';
import { clipboard } from '../support/publish.mjs';
import { chooseFromSpaceMenu, eventually, openWork, page, type } from '../support/ui.mjs';
import { launchAt } from '../support/resume.mjs';
import { PILL_OF_A_FIELD, WORDS, dictationApp, modelFolder, pressShortcut, serveModel } from '../support/dictation.mjs';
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
  await inView(browser, 'pressCard', title);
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
  await inView(browser, 'pressInPlace', 'Enter');
  await holds(space, SEED.replace(DECISION, `${EDITED} De momento.`), 'the rest saved by ↵');
  await eventually(() => inView(browser, 'read'), (read) => read.editing.length === 0 && read.cards[0].body.endsWith('De momento.'), { message: 'the card with the new text' });
}));

const cards = async (browser) => (await inView(browser, 'read')).cards.map((card) => card.title);

// v1-spec.md, «Six gestures»: ↵ ends and Esc leaves it as it was.
test('Esc leaves the paragraph as it was, with what a pause had saved of it, and the focus on its pencil', () => inSeed(async ({ browser, space }) => {
  await typeInCard(browser);
  await holds(space, SEED.replace(DECISION, EDITED), 'the words saved on a pause');
  await type(browser, ' De momento.');
  await inView(browser, 'pressInPlace', 'Escape');
  await holds(space, SEED, 'the paragraph as it was');
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0 && view.cards[0].body === 'Lo demás lo cuenta el farero.', { message: 'the card as it was' });
  await sleep(1500);
  assert.equal(text(space, ZEED_FILE), SEED, 'what she let go was written later');
  const pencil = await browser.execute(() => document.activeElement?.closest('.ds-card')?.textContent.includes('Lo demás lo cuenta el farero.') ?? false);
  assert.ok(pencil, 'the keyboard lost its place');
}));

test('Esc on a new paragraph adds nothing, though a pause had saved it', () => inSeed(async ({ browser, space }) => {
  const before = await cards(browser);
  await browser.execute(() => document.querySelector('vv-zeed-decisions .sec-add ki-button').click());
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'the new decision open in place' });
  await inView(browser, 'caretAtEndOfInPlace');
  await type(browser, ' Nora calla.');
  await eventually(() => text(space, ZEED_FILE), (source) => source.includes('Nora calla.'), { timeout: 9000, message: 'the new decision saved on a pause' });
  await inView(browser, 'pressInPlace', 'Escape');
  await holds(space, SEED, 'the file without the decision she let go');
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0, { message: 'the new paragraph closed' });
  assert.deepEqual(await cards(browser), before);
}));

const LET_GO = 'El texto se queda como estaba.';
const NOT_BACK = 'No se ha podido deshacer';

/** Whether the notice at the foot is drawn: one said as another is pressed could be there and not be seen. */
const inSight = (browser) => browser.execute(() => [...document.querySelectorAll('vv-notices ki-toast')].some((toast) => getComputedStyle(toast).display !== 'none'));

/** Types in the decision, waits for a pause to save it and lets it go with Esc. */
async function letGoOfTheDecision({ browser, space }) {
  await typeInCard(browser);
  await holds(space, SEED.replace(DECISION, EDITED), 'the words saved on a pause');
  await inView(browser, 'pressInPlace', 'Escape');
  await said(browser, LET_GO);
  await holds(space, SEED, 'the paragraph as it was');
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0, { message: 'the paragraph closed' });
}

test('what Esc lets go comes back with «Deshacer», saved in its paragraph', () => inSeed(async (seed) => {
  const { browser, space } = seed;
  await letGoOfTheDecision(seed);
  assert.equal((await notice(browser)).undo, true, 'the notice has no way back');
  await undo(browser);
  await holds(space, SEED.replace(DECISION, EDITED), 'the words she had let go');
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0 && view.cards[0].body.endsWith('Y nada más.'), { message: 'the card with her words' });
}));

test('a new paragraph Esc lets go comes back with «Deshacer», where it was added', () => inSeed(async ({ browser, space }) => {
  await browser.execute(() => document.querySelector('vv-zeed-decisions .sec-add ki-button').click());
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'the new decision open in place' });
  await inView(browser, 'caretAtEndOfInPlace');
  await type(browser, ' Nora calla.');
  await inView(browser, 'pressInPlace', 'Escape');
  await said(browser, LET_GO);
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0, { message: 'the new paragraph closed' });
  assert.equal(text(space, ZEED_FILE), SEED);
  await undo(browser);
  const written = await eventually(() => text(space, ZEED_FILE), (source) => source.includes('Nora calla.'), { timeout: 9000, message: 'the new decision back' });
  const blocks = written.split('\n\n');
  const at = blocks.findIndex((block) => block.includes('Nora calla.'));
  assert.equal(blocks[at - 1], PROPOSAL, 'the new decision is not after the last one');
  assert.equal(written.replace(`${blocks[at]}\n\n`, ''), SEED, 'something else changed');
}));

test('Esc with nothing typed says nothing', () => inSeed(async ({ browser }) => {
  await inView(browser, 'pressCard', CARD);
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'the paragraph open in place' });
  await inView(browser, 'pressInPlace', 'Escape');
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 0, { message: 'the paragraph closed' });
  assert.equal(await notice(browser), null);
}));

test('a paragraph changed outside after Esc is not written over by «Deshacer»: the notice says so and gives what she typed to copy', () => inSeed(async (seed) => {
  const { browser, space } = seed;
  await letGoOfTheDecision(seed);
  const outside = SEED.replace('Lo demás lo cuenta el farero.', 'Lo demás lo cuenta Nora.');
  writeOutside(space, outside);
  await eventually(() => inView(browser, 'read'), (view) => view.cards[0].body === 'Lo demás lo cuenta Nora.', { timeout: 9000, message: 'the Vista of the outside version' });
  await undo(browser);
  await said(browser, NOT_BACK);
  await sleep(1500);
  assert.ok(await inSight(browser), 'the notice that says why is not drawn');
  assert.equal(text(space, ZEED_FILE), outside, 'the paragraph changed outside was written over');
  // It waits for her: it is all that still holds what she typed.
  await sleep(10_500);
  await browser.execute(() => [...document.querySelectorAll('vv-notices ki-button')].find((button) => button.textContent.trim() === 'Copiar lo escrito').click());
  await eventually(() => clipboard().text ?? '', (copied) => copied.endsWith('Y nada más.'), { message: 'what she typed, on the clipboard' });
}));

// A paragraph added at the end of a text with nothing in it could go back at the end of any text.
test('with another document open «Deshacer» writes into neither', () => inSeed(async ({ browser, space }) => {
  writeOutside(space, '---\ntype: Zeed\n---\n');
  await eventually(() => inView(browser, 'read'), (view) => view.cards.length === 0, { timeout: 9000, message: 'the Vista of an empty Semilla' });
  await browser.execute(() => document.querySelector('vv-zeed-decisions .sec-add ki-button').click());
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1, { message: 'the new decision open in place' });
  await inView(browser, 'caretAtEndOfInPlace');
  await type(browser, ' Nora calla.');
  await inView(browser, 'pressInPlace', 'Escape');
  await said(browser, LET_GO);
  await page(browser, 'click', 'Tono', 'navigator');
  await eventually(() => inView(browser, 'read'), (view) => view.view === 'vv-doc-tone-view', { message: 'the Tono' });
  await undo(browser);
  await said(browser, NOT_BACK);
  await sleep(1500);
  const files = readdirSync(space, { recursive: true }).filter((name) => name.endsWith('.md'));
  assert.ok(!files.some((name) => readFileSync(path.join(space, name), 'utf8').includes('Nora calla.')), 'her words were written into a document');
}));

test('an Esc that cannot be saved leaves the paragraph open, and ↵ still saves what is on the screen', () => inSeed(async ({ browser, space }) => {
  await typeInCard(browser);
  await holds(space, SEED.replace(DECISION, EDITED), 'the words saved on a pause');
  const folder = path.dirname(path.join(space, ZEED_FILE));
  chmodSync(folder, 0o555);
  try {
    await inView(browser, 'pressInPlace', 'Escape');
    await sleep(1500);
  } finally {
    chmodSync(folder, 0o755);
  }
  const view = await inView(browser, 'read');
  assert.ok(view.editing[0]?.endsWith('Y nada más.'), `her words are not on the screen: ${JSON.stringify(view.editing)}`);
  assert.equal(await notice(browser), null, 'the notice of a paragraph that stayed as it was');
  await inView(browser, 'pressInPlace', 'Enter');
  await eventually(() => inView(browser, 'read'), (read) => read.editing.length === 0, { message: 'the paragraph closed' });
  await holds(space, SEED.replace(DECISION, EDITED), 'the words she saw on the screen');
}));

test('⇧↵ goes on to another paragraph, and ↵ ends', () => inSeed(async ({ browser, space }) => {
  await typeInCard(browser);
  await inView(browser, 'pressInPlace', 'Enter', { shiftKey: true });
  await type(browser, 'Otra cosa.');
  await inView(browser, 'pressInPlace', 'Enter');
  await holds(space, SEED.replace(DECISION, `${EDITED}\n\nOtra cosa.`), 'the two paragraphs');
}));

test('a press on another card saves the one that was open and opens that one', () => inSeed(async ({ browser, space }) => {
  await typeInCard(browser);
  await inView(browser, 'pressCard', 'La duda de Iris');
  await eventually(() => inView(browser, 'read'), (view) => view.editing.length === 1 && view.editing[0].includes('cada carta que encuentra'), { message: 'the card she pressed open in place' });
  assert.equal(text(space, ZEED_FILE), SEED.replace(DECISION, EDITED));
}));

test('a press on a button of the card, or that ends a selection of its words, does not write in it', () => inSeed(async ({ browser }) => {
  await inView(browser, 'pressOnCard', 'Iris Calloway, más cerca del faro', 'Descartar');
  await eventually(() => inView(browser, 'read'), (view) => view.asking !== null, { message: 'the question before discarding' });
  assert.deepEqual((await inView(browser, 'read')).editing, [], 'the card opened under its button');
  await browser.execute(() => {
    const words = document.querySelector('.ds-card p');
    getSelection().selectAllChildren(words);
  });
  await inView(browser, 'pressCard', CARD);
  await sleep(400);
  assert.deepEqual((await inView(browser, 'read')).editing, [], 'the card opened over the words she had selected');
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
  await inView(browser, 'pressInPlace', 'Enter');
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
  await inView(browser, 'pressInPlace', 'Enter');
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
  await inView(browser, 'pressInPlace', 'Enter');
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
  await inView(browser, 'pressCard', CARD);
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
  await inView(browser, 'pressInPlace', 'Enter');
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
    await eventually(() => page(browser, 'find', PILL_OF_A_FIELD), (hits) => hits.length > 0, { message: 'the dictation' });
    await pressShortcut(browser);
    await holds(space, SEED.replace(DECISION, `${EDITED} ${WORDS}`), 'the dictated words after hers');
  }, SEED, (space) => dictationApp(space, model));
});
