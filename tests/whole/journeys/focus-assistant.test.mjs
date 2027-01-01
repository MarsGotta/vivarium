// gdd:focus-assistant-1 to focus-assistant-9 — E17 and E76: in focus mode only the text is left and, at one side, the mark of
// Vivarium, which opens the conversation of the panel beside the text without moving it.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { makeChatSpace } from '../support/chat.mjs';
import { fakeClaude, QUOTE, waitForText } from '../support/claude-review.mjs';
import { ask, assistant, clickIn, enterFocus, escape, FOCUS, placesOf, press, seen, TALK } from '../support/focus.mjs';
import { PART_2 } from '../support/paths.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page, typeAtEnd } from '../support/ui.mjs';

const PROPOSED = 'El muelle olía a salitre';

async function inFocus(setup, run) {
  const space = makeChatSpace();
  const fake = fakeClaude(setup);
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    await openWork(app.browser);
    await expandAll(app.browser);
    await openBranch(app.browser, 'Parte (II)');
    await enterFocus(app.browser);
    await run(app.browser, fake, () => readFileSync(`${space}/${PART_2}`, 'utf8'));
  } catch (error) {
    if (fake.saw('error')) throw new Error(fake.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

test('focus-assistant-1 (E17) · only the text and the mark are left, and the mark nearly goes out while she types', async () => {
  await inFocus({ review: 'chat-thinking' }, async (browser) => {
    for (const region of ['navigator', 'panel', 'titleBar', 'statusBar']) assert.equal(await page(browser, 'shownText', region), null, region);
    const calm = await seen(browser, ({ mark }) => mark.opacity > 0.5, 'the mark at rest');
    assert.deepEqual([calm.mark.name, calm.mark.dot, calm.card, calm.foot], ['Hablar con Claude', false, null, 'esc para volver']);
    await typeAtEnd(browser, 0, ' La linterna se apagó.');
    await seen(browser, ({ mark }) => mark.opacity < 0.3, 'the mark while she types');
    await browser.execute(() => document.dispatchEvent(new MouseEvent('mousemove', { bubbles: true })));
    await seen(browser, ({ mark }) => mark.opacity > 0.5, 'the mark once the mouse moves');
  });
});

test('focus-assistant-2 (E76) · the card opens beside the text without moving it, and closes with the same keys', async () => {
  await inFocus({ review: 'chat-thinking' }, async (browser) => {
    const places = await placesOf(browser);
    await press(browser, TALK);
    const { card, foot } = await seen(browser, ({ card }) => card !== null, 'the card');
    assert.deepEqual(await placesOf(browser), places, 'the text stays where it was');
    const text = await browser.execute(() => document.querySelector('.vv-prose').getBoundingClientRect().right);
    assert.ok(card.at.left > text, 'the card covers no text');
    assert.equal(foot, 'esc para cerrar el asistente');
    for (const words of ['Lee esta parte y tus raíces. No cambia el texto por su cuenta.', '¿Cómo sigo desde aquí?', '¿Qué sabe Nora en este momento?', 'Dame otra palabra']) assert.ok(card.words.includes(words), words);
    assert.equal(card.hint, 'Pregunta sobre esta parte…');
    // A question to start from is written for her, and she sends it.
    await clickIn(browser, '¿Cómo sigo desde aquí?');
    await eventually(() => browser.execute((at) => document.querySelector(`${at} ki-prompt-input`).value, FOCUS), (value) => value === '¿Cómo sigo desde aquí?');
    await press(browser, TALK);
    await seen(browser, ({ card, mark }) => card === null && mark !== null, 'the card closed');
    assert.ok(await browser.execute(() => document.querySelector('.tiptap').contains(document.activeElement)), 'she can go on writing');
  });
});

test('focus-assistant-3 (E76) · with a phrase selected the question is about it, and the change enters only with «Aplicar»', async () => {
  await inFocus({ review: 'chat-prose' }, async (browser, fake, source) => {
    const before = source();
    assert.equal(await page(browser, 'selectBetween', QUOTE, 0, QUOTE, QUOTE.length), QUOTE);
    await press(browser, TALK);
    const { card } = await seen(browser, ({ card }) => card?.quote === QUOTE, 'the phrase in the card');
    assert.ok(card.words.includes('Pregunta lo que quieras sobre esta frase.'));
    assert.equal(card.hint, '¿Suena repetido?');
    await ask(browser, 'Arréglalo');
    const proposed = await seen(browser, ({ card }) => card?.words.includes('Aplicar'), 'the change');
    assert.ok(proposed.card.words.includes(PROPOSED));
    assert.ok(proposed.card.words.includes('Descartar'));
    assert.equal(proposed.card.hint, 'Responder…');
    assert.equal(source(), before, 'nothing enters by itself');
    await clickIn(browser, 'Aplicar');
    await eventually(source, (text) => text === before.replace(QUOTE, PROPOSED), { message: 'the change in the file' });
    await eventually(() => browser.execute(() => document.querySelector('.tiptap').textContent), (text) => text.includes(PROPOSED), { message: 'the change in the text' });
    // Back in the text, ⌘Z takes it out.
    await escape(browser);
    await press(browser, { key: 'z', code: 'KeyZ', metaKey: true });
    await eventually(source, (text) => text === before, { message: 'the text as it was' });
  });
});

test('focus-assistant-4 (E76) · closed, it moves while the AI thinks, a dot says there is an answer, and opening it takes the dot away', async () => {
  await inFocus({ review: 'chat-thinking' }, async (browser, fake) => {
    await press(browser, TALK);
    await ask(browser, '¿Se nota que Nora finge?');
    await seen(browser, ({ card }) => card?.words.includes('Leyendo:'), 'the AI reading');
    await escape(browser);
    const working = await seen(browser, ({ mark }) => mark?.name === 'Claude está pensando', 'the mark at work');
    assert.deepEqual([working.mark.drawn, working.mark.dot], ['ia', false]);
    await typeAtEnd(browser, 0, ' La linterna se apagó.');
    fake.finish();
    await seen(browser, ({ mark }) => mark?.dot && mark.name === 'Claude ha respondido. Abrir', 'the dot');
    await press(browser, TALK);
    await seen(browser, ({ card }) => card?.words.includes('La campana marca la salida.'), 'the answer');
    await escape(browser);
    const calm = await seen(browser, ({ mark }) => mark !== null, 'the mark');
    assert.deepEqual([calm.mark.name, calm.mark.dot], ['Hablar con Claude', false]);
  });
});

test('focus-assistant-5 · Escape closes the card first and focus mode after, and the panel button takes her there', async () => {
  await inFocus({ review: 'chat' }, async (browser) => {
    await press(browser, TALK);
    await ask(browser, '¿Se nota que Nora finge?');
    await seen(browser, ({ card }) => card?.words.includes('La campana marca la salida.'), 'the answer');
    await escape(browser);
    await seen(browser, ({ card, mark }) => card === null && mark !== null, 'still in focus mode');
    await escape(browser);
    await eventually(() => page(browser, 'find', 'Modo foco'), (found) => found.length > 0);
    assert.equal(await browser.execute((at) => document.querySelector(at), FOCUS), null);
    await enterFocus(browser);
    await press(browser, TALK);
    await clickIn(browser, 'Abrir en el panel, fuera del modo foco');
    await waitForText(browser, '¿Se nota que Nora finge?', 'panel');
    await waitForText(browser, 'La campana marca la salida.', 'panel');
  });
});

test('focus-assistant-6 · in a narrow window the card goes to the foot and the line she writes stays in sight above it', async () => {
  await inFocus({ review: 'chat' }, async (browser) => {
    await browser.setWindowRect(null, null, 1000, 560);
    await page(browser, 'caret', -1, 'end');
    await press(browser, TALK);
    const { card } = await seen(browser, ({ card }) => card !== null, 'the card');
    assert.ok(card.at.bottom > (await browser.execute(() => window.innerHeight)) - 20, 'the card is at the foot');
    // The text gives way once the card has its height, one frame after it is there.
    const line = () => browser.execute(() => document.querySelector('.vv-prose').lastElementChild.getBoundingClientRect().bottom);
    await eventually(line, (bottom) => bottom <= card.at.top, { message: `the last line above the card (${card.at.top})` });
  });
});

test('focus-assistant-7 (E76) · with no AI the mark is an outline that says so and offers to connect one', async () => {
  await inFocus({ state: 'signedOut' }, async (browser, fake) => {
    const { mark } = await seen(browser, ({ mark }) => mark?.name === 'Sin IA', 'the mark with no AI');
    assert.equal(mark.drawn, 'sin');
    await press(browser, TALK);
    const { offer, card, foot } = await seen(browser, ({ offer }) => offer !== null, 'the way to connect one');
    assert.deepEqual([offer, card, foot], ['Escribes sin IA. Conectar', null, 'esc para volver']);
    assert.equal(fake.saw('pid'), false, 'no model ran');
  });
});

test('focus-assistant-9 · Escape on an open menu closes the menu, and neither the card nor focus mode', async () => {
  await inFocus({ review: 'chat' }, async (browser) => {
    await page(browser, 'caret', -1, 'end');
    await browser.keys('Enter');
    await page(browser, 'insert', '/');
    const menu = () => browser.execute(() => Boolean(document.querySelector('.slash-menu')?.checkVisibility()));
    await eventually(menu, Boolean, { message: 'the menu that inserts' });
    await browser.keys(['Escape']);
    await eventually(menu, (open) => !open, { message: 'the menu closed' });
    assert.notEqual((await assistant(browser)).mark, null, 'still in focus mode');
    await press(browser, TALK);
    await seen(browser, ({ card }) => card !== null, 'the card');
    await clickIn(browser, 'Claude');
    const models = () => browser.execute((at) => document.querySelector(`${at} ki-menu`).open, FOCUS);
    await eventually(models, Boolean, { message: 'the menu of the model' });
    await eventually(() => browser.execute(() => Boolean(document.activeElement?.closest('ki-menu'))), Boolean, { message: 'the keys in the menu' });
    await browser.keys(['Escape']);
    await eventually(models, (open) => !open, { message: 'the menu of the model closed' });
    assert.notEqual((await assistant(browser)).card, null, 'the card stays');
  });
});

test('focus-assistant-8 · «Descartar» leaves the text as it is', async () => {
  await inFocus({ review: 'chat-prose' }, async (browser, fake, source) => {
    const before = source();
    await page(browser, 'selectBetween', QUOTE, 0, QUOTE, QUOTE.length);
    await press(browser, TALK);
    await seen(browser, ({ card }) => card?.quote === QUOTE, 'the phrase in the card');
    await ask(browser, 'Arréglalo');
    await seen(browser, ({ card }) => card?.words.includes('Descartar'), 'the change');
    await clickIn(browser, 'Descartar');
    await seen(browser, ({ card }) => card?.words.includes('Rechazada'), 'the change set aside');
    assert.equal(source(), before);
    assert.equal((await assistant(browser)).card.words.includes('Aplicar'), false);
  });
});
