// gdd:dictation-settings-1, dictation-settings-2, dictation-settings-3, dictation-settings-4, dictation-settings-5
// Owner decision of 2026-12-11: the dictation language and the «Cambiar» shortcut that AjustesSecciones draws belong to v1.
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { SETTINGS_FILE, openSettings } from '../support/appearance.mjs';
import {
  PILL, WORDS, caretAtEnd, dictationApp, makePartSpace, modelFolder, openPart, pressShortcut, serveModel,
} from '../support/dictation.mjs';
import { goToSection, savedSettings } from '../support/settings.mjs';
import { removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

async function launch(t, { ready = true, words } = {}) {
  const server = await serveModel();
  const model = modelFolder(server.manifest(), { ready });
  const space = makePartSpace();
  const app = await dictationApp(space, model, { env: words ? { VIVARIUM_DEBUG_DICTATION_TEXT: words } : {} });
  t.after(async () => {
    await app.close();
    await server.close();
    model.remove();
    removeSpace(space);
  });
  await waitForLibrary(app.browser);
  return { ...app, space, model };
}

const panel = (browser) => browser.execute(() => document.querySelector('vv-dictation-settings')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
const lastBlock = async (browser) => (await page(browser, 'editor')).blocks.at(-1).text;

async function openDictationSettings(browser) {
  const main = await browser.getWindowHandle();
  await openSettings(browser, 'Apariencia');
  await page(browser, 'click', 'Dictado');
  await eventually(() => panel(browser), (text) => text.includes('Modelo local multilingüe'), { message: 'the Dictado section' });
  return main;
}

async function dictateWithButton(browser) {
  await caretAtEnd(browser);
  await page(browser, 'click', 'Dictar', 'statusBar');
  await eventually(() => page(browser, 'find', PILL), (hits) => hits.length > 0, { message: 'listening' });
  await page(browser, 'click', 'Detener el dictado', 'statusBar');
}

/** Presses keys in the page the way the author does: one keydown on the page. */
function press(browser, { code, ...modifiers }) {
  return browser.execute((init) => document.dispatchEvent(new KeyboardEvent('keydown', { ...init, bubbles: true, cancelable: true })),
    { code, key: code, ...modifiers });
}

async function chooseLanguage(browser, name) {
  await browser.execute(() => document.querySelector('vv-dictation-settings ki-select').shadowRoot.querySelector('[role="combobox"]').click());
  await eventually(() => browser.execute((wanted) => {
    const option = [...document.querySelector('vv-dictation-settings ki-select').shadowRoot.querySelectorAll('[role="option"]')]
      .find((item) => item.textContent.trim() === wanted);
    option?.click();
    return Boolean(option);
  }, name), Boolean, { message: `${name} offered` });
}

test('dictation-settings-1 · without the model the Dictado section says the language, with nothing to choose', async (t) => {
  const { browser } = await launch(t, { ready: false });
  await openDictationSettings(browser);
  await eventually(() => panel(browser), (text) => text.includes('Idioma'), { message: 'the language row' });
  assert.ok((await panel(browser)).includes('Español'));
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-dictation-settings ki-select').length), 0);
});

test('dictation-settings-1 · with the model the language starts in Spanish and the choice is kept in the space settings', async (t) => {
  const { browser, space } = await launch(t);
  const before = snapshot(space);
  await openDictationSettings(browser);
  await eventually(() => panel(browser), (text) => text.includes('Idioma'), { message: 'the language row' });
  assert.equal(await browser.execute(() => document.querySelector('vv-dictation-settings ki-select').value), 'es');
  await chooseLanguage(browser, 'inglés');
  await eventually(() => (existsSync(path.join(space, SETTINGS_FILE)) ? savedSettings(space) : {}), (saved) => saved.dictation?.language === 'en', { message: 'the saved language' });
  assert.deepEqual(savedSettings(space).dictation, { language: 'en', shortcut: 'Alt+Space' });
  const changed = snapshotDiff(before, snapshot(space)).split('\n').filter(Boolean);
  assert.ok(changed.every((line) => line.includes('.vivarium')), changed.join('\n'));
});

test('dictation-settings-2 · Spanish text gets its opening marks and tight punctuation', async (t) => {
  const { browser } = await launch(t, { words: 'qué hora es ? ya voy !' });
  await openPart(browser);
  await dictateWithButton(browser);
  await eventually(() => lastBlock(browser), (text) => text.endsWith(' ¿qué hora es? ¡ya voy!'), { message: 'the normalised words' });
});

test('dictation-settings-3 · a text clearly in another language is written as heard and says so quietly', async (t) => {
  const english = 'I think the letter was not in the box and you have it';
  const { browser } = await launch(t, { words: english });
  await openPart(browser);
  await dictateWithButton(browser);
  await eventually(() => lastBlock(browser), (text) => text.endsWith(` ${english}`), { message: 'the words as heard' });
  await eventually(() => page(browser, 'shownText', 'statusBar'), (shown) => shown.includes('Parece estar en inglés'), { message: 'the quiet notice' });
});

test('dictation-settings-4 · a new shortcut is captured, kept, shown in the bar and read by the key handler', async (t) => {
  const { browser, space } = await launch(t);
  const main = await openDictationSettings(browser);
  await page(browser, 'click', 'Cambiar');
  await eventually(() => panel(browser), (text) => text.includes('Pulsa el nuevo atajo'));
  await press(browser, { code: 'KeyD', altKey: true });
  await eventually(() => panel(browser), (text) => text.includes('Restablecer') && !text.includes('Pulsa el nuevo atajo'));
  assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('vv-dictation-settings .keys .vv-kbd')].map((key) => key.textContent.trim())), ['⌥', 'D']);
  assert.equal(savedSettings(space).dictation.shortcut, 'Alt+KeyD');
  await browser.switchToWindow(main);
  await openPart(browser);
  await eventually(() => page(browser, 'shownText', 'statusBar'), (shown) => shown.includes('⌥ D'), { message: 'the bar shows the new shortcut' });
  await caretAtEnd(browser);
  await pressShortcut(browser);
  assert.equal((await page(browser, 'find', PILL)).length, 0, 'the old shortcut dictates no more');
  await press(browser, { code: 'KeyD', altKey: true });
  await eventually(() => page(browser, 'find', PILL), (hits) => hits.length > 0, { message: 'the new shortcut dictates' });
  await press(browser, { code: 'KeyD', altKey: true });
  await eventually(() => page(browser, 'find', PILL), (hits) => hits.length === 0);
});

test('dictation-settings-5 · a shortcut without a modifier, or one that the app or macOS keeps, is refused with its reason', async (t) => {
  const { browser, space } = await launch(t);
  await openDictationSettings(browser);
  await page(browser, 'click', 'Cambiar');
  for (const [keys, reason] of [
    [{ code: 'Space' }, 'Usa ⌥, ⌃ o ⌘ junto a la tecla.'],
    [{ code: 'Space', metaKey: true }, 'macOS reserva ese atajo. Prueba otro.'],
    [{ code: 'ArrowUp', altKey: true }, 'Vivarium ya usa ese atajo. Prueba otro.'],
  ]) {
    await press(browser, keys);
    await eventually(() => panel(browser), (text) => text.includes(reason), { message: reason });
    assert.ok((await panel(browser)).includes('Pulsa el nuevo atajo'), 'still choosing');
  }
  await press(browser, { code: 'Escape' });
  await eventually(() => panel(browser), (text) => !text.includes('Pulsa el nuevo atajo'));
  assert.ok(!existsSync(path.join(space, SETTINGS_FILE)) || !savedSettings(space).dictation, 'nothing was kept');
});

test('dictation-settings-7 · what she dictates in the text is not written in the window of Ajustes as well', async (t) => {
  const { browser } = await launch(t);
  const main = await openDictationSettings(browser);
  await goToSection(browser, 'Ortografía', 'Ortografía');
  const newWord = () => browser.execute(() => document.querySelector('vv-spelling-settings ki-input').shadowRoot.querySelector('input').value);
  await browser.execute(() => document.querySelector('vv-spelling-settings ki-input').shadowRoot.querySelector('input').focus());
  assert.equal(await newWord(), '');
  await browser.switchToWindow(main);
  await openPart(browser);
  await dictateWithButton(browser);
  await eventually(() => lastBlock(browser), (text) => text.endsWith(` ${WORDS}`), { message: 'the words in the text' });
  await browser.switchToWindow('settings');
  await sleep(300);
  assert.equal(await newWord(), '', 'the field of Ajustes where the caret was');
});
