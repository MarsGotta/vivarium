// The owner decision of 29 December 2026: the assistants propose any change the app can make, on a card in plain
// words. Nothing is written until she accepts it, and «Deshacer» gives the file back as it was.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { read, withTeam } from '../support/agent-memory.mjs';
import { PART_2 } from '../support/paths.mjs';
import { sendChat } from '../support/chat.mjs';
import { waitForText } from '../support/claude-review.mjs';
import { wordsIn, writeIn } from '../support/forms.mjs';
import { eventually, page, type, typeAtEnd } from '../support/ui.mjs';

const NOT_UNDONE = 'no se ha deshecho nada';
const NORA = 'tidewater/roots/characters/nora-vance.md';
const ANSWER = 'Te lo dejo en una tarjeta.';
const APPLIED = 'Aceptada · la raíz cambió y el mapa se recalculó';

/** The card as the author reads it: its heading, one line for each change and its buttons. */
const shownCard = (browser) => browser.execute(() => {
  const card = document.querySelector('vv-chat-changes');
  return card && {
    heading: card.querySelector('.heading')?.textContent.trim() ?? '',
    lines: [...card.querySelectorAll('.line')].map((line) => line.textContent.trim()),
    buttons: [...card.querySelectorAll('ki-button')].map((button) => button.textContent.trim()),
  };
});

const press = (browser, label) => eventually(() => browser.execute((text) => {
  const button = [...document.querySelectorAll('vv-chat-changes ki-button')].find((item) => item.textContent.trim() === text);
  const inner = button?.shadowRoot.querySelector('button');
  if (!inner || button.disabled || inner.disabled) return false;
  inner.click();
  return true;
}, label), Boolean, { message: `«${label}» ready on the card` });

async function asked(browser) {
  await sendChat(browser, 'Apunta lo de Nora.');
  await waitForText(browser, ANSWER, 'panel');
  return eventually(() => shownCard(browser), (card) => Boolean(card?.lines.length), { message: 'the card of changes' });
}

test('a card with one change writes nothing until she accepts it, and «Deshacer» takes it back', () =>
  withTeam({ review: 'chat-changes' }, async (browser, space) => {
    const before = read(space, NORA);
    const card = await asked(browser);
    assert.equal(card.heading, 'Propuesta');
    assert.deepEqual(card.lines, ['Nora Vance · En una línea: La que vigila el puerto.']);
    assert.deepEqual(card.buttons, ['Aceptar', 'Editar', 'Rechazar']);
    assert.equal(read(space, NORA), before);
    await press(browser, 'Aceptar');
    await waitForText(browser, APPLIED, 'panel');
    await eventually(() => read(space, NORA), (text) => text.includes('La que vigila el puerto.'), { message: 'the line on the page' });
    await press(browser, 'Deshacer');
    await eventually(() => read(space, NORA), (text) => !text.includes('La que vigila el puerto.'), { message: 'the line taken back' });
  }));

test('a card with several changes is accepted at once, in order', () =>
  withTeam({ review: 'chat-changes-many' }, async (browser, space) => {
    const before = read(space, NORA);
    const card = await asked(browser);
    assert.equal(card.heading, 'Propuesta · 2 cambios');
    assert.deepEqual(card.lines, ['Nora Vance · propiedad nueva: Oficio (Texto)', 'Nora Vance · Oficio: root']);
    assert.deepEqual(card.buttons, ['Aceptar todo', 'Editar', 'Rechazar']);
    assert.equal(read(space, NORA), before);
    await press(browser, 'Aceptar todo');
    await waitForText(browser, APPLIED, 'panel');
    await eventually(() => read(space, NORA), (text) => /value: root\b/.test(text), { message: 'the value on the page' });
  }));

test('a field of a card she empties stays, for her to write it again', () =>
  withTeam({ review: 'chat-changes' }, async (browser) => {
    const field = 'vv-chat-changes textarea';
    await asked(browser);
    await press(browser, 'Editar');
    await eventually(() => wordsIn(browser, field), (value) => value !== null, { message: 'the field' });
    await writeIn(browser, field, '');
    await writeIn(browser, field, 'La que cuida el faro.');
    await eventually(() => wordsIn(browser, field), (value) => value === 'La que cuida el faro.', { message: 'her new words' });
  }));

const asking = (browser) => browser.execute(() => document.querySelector('vv-conflict-dialog') !== null);
const scenes = (browser) => browser.execute(() => document.querySelectorAll('.ProseMirror .vv-scene-break, .ProseMirror hr').length);

test('a card that cuts a scene of the part she is writing keeps her words, and «Deshacer» never loses them', () =>
  withTeam({ review: 'chat-changes-scene' }, async (browser, space) => {
    await asked(browser);
    const drawn = await scenes(browser);
    await typeAtEnd(browser, -1, ' Antes de aceptar.');
    await press(browser, 'Aceptar');
    await eventually(() => scenes(browser), (count) => count > drawn, { message: 'the cut in the editor' });
    await typeAtEnd(browser, -1, ' Y después.');
    await eventually(() => read(space, PART_2), (text) => text.includes('Antes de aceptar. Y después.'), { message: 'her words in the file' });
    assert.equal(await asking(browser), false, 'no question about an outside change');
    const kept = read(space, PART_2);
    await press(browser, 'Deshacer');
    await waitForText(browser, NOT_UNDONE, 'panel');
    assert.equal(read(space, PART_2), kept);
    assert.equal(await asking(browser), false);
  }));

test('a card that renames the part she is writing shows its name in the navigator, and she goes on writing', () =>
  withTeam({ review: 'chat-changes-part' }, async (browser, space) => {
    await asked(browser);
    await typeAtEnd(browser, -1, ' Antes de aceptar.');
    await press(browser, 'Aceptar');
    await eventually(() => page(browser, 'shownText', 'navigator'), (words) => String(words).includes('La marea'), { message: 'the new name' });
    await typeAtEnd(browser, -1, ' Y después.');
    await eventually(() => read(space, PART_2), (text) => text.includes('Antes de aceptar. Y después.'), { message: 'her words in the file' });
    assert.equal(await asking(browser), false);
    await press(browser, 'Deshacer');
    await waitForText(browser, NOT_UNDONE, 'panel');
    assert.ok(read(space, PART_2).includes('La marea'));
    assert.ok(read(space, PART_2).includes('Antes de aceptar. Y después.'));
  }));

/** A second chapter to move the open part into. */
function anotherChapter(space) {
  const folder = join(space, 'tidewater/branches/ep3-harvest-festival/ch-06-lantern');
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, 'branch.md'), '---\ntype: Branch\nx-vivarium-level: chapter\nx-vivarium-order: 6\n---\n');
}

test('a card that moves the part she is writing leaves it open where it went, with her caret where it was', () =>
  withTeam({ review: 'chat-changes-move', seed: anotherChapter }, async (browser, space) => {
    await asked(browser);
    await typeAtEnd(browser, -1, ' Antes de aceptar.');
    await press(browser, 'Aceptar');
    const moved = join(space, 'tidewater/branches/ep3-harvest-festival/ch-06-lantern');
    const file = () => readdirSync(moved).filter((name) => name !== 'branch.md');
    await eventually(async () => file(), (names) => names.length === 1, { message: 'the part in its new chapter' });
    await waitForText(browser, 'Aceptada', 'panel');
    // The text takes her keys again once it has been read where it went.
    await eventually(() => page(browser, 'editor'), (editor) => editor.text?.includes('Antes de aceptar.') && editor.blocks.at(-1).editable, { message: 'the part still open' });
    await type(browser, ' Y después.');
    await eventually(async () => readFileSync(join(moved, file()[0]), 'utf8'), (text) => text.includes('Antes de aceptar. Y después.'), { message: 'her words where the part went' });
    assert.equal(await asking(browser), false);
  }));

/** What the templates of the work say, when it has files of its own for them. */
function templates(space) {
  const folder = join(space, 'tidewater/templates');
  const files = existsSync(folder) ? readdirSync(folder) : [];
  return files.map((name) => readFileSync(join(folder, name), 'utf8')).join('\n');
}

test('a card over a template and over what the tree calls its outline is written, and shown, when she accepts it', () =>
  withTeam({ review: 'chat-changes-settings' }, async (browser, space) => {
    const navigator = async () => String(await page(browser, 'shownText', 'navigator'));
    assert.match(await navigator(), /Escaleta/);
    const card = await asked(browser);
    assert.deepEqual(card.lines, ['Personaje · propiedad nueva: Oficio (Texto)', 'El orden se llama: Guion']);
    assert.doesNotMatch(templates(space), /Oficio/);
    await press(browser, 'Aceptar todo');
    await waitForText(browser, 'Aceptada', 'panel');
    await eventually(async () => templates(space), (text) => text.includes('Oficio') && text.includes('De qué vive'), { message: 'the property in the template' });
    await eventually(navigator, (words) => words.includes('Guion') && !words.includes('Escaleta'), { message: 'the new name in the navigator' });
    assert.equal(await asking(browser), false);
  }));
