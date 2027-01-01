// gdd:E68, gdd:E69, gdd:E70 — «Añadir a una raíz» (P21): the card beside the selection keeps words in a root, the part's text never
// changes, a field is never written over without asking and every addition can be taken back.
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { drag, card, gone, openCard, openPart, pressIn, search, shows, toast } from '../support/add-to-root.mjs';
import { launchApp } from '../support/app.mjs';
import { inCanon, openCanon } from '../support/canon.mjs';
import { makeChatSpace, sendChat } from '../support/chat.mjs';
import { fakeClaude, waitForText } from '../support/claude-review.mjs';
import { choose } from '../support/notebook.mjs';
import { openComments } from '../support/review-comments.mjs';
import { enterFocus } from '../support/focus.mjs';
import { offered, typeKeys } from '../support/insert.mjs';
import { removeSpace, snapshot } from '../support/space.mjs';
import { answersHeld, slow } from '../support/waits.mjs';
import { inRoots, NORA, openRoot, ROOTS } from '../support/roots.mjs';
import { eventually, page } from '../support/ui.mjs';

const CHAPTER = 'tidewater/branches/ep3-harvest-festival/ch-05-iris';
const LETTERS = `${ROOTS}/secrets/letters.md`;
const SENTENCE = 'Nora contaba las barcas amarradas';

const read = (space, file) => readFileSync(path.join(space, file), 'utf8');
const until = (space, file, held) => eventually(() => read(space, file), (text) => text.includes(held), { message: `«${held}» in ${file}` });
const noticed = (browser, words) => eventually(() => toast(browser), (text) => text.includes(words), { message: `the notice «${words}»` });

const inPart = (label, run) => inRoots(async (browser, space) => {
  await openPart(browser, label);
  return run(browser, space);
});

test('E68 · with the keyboard alone, ⇧⌘A ↵ ↵ keeps a sentence of a draft as a draft fact, and ⌘Z gives the root its bytes back', () => inPart('Parte (II)', async (browser, space) => {
  const part = read(space, `${CHAPTER}/part-2.md`);
  const before = read(space, NORA);
  await openCard(browser, 0, SENTENCE);
  await shows(browser, 'Cerca de esta frase');
  await browser.keys(['Enter']);
  await shows(browser, 'Dato de la ficha');
  await shows(browser, 'Sale de 5 (II). Será firme cuando la publiques.');
  await browser.keys(['Enter']);
  await gone(browser);
  await noticed(browser, 'Añadido a Nora Vance');
  // The board AnadirRaizHecho: nothing is selected any more and no bar covers the text; the caret waits after the words.
  await eventually(() => browser.execute(() => [getSelection().isCollapsed, document.activeElement.classList.contains('ProseMirror'), document.querySelector('vv-selection-bar') === null]),
    (now) => now.every(Boolean), { message: 'the words let go, with the caret in the text' });
  await until(space, NORA, SENTENCE);
  const written = read(space, NORA);
  assert.match(written, /\[\^1\]: \[[^\]]+\]\(\.\.\/\.\.\/branches\/ep3-harvest-festival\/ch-05-iris\/part-2\.md\), borrador/);
  assert.equal(read(space, `${CHAPTER}/part-2.md`), part, 'the text of the part never changes');
  await eventually(() => browser.execute(() => document.querySelector('.ProseMirror .vv-root-mark')?.getAttribute('aria-label') ?? ''), (label) => label.includes('Nora Vance'), { message: 'the mark in the margin' });
  // AnadirRaizHecho: pointing at the mark shows what was kept, and the block's handle does not stand over it.
  await (await browser.$('.ProseMirror .vv-root-mark')).moveTo();
  // The webdriver moves the pointer without the events of coming onto and leaving an element.
  const onMark = (name) => browser.execute((name) => document.querySelector('.ProseMirror .vv-root-mark').dispatchEvent(new PointerEvent(name)), name);
  await onMark('pointerenter');
  const pointed = await eventually(() => browser.execute(() => {
    const mark = document.querySelector('.ProseMirror .vv-root-mark');
    const box = mark.getBoundingClientRect();
    const [name, kept] = mark.querySelectorAll('.vv-root-note > *');
    return { name: name?.textContent ?? '', kept: kept?.textContent ?? '', onTop: mark.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2)),
      handle: document.querySelector('.vv-handle')?.checkVisibility() ?? false };
  }), (now) => now.name !== '', { message: 'the card of the mark' });
  assert.deepEqual([pointed.name, pointed.onTop, pointed.handle], ['Nora Vance', true, true]);
  assert.ok(pointed.kept.endsWith(SENTENCE) || pointed.kept.includes(SENTENCE), pointed.kept);
  // The words of the card are never words of her text.
  await onMark('pointerleave');
  await eventually(() => browser.execute(() => document.querySelector('.vv-root-note') === null), Boolean, { message: 'the card gone' });
  await browser.keys(['Meta', 'z']);
  await eventually(() => read(space, NORA), (text) => text === before, { message: 'the root with its bytes again' });
  assert.equal(read(space, `${CHAPTER}/part-2.md`), part);
}));

test('E68 · Esc closes the card and leaves the selection on, with nothing written', () => inPart('Parte (II)', async (browser, space) => {
  const before = read(space, NORA);
  await openCard(browser, 0, SENTENCE);
  await browser.keys(['Escape']);
  await gone(browser);
  assert.equal(await browser.execute(() => getSelection().toString()), SENTENCE);
  assert.equal(read(space, NORA), before);
}));

test('E69 · a name no root has makes one, born a draft with the part as its source and the word as an alias, and undo removes it', () => inPart('Parte (II)', async (browser, space) => {
  const made = `${ROOTS}/objects/el-abrigo.md`;
  await openCard(browser, 0, 'chaquetón');
  await search(browser, 'El abrigo');
  await shows(browser, 'No hay ninguna raíz con ese nombre.');
  await shows(browser, 'Crear «El abrigo»…');
  await browser.keys(['Enter']);
  await shows(browser, 'Raíz nueva');
  await shows(browser, 'Nace en borrador, con 5 (II) como fuente.');
  await shows(browser, 'Reconocer también «chaquetón»');
  await pressIn(browser, 'Objeto');
  await pressIn(browser, 'Crear raíz');
  await gone(browser);
  await noticed(browser, 'Añadido a El abrigo');
  const written = await until(space, made, 'chaquetón');
  assert.match(written, /status: draft/);
  assert.match(written, /ch-05-iris\/part-2\.md/);
  assert.match(written, /x-vivarium-alias: \["chaquetón"\]/);
  await pressIn(browser, 'Deshacer', 'vv-notices');
  await eventually(() => existsSync(path.join(space, made)), (there) => !there, { message: 'the new root gone' });
}));

test('alias · one to three words are proposed as another name of the root, and only that line is added', () => inPart('Parte (II)', async (browser, space) => {
  const before = read(space, NORA);
  await openCard(browser, 0, 'quien cuenta deudas');
  await search(browser, 'Nora Vance');
  await browser.keys(['Enter']);
  await shows(browser, 'Otro nombre suyo.');
  assert.equal(await browser.execute(() => document.querySelector('vv-keep-step [aria-checked="true"]')?.textContent.trim().startsWith('Alias')), true);
  await pressIn(browser, 'Añadir alias');
  await noticed(browser, 'Añadido a Nora Vance');
  await until(space, NORA, 'quien cuenta deudas');
  const written = read(space, NORA);
  assert.match(written, /x-vivarium-alias: \[Nora, "quien cuenta deudas"\] # as printed/);
  assert.equal(written.split('\n').filter((line) => !before.split('\n').includes(line)).length, 1);
}));

test('E70 · a field that says something else is shown beside the words and nothing is written until she chooses; then it is already saved', () => inPart('Parte (II)', async (browser, space) => {
  const before = read(space, NORA);
  await openCard(browser, 0, SENTENCE);
  await search(browser, 'Nora Vance');
  await browser.keys(['Enter']);
  await shows(browser, 'Qué se guarda');
  await choose(browser, 'Campo', 'x-vivarium-role');
  await pressIn(browser, 'Añadir');
  await shows(browser, 'ya tiene un valor');
  await shows(browser, 'Vigila el puerto');
  await shows(browser, 'Dejar la ficha y poner un comentario en la frase');
  assert.equal(read(space, NORA), before, 'nothing is written without asking');
  await pressIn(browser, 'Era un error: cambiarlo del todo');
  await pressIn(browser, 'Seguir');
  await noticed(browser, 'Añadido a Nora Vance');
  await until(space, NORA, `x-vivarium-role: '${SENTENCE}' # keep this comment`);
  assert.equal(read(space, NORA), before.replace("'Vigila el puerto'", `'${SENTENCE}'`), 'only the value changes, quoted as it was');
  await openCard(browser, 0, SENTENCE);
  await shows(browser, 'Esta frase ya está en Nora Vance');
  assert.ok((await card(browser)).includes('Abrir la raíz'));
}));

test('E70 · «Cambia desde» keeps what the sheet said until that part, and only from it on says the new words', () => inPart('Parte (II)', async (browser, space) => {
  await openCard(browser, 0, SENTENCE);
  await search(browser, 'Nora Vance');
  await browser.keys(['Enter']);
  await shows(browser, 'Qué se guarda');
  await choose(browser, 'Campo', 'x-vivarium-role');
  await pressIn(browser, 'Añadir');
  await shows(browser, 'Hasta ahí sigue siendo Vigila el puerto');
  await pressIn(browser, 'Cambia desde');
  await pressIn(browser, 'Seguir');
  await noticed(browser, 'Añadido a Nora Vance');
  await until(space, NORA, 'since:');
  const written = read(space, NORA);
  assert.match(written, /value: Vigila el puerto\n\s+- value: [^\n]+\n\s+since: \S+part-2\.md/);
}));

test('secret · «Alguien se entera aquí» writes who suspects it since the part, never as knowing', () => inPart('Parte (II)', async (browser, space) => {
  await openCard(browser, 0, 'Iris caminaba delante, con las manos hundidas');
  await search(browser, 'cartas');
  await browser.keys(['Enter']);
  await shows(browser, 'Alguien se entera aquí');
  await choose(browser, 'Cuánto', 'suspects');
  await shows(browser, 'Cambia «Descubrimientos».');
  await pressIn(browser, 'Añadir');
  await noticed(browser, 'Añadido a Las cartas');
  // Her «not yet» is something still to come with no place, so «Descubrimientos» keeps the moment: since this part, suspecting.
  await until(space, LETTERS, 'value: suspects');
  const written = read(space, LETTERS);
  assert.match(written, /who: \.\.\/characters\/iris-calloway\.md\n\s+value: suspects\n\s+since: \S+part-2\.md/);
  assert.doesNotMatch(written, /iris-calloway\.md\n\s+value: knows/);
}));

test('secret · who she chose to learn it stays chosen when «Descubrimientos» answers afterwards', () => inPart('Parte (II)', async (browser, space) => {
  await slow(browser, 'discoveries', 5000);
  await openCard(browser, 0, 'Iris caminaba delante, con las manos hundidas');
  await search(browser, 'cartas');
  await browser.keys(['Enter']);
  await shows(browser, 'Alguien se entera aquí');
  const who = () => browser.execute(() => {
    const select = document.querySelector('vv-keep-options ki-select[label="Quién"]');
    return { chosen: select?.value ?? '', offered: [...select?.querySelectorAll('ki-option') ?? []].map((option) => [option.textContent.trim(), option.getAttribute('value') ?? option.value]) };
  });
  const before = await eventually(who, ({ offered }) => offered.length > 0, { message: 'who can find it out' });
  const nora = before.offered.find(([name]) => name === 'Nora Vance')[1];
  assert.notEqual(before.chosen, nora, 'the words name Iris');
  await choose(browser, 'Quién', nora);
  await eventually(() => answersHeld(browser), (held) => held > 0, { message: '«Descubrimientos» answering, its answer still held' });
  const after = await eventually(who, ({ offered }) => offered.length > before.offered.length, { message: 'who reads, once «Descubrimientos» answers', timeout: 10_000 });
  assert.equal(after.chosen, nora);
}));

/** Every file of the space but the root that is written to and what Vivarium can rebuild. */
const others = (space, root) => Object.fromEntries(Object.entries(snapshot(space)).filter(([file]) => file !== root && !file.includes('.vivarium/') && !file.includes('.git/')));

test('root page · what a field shows is not drawn again in the text, and editing the rest keeps every byte of it', () => inPart('Parte (II)', async (browser, space) => {
  await openCard(browser, 0, SENTENCE);
  await shows(browser, 'Cerca de esta frase');
  await browser.keys(['Enter']);
  await shows(browser, 'Qué se guarda');
  await browser.keys(['Enter']);
  await noticed(browser, 'Añadido a Nora Vance');
  await until(space, NORA, SENTENCE);
  const kept = read(space, NORA);
  await page(browser, 'click', 'Raíces', 'navigator');
  await openRoot(browser, 'Nora Vance');
  const drawn = () => browser.execute(() => ({
    text: [...document.querySelectorAll('.vv-prose > *')].filter((node) => node.offsetParent !== null).map((node) => node.textContent).join('\n'),
    // The kept words stand under their property (P6).
    field: document.querySelector('vv-property-list')?.innerText ?? '',
  }));
  const shown = await eventually(drawn, ({ text, field }) => field.includes('añadido ahora') && !text.includes(SENTENCE), { message: 'the fact in its field only' });
  assert.match(shown.field, /De 5 \(II\)\s*borrador · añadido ahora/, 'the part it came from, as AnadirRaizFicha names it');
  assert.doesNotMatch(shown.text, /\[\^1\]|borrador/);
  await browser.execute(() => {
    const paragraph = [...document.querySelectorAll('.vv-prose > p')].find((node) => node.offsetParent !== null);
    getSelection().setPosition(paragraph.lastChild, paragraph.lastChild.textContent.length);
    paragraph.closest('.ProseMirror').focus();
  });
  await browser.keys([' ', 'M', 'á', 's', '.']);
  const written = await eventually(() => read(space, NORA), (text) => text.includes('Más.'), { timeout: 12_000, message: 'the edit saved' });
  // Saving the root turns its old field into a property (brief of P6): the comment goes to the end of the header.
  const turned = kept.replace(/x-vivarium-role: .*\n/, '').replace('x-other-tool: "kept exactly"\n', 'x-other-tool: "kept exactly"\nx-vivarium-properties:\n  - name: Papel\n    holds: text\n    values:\n      - value: Vigila el puerto\n# keep this comment\n');
  assert.equal(written.replace(' Más.', ''), turned, 'the kept fact, its source and every other byte are as they were');
}));

test('focus mode · ⇧⌘A opens the card there too', () => inPart('Parte (II)', async (browser) => {
  await enterFocus(browser);
  await openCard(browser, 0, SENTENCE);
  await shows(browser, 'Cerca de esta frase');
}));

test('«/» · a root made from the menu is born from the part she is writing', () => inPart('Parte (II)', async (browser, space) => {
  const part = read(space, `${CHAPTER}/part-2.md`);
  await browser.execute(() => {
    const paragraph = document.querySelector('.vv-prose').lastElementChild;
    getSelection().setPosition(paragraph.lastChild, paragraph.lastChild.textContent.length);
    paragraph.closest('.ProseMirror').focus();
  });
  await browser.keys('Enter');
  await typeKeys(browser, '/bicicleta');
  await eventually(() => offered(browser), (rows) => rows[0] === 'Crear la raíz «bicicleta»…', { message: 'the offer to make it' });
  await browser.keys('Enter');
  await shows(browser, 'Raíz nueva');
  await shows(browser, 'Nace en borrador');
  assert.equal(read(space, `${CHAPTER}/part-2.md`).includes('[['), false);
  assert.ok(read(space, `${CHAPTER}/part-2.md`).startsWith(part.trimEnd()), 'her prose is as it was');
}));

test('published part · a protected text takes it too, and what comes from it enters firm', () => inPart('Parte (I)', async (browser, space) => {
  const part = read(space, `${CHAPTER}/part-1.md`);
  const rest = others(space, NORA);
  await openCard(browser, 1, 'Nora la esperaba en la cocina, con la radio encendida');
  await search(browser, 'Nora Vance');
  await browser.keys(['Enter']);
  await shows(browser, 'Sale de 5 (I), publicada: entra como firme.');
  await pressIn(browser, 'Añadir');
  await noticed(browser, 'Añadido a Nora Vance');
  await until(space, NORA, 'con la radio encendida');
  assert.doesNotMatch(read(space, NORA), /borrador/);
  assert.equal(read(space, `${CHAPTER}/part-1.md`), part);
  // No text of the work changed, so there is no revision of the published part in the Cuaderno, nor any other file.
  assert.deepEqual(others(space, NORA), rest);
}));

test('canon · words of a canon document are kept with a link to it, as no draft', () => inCanon(async (browser, space) => {
  await openCanon(browser);
  await drag(browser, 'vv-canon-reader', 'Te dejé la llave en el muelle.');
  await pressIn(browser, 'Añadir a una raíz', 'vv-selection-offer');
  await shows(browser, 'Añadir a una raíz');
  await search(browser, 'Nora');
  await browser.keys(['Enter']);
  await shows(browser, 'Cita');
  await pressIn(browser, 'Cita', 'vv-keep-step');
  await pressIn(browser, 'Añadir', 'vv-keep-step .vv-ar-f');
  await gone(browser);
  await until(space, NORA, 'Te dejé la llave en el muelle.');
  assert.match(read(space, NORA), /\(\.\.\/\.\.\/canon\/noche-de-las-luces\.md\)/, 'the link reaches the document inside canon/');
}));

test('chat · words of an answer are kept marked as a proposal she accepted', async () => {
  const space = makeChatSpace();
  const fake = fakeClaude({ review: 'chat-documents' });
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    const { browser } = app;
    await openComments(browser);
    await page(browser, 'click', 'Chat', 'panel');
    await waitForText(browser, 'Nueva conversación', 'panel');
    await sendChat(browser, '¿Cómo podría Theo descubrir el plan?');
    await waitForText(browser, 'Leyendo:', 'panel');
    fake.finish();
    await waitForText(browser, 'La campana marca la salida.', 'panel');
    await drag(browser, 'vv-chat .reply', 'La campana marca la salida.');
    await pressIn(browser, 'Añadir a una raíz', 'vv-selection-offer');
    await shows(browser, 'Añadir a una raíz');
    await search(browser, 'Nora Vance');
    await browser.keys(['Enter']);
    await shows(browser, 'Cita');
    await pressIn(browser, 'Cita', 'vv-keep-step');
    await pressIn(browser, 'Añadir', 'vv-keep-step .vv-ar-f');
    await gone(browser);
    await until(space, NORA, 'La campana marca la salida.');
    assert.match(read(space, NORA), /propuesta de la IA que aceptaste/);
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
});
