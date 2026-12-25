// The blocks Vivarium draws inside a text: seeding them in a file, opening the text that holds them and filling them in.
import { appendFileSync, cpSync, mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { openPart } from './appearance.mjs';
import { showText } from './document-views.mjs';
import { FIXTURES, PART_2 } from './paths.mjs';
import { makeSpace, text } from './space.mjs';
import { eventually, openWork, page } from './ui.mjs';

export const TONE = 'tidewater/tone.md';
export const BARS = '```grafica\ntipo: barras\ntitulo: Palabras por capítulo\ndatos:\n  Uno: 2100\n  Dos: 3400\n  Tres: 1200\n```';
export const HBARS = '```grafica\ntipo: horizontal\ntitulo: Escenas por lugar\ndatos:\n  Puerto: 7\n  Faro: 3\n  Bar: 5\n```';
export const LINES = '```grafica\ntipo: lineas\ntitulo: Minutos de lectura\ndatos:\n  Ene: 21\n  Feb: 29\n  Mar: 38\n```';
export const RING = '```grafica\ntipo: anillo\ntitulo: Quién narra\ndatos:\n  Iris: 12\n  Nora: 8\n  Theo: 4\n```';
export const FIGURE = '```grafica\ntipo: cifra\nvalor: 14 días\ntexto: entre la primera carta y la marea\n```';
export const DIAGRAM = '```mermaid\nflowchart LR\n  A[Carta] --> B[Muelle]\n  B --> C[Faro]\n```';
export const FORM = '```ficha\nQué quiere Iris: saber la verdad\nQué calla:\n```';
export const viewOf = (form, roots = 'personajes') => '```vista\nraices: ' + roots + '\nforma: ' + form + '\n```';

/** A Tidewater space with the fixture roots, a tone of the work and, at the end of the part and of the tone, `blocks`. */
export function drawnSpace({ part = [], tone = [], files = [] } = {}) {
  const space = makeSpace({ gitRepo: false });
  cpSync(path.join(FIXTURES, 'roots'), path.join(space, 'tidewater/roots'), { recursive: true });
  writeFileSync(path.join(space, TONE), `---\ntype: Tone\n---\n\n${['Frases cortas.', ...tone].join('\n\n')}\n`);
  if (part.length > 0) appendFileSync(path.join(space, PART_2), `\n${part.join('\n\n')}\n`);
  for (const [to, content] of files) {
    mkdirSync(path.dirname(path.join(space, to)), { recursive: true });
    writeFileSync(path.join(space, to), content);
  }
  return space;
}

export async function openTone(browser) {
  await openWork(browser);
  await page(browser, 'click', 'Raíces', 'navigator');
  await sleep(200);
  await page(browser, 'click', 'Tono', 'navigator');
  await showText(browser);
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.text?.includes('Frases cortas'), { message: 'Tono open' });
}

export { openPart };

/** Writes `value` in a field of a drawn block, as typing over it does: `selector` names the Kimen field. */
export async function fill(browser, selector, value, index = 0) {
  await eventually(() => browser.execute((selector, index) => Boolean(document.querySelectorAll(selector)[index]?.shadowRoot?.querySelector('input, textarea')), selector, index), Boolean, { message: `the field ${selector} ${index}` });
  await browser.execute((selector, index, value) => {
    const field = document.querySelectorAll(selector)[index].shadowRoot.querySelector('input, textarea');
    field.focus();
    field.value = value;
    field.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true }));
  }, selector, index, value);
  await sleep(150);
}

/** Waits until the file holds what `ok` asks of it, and returns it. */
export const written = (space, file, ok) => eventually(() => text(space, file), ok, { timeout: 12_000, message: `${file} saved` });
