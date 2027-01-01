// E81 (24 December 2026, ClicDerecho and ClicDerechoEstados): the right button over a text opens one menu with the same five actions
// in the same order, and the menu macOS would open never does.
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { IGNORED, languageApp, languageSpace, openPart } from '../support/language.mjs';
import { marks } from '../support/mentions.mjs';
import { openerEnv, openerRequests } from '../support/opener.mjs';
import { emptyClipboard, clipboard, saveClipboard, seedClipboard } from '../support/pasteboard.mjs';
import { PART_2 } from '../support/paths.mjs';
import { bytes } from '../support/space.mjs';
import { waitForMarks } from '../support/spelling.mjs';
import { DICTIONARY, choose, menuOn, press, pressInCard, readCard, said, textMenu, waitForCard, waitForMenu, waitForNoMenu } from '../support/text-menu.mjs';
import { eventually, openBranch, page } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const BODY = 'Detrás, el farol seguía encendido.\n\nNora cerró la ventana con una alegria que no.\n';
const KNOWN = 'Detrás el farol seguía encendido cerró la ventana con una que no alegría';
const FIVE = (word) => [['Cortar', 'Copiar', 'Pegar'], [word ? `Consultar «${word}»` : 'Consultar'], ['Desactivar la ortografía']];
const dimmed = (groups, ...off) => groups.map((group) => group.map((row) => (off.includes(row) ? `(${row})` : row)));

async function start(t, { body = BODY, env = {}, clip = 'lo copiado' } = {}) {
  const restore = await saveClipboard();
  t.after(restore);
  if (clip === null) emptyClipboard();
  else seedClipboard(clip);
  const logs = mkdtempSync(path.join(tmpdir(), 'vivarium-menu-'));
  t.after(() => rmSync(logs, { recursive: true, force: true }));
  const opened = openerEnv(logs);
  const space = languageSpace(t, body);
  const launch = () => languageApp(t, space, { env: { VIVARIUM_DEBUG_SPELLING: KNOWN, VIVARIUM_DEBUG_DICTIONARY: DICTIONARY, ...opened, ...env } });
  const app = await launch();
  await openPart(app.browser, body.slice(0, 8));
  return { space, browser: app.browser, app, launch, requests: () => openerRequests(opened) };
}

const select = (browser, from, to = from) => page(browser, 'selectBetween', from, 0, to, to.length);
const selectionBar = (browser) => browser.execute(() => document.querySelector('vv-selection-bar')?.checkVisibility() ?? false);

test('text-menu-1 · with nothing selected the five actions are there, in order, and «Consultar» takes the word under the pointer', async (t) => {
  const { browser } = await start(t);
  const menu = await menuOn(browser, 'farol');
  assert.deepEqual(said(menu), dimmed(FIVE('farol'), 'Cortar', 'Copiar'));
  assert.deepEqual(menu.flat().map(({ keys }) => keys), ['⌘X', '⌘C', '⌘V', '⌃⌘D', '⌥⌘;']);
  assert.ok(menu.flat().every(({ active }) => !active), 'nothing is chosen beforehand');
});

test('text-menu-2 · over a selected phrase «Consultar» is dimmed, and the bar of the selection stands aside until the menu closes', async (t) => {
  const { browser } = await start(t);
  await select(browser, 'el farol seguía');
  await eventually(() => selectionBar(browser), Boolean, { message: 'the bar of the selection' });
  assert.deepEqual(said(await menuOn(browser, 'farol')), dimmed(FIVE(null), 'Consultar'));
  assert.equal(await selectionBar(browser), false, 'one menu at a time');
  await press(browser, { key: 'Escape' });
  await waitForNoMenu(browser);
  await eventually(() => selectionBar(browser), Boolean, { message: 'the bar back over the same words' });
  assert.equal(await browser.execute(() => getSelection().toString()), 'el farol seguía');
});

test('text-menu-3 · «Copiar», «Cortar» and «Pegar» act on what is selected and where she pressed', async (t) => {
  const { browser, space } = await start(t);
  await select(browser, 'farol');
  await menuOn(browser, 'farol');
  await choose(browser, 'Copiar');
  await eventually(() => clipboard().plain, (now) => now === 'farol', { message: 'the word in the clipboard' });
  await menuOn(browser, 'farol');
  await choose(browser, 'Cortar');
  await eventually(() => bytes(space, PART_2).toString(), (now) => now.includes('el  seguía'), { message: 'the word cut from the file' });
  // The caret goes where she presses, so the words come back beside «encendido» and not where they were.
  await menuOn(browser, 'encendido');
  await choose(browser, 'Pegar');
  await eventually(() => bytes(space, PART_2).toString(), (now) => /enc?e?n?d?i?d?farol/.test(now), { message: 'the word pasted at the pointer' });
});

test('text-menu-4 · with nothing to paste «Pegar» is dimmed, not gone', async (t) => {
  const { browser } = await start(t, { clip: null });
  await select(browser, 'farol');
  assert.deepEqual(said(await menuOn(browser, 'farol')), dimmed(FIVE('farol'), 'Pegar'));
});

test('text-menu-5 · over a misspelling the guesses come first, and the first one is ready', async (t) => {
  const { browser } = await start(t);
  await waitForMarks(browser, ['alegria']);
  const [own, ...five] = await menuOn(browser, 'alegria');
  assert.deepEqual(said([own])[0], ['alegría', 'Añadir al diccionario propio', 'Ignorar en este árbol']);
  assert.deepEqual(own.map(({ active }) => active), [true, false, false]);
  assert.deepEqual(said(five), dimmed(FIVE('alegria'), 'Cortar', 'Copiar'));
  await press(browser, { key: 'Enter' });
  await waitForMarks(browser, []);
});

test('text-menu-6 · over a root its own actions come first, and asking the AI is dimmed without one', async (t) => {
  const { browser } = await start(t);
  await eventually(() => marks(browser), (items) => items.includes('Nora'));
  const [own, ...five] = await menuOn(browser, 'Nora');
  assert.deepEqual(said([own])[0], ['Abrir la raíz', '(Preguntar a la IA sobre Nora Vance)', 'Esta no es Nora Vance']);
  assert.equal(own[0].keys, '⌘↵');
  assert.deepEqual(said(five), dimmed(FIVE('Nora'), 'Cortar', 'Copiar'));
  await press(browser, { key: 'Enter', metaKey: true });
  await eventually(() => page(browser, 'shownWords', null), (words) => words.join(' ').includes('Nora Vance'), { message: 'the root' });
  await waitForNoMenu(browser);
});

test('text-menu-7 · in a published part nothing can be cut or pasted, and the keyboard passes the dimmed rows by', async (t) => {
  const { browser } = await start(t);
  await openBranch(browser, 'Parte (I)');
  const word = await eventually(() => browser.execute(() => document.querySelector('.tiptap[contenteditable="false"] p')?.textContent.match(/\p{L}{5,}/u)?.[0]), Boolean);
  await select(browser, word);
  assert.deepEqual(said(await menuOn(browser, word)), dimmed(FIVE(word), 'Cortar', 'Pegar'));
  await press(browser, { key: 'ArrowDown' });
  const active = async () => (await textMenu(browser)).flat().find((row) => row.active)?.text;
  await eventually(active, (row) => row === 'Copiar');
  await press(browser, { key: 'ArrowDown' });
  await eventually(active, (row) => row === `Consultar «${word}»`);
});

test('text-menu-8 · «Consultar» opens the Mac\'s dictionary with the selected word, and the whole entry in Diccionario', async (t) => {
  const { browser, requests } = await start(t);
  await select(browser, 'farol');
  await menuOn(browser, 'farol');
  await choose(browser, 'Consultar');
  const card = await waitForCard(browser);
  assert.deepEqual(card.words, ['Diccionario del Mac', 'farol', 'Caja de cristales con una luz dentro que alumbra desde fuera.']);
  assert.deepEqual(card.buttons, [{ text: 'Abrir en Diccionario', off: false }]);
  await pressInCard(browser, 'Abrir en Diccionario');
  await eventually(requests, (lines) => lines.length > 0);
  assert.match(JSON.stringify(requests()), /url.*dict:\/\/farol/);
  await eventually(() => readCard(browser), (card) => card === null, { message: 'the card closed' });
});

test('text-menu-9 · a word the dictionary does not have can be looked for in the web or made a root', async (t) => {
  const { browser, requests } = await start(t);
  await menuOn(browser, 'encendido');
  await choose(browser, 'Consultar');
  const card = await waitForCard(browser);
  assert.deepEqual(card.words, ['No hay nada sobre «encendido»']);
  assert.deepEqual(card.buttons.map(({ text }) => text), ['Buscar en la web', 'Crear una raíz']);
  await pressInCard(browser, 'Buscar en la web');
  await eventually(requests, (lines) => lines.some((line) => /url.*https:\/\/www\.google\.com\/search\?q=encendido/.test(JSON.stringify(line))));
  await menuOn(browser, 'encendido');
  await choose(browser, 'Consultar');
  await waitForCard(browser);
  await pressInCard(browser, 'Crear una raíz');
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-add-to-root input, vv-add-to-root ki-input')].map((field) => field.value)),
    (values) => values.some((value) => value?.toLowerCase() === 'encendido'), { message: 'the new root named after the word' });
});

test('text-menu-13 · a menu asked for while a card\'s word is still on its way to the web stays when it gets there', async (t) => {
  const { browser } = await start(t);
  await menuOn(browser, 'encendido');
  await choose(browser, 'Consultar');
  await waitForCard(browser);
  await slow(browser, 'open_word', 1500);
  await pressInCard(browser, 'Buscar en la web');
  await eventually(() => answersHeld(browser), Boolean, { interval: 20, message: 'the web on its way' });
  await menuOn(browser, 'farol');
  await eventually(() => answersHeld(browser), (held) => held === 0, { message: 'the web there' });
  assert.deepEqual(said(await textMenu(browser)), dimmed(FIVE('farol'), 'Cortar', 'Copiar'));
});

test('text-menu-10 · «Desactivar la ortografía» takes the underlines of this tree away; Revisar still finds them, and it can be undone', async (t) => {
  const { browser, space, app, launch } = await start(t);
  await waitForMarks(browser, ['alegria']);
  const underlined = (now) => now.execute(() => getComputedStyle(document.querySelector('[data-spelling]')).textDecorationLine);
  await menuOn(browser, 'farol');
  await choose(browser, 'Desactivar la ortografía');
  await eventually(() => underlined(browser), (line) => line === 'none', { message: 'the underlines gone' });
  assert.equal(JSON.parse(bytes(space, IGNORED).toString()).underline, false);
  await eventually(() => page(browser, 'shownWords', null), (words) => words.join(' ').includes('Ortografía desactivada'), { message: 'the foot saying it' });
  const again = await menuOn(browser, 'alegria');
  assert.deepEqual(said(again).at(-1), ['Activar la ortografía']);
  assert.equal(again.length, 3, 'no guesses over a word that is not underlined');
  await press(browser, { key: 'Escape' });
  await app.close();

  const { browser: later } = await launch();
  await openPart(later, 'Detrás');
  await waitForMarks(later, ['alegria']);
  await eventually(() => underlined(later), (line) => line === 'none', { message: 'the choice kept' });
  await press(later, { key: ';', code: 'Semicolon', metaKey: true, altKey: true });
  await eventually(() => underlined(later), (line) => line === 'underline', { message: 'the underlines back with the shortcut' });
});

test('text-menu-11 · the keyboard opens it at the caret and looks a word up with ⌃⌘D', async (t) => {
  const { browser } = await start(t);
  await page(browser, 'selectBetween', 'farol', 3, 'farol', 3);
  await press(browser, { key: 'F10', shiftKey: true });
  assert.deepEqual(said(await waitForMenu(browser)), dimmed(FIVE('farol'), 'Cortar', 'Copiar'));
  await press(browser, { key: 'Escape' });
  await waitForNoMenu(browser);
  await press(browser, { key: 'd', code: 'KeyD', metaKey: true, ctrlKey: true });
  assert.equal((await waitForCard(browser)).words[1], 'farol');
  await press(browser, { key: 'Escape' });
  await eventually(() => readCard(browser), (card) => card === null);
  assert.equal(await browser.execute(() => document.activeElement?.classList.contains('ProseMirror')), true, 'the keyboard is back in the text');
});

test('text-menu-12 · the fields have the same menu, and over a button nothing opens, not even the one of macOS', async (t) => {
  const { browser } = await start(t);
  await page(browser, 'click', 'Raíces', 'navigator');
  const field = 'input[type="search"], ki-input, ki-search';
  await eventually(() => browser.execute((field) => document.querySelector(field) !== null, field), Boolean);
  const pressed = await browser.execute((field) => {
    const host = document.querySelector(field);
    const input = host.shadowRoot?.querySelector('input') ?? host;
    input.value = 'farol';
    input.setSelectionRange(0, 8);
    const box = input.getBoundingClientRect();
    const at = { bubbles: true, cancelable: true, composed: true, button: 2, clientX: box.left + 12, clientY: box.top + 6 };
    input.dispatchEvent(new MouseEvent('mousedown', at));
    const asked = new MouseEvent('contextmenu', at);
    input.dispatchEvent(asked);
    return asked.defaultPrevented;
  }, field);
  assert.equal(pressed, true);
  assert.deepEqual(said(await waitForMenu(browser)), FIVE('farol'));
  await press(browser, { key: 'Escape' });
  await waitForNoMenu(browser);
  const refused = await browser.execute(() => {
    const asked = new MouseEvent('contextmenu', { bubbles: true, cancelable: true, composed: true, button: 2 });
    document.querySelector('header button, header ki-button, header ki-icon-button').dispatchEvent(asked);
    return asked.defaultPrevented;
  });
  assert.equal(refused, true, 'the menu of macOS does not open');
  assert.deepEqual(await textMenu(browser), []);
});
