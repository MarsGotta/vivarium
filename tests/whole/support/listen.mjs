import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { PART_2 } from './paths.mjs';
import { makeSpace } from './space.mjs';
import { eventually, openBranch, openWork, page } from './ui.mjs';

export const FIRST = 'El muelle olía a sal y a gasóleo frío de la noche.';
export const SECOND = 'Iris caminaba delante, con las manos hundidas en el chaquetón.';
export const FIFTH = 'Durante un rato solo se oyó el agua contra los pilotes.';
export const LAST = 'Tenía la cara de quien ha decidido algo y todavía no sabe qué.';
export const PLAYER = '[role="region"][aria-label="Lectura en voz alta"]';
export const SETTINGS = '.vivarium/space.json';

export const LISTEN_BODY = `${FIRST} ${SECOND}

—No hace falta que te quedes —dijo Nora.

—Me quedo.

${FIFTH} En el bar silbaban una canción.

Cuando la campana dio las diez, Iris se volvió por fin. ${LAST}
`;

export function makeListenSpace(body = LISTEN_BODY, options) {
  const space = makeSpace(options);
  const part = path.join(space, PART_2);
  const front = readFileSync(part, 'utf8').match(/^---\n[\s\S]*?\n---\n/)[0];
  writeFileSync(part, `${front}
${body}`);
  return space;
}

export function listenApp(space, { appearance, env, sandbox } = {}) {
  return launchApp(space, {
    appearance, sandbox, env: { VIVARIUM_DEBUG_LISTEN: 'fake', VIVARIUM_DEBUG_LISTEN_TRACE: '1', ...env },
  });
}

export function speechTrace(app) {
  const prefix = 'vivarium-listen-test ';
  const lines = app.output.join('').split('\n');
  lines.pop();
  return lines.filter((line) => line.startsWith(prefix))
    .map((line) => JSON.parse(line.slice(prefix.length)));
}

export function waitForSpeech(app, predicate, options) {
  return eventually(() => speechTrace(app).find(predicate), Boolean, { interval: 25, message: 'synthesizer trace', ...options });
}

export async function openListenPart(browser, first = FIRST) {
  await openWork(browser);
  await openBranch(browser, 'Parte (II)');
  // The editor's own text: «shownText» lists a mention's words after the paragraph that holds them once it is underlined.
  await eventually(() => page(browser, 'editor'), (shown) => Boolean(shown.text) && shown.text.includes(first));
}

export async function startListening(browser) {
  await eventually(() => page(browser, 'find', 'Escuchar la parte'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Escuchar la parte');
}

export function highlight(browser) {
  return browser.execute(() => Array.from(document.querySelectorAll('.vv-reading'), (node) => node.textContent).join(''));
}

export function waitForHighlight(browser, expected) {
  return eventually(() => highlight(browser), (text) => text === expected, { interval: 25, message: `highlight of "${expected}"` });
}

export function shortcut(browser, target = '.vv-prose[contenteditable]') {
  return browser.execute((selector) => {
    document.querySelector(selector).dispatchEvent(new KeyboardEvent('keydown', {
      key: 'l', code: 'KeyL', metaKey: true, altKey: true, bubbles: true, cancelable: true,
    }));
  }, target);
}
