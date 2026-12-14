// gdd:style-1, style-2, style-3, style-4, prefs-1, prefs-2, prefs-3 — The author's caps and dialect, checked in Comprobar,
// and the preference rules with the proposals a correction makes.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { languageApp, languageSpace, openPart } from '../support/language.mjs';
import { pressComprobar, waitForResult } from '../support/norm.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const CAPS = 'voice/caps.md';
const PREFERENCES = 'voice/preferences.md';
const VOICE_INDEX = ['voice/index.md', '---\nokf_version: "0.3"\ntitle: Voz\ntype: Voice\n---\n'];
const PART = 'El muelle olía a gasóleo frío.\n\n—Vos tenés razón, Nora —dijo Iris—. Mirá lo que querés.\n\nNora calló.\n';
const read = (space, file) => readFileSync(path.join(space, file), 'utf8');

const write = (browser, selector, nth, value) => browser.execute((selector, nth, value) => {
  const field = document.querySelectorAll(selector)[nth];
  field.value = value;
  field.dispatchEvent(new Event('input', { bubbles: true }));
}, selector, nth, value);

/** Opens one of the author's pages about her rules from the foot of Tu voz, where they live since S16 of the second design review. */
async function open(browser, row, ready) {
  await waitForLibrary(browser);
  await page(browser, 'click', 'Tu voz', 'library');
  await eventually(() => page(browser, 'shownWords', null), (words) => words.includes('Voz actual'), { message: 'Tu voz' });
  await page(browser, 'click', row, null);
  await eventually(() => page(browser, 'shownWords', null), (words) => words.includes(ready), { message: `the page ${row}` });
}

test('style-1 and style-2 · the caps are written in voice/caps.md, and Comprobar names what the part does against them with quote and place', async (t) => {
  const space = languageSpace(t, PART, { extra: [VOICE_INDEX] });
  const { browser } = await languageApp(t, space);
  await open(browser, 'Topes y dialecto', 'Todas mis obras');
  await write(browser, 'vv-caps textarea', 0, '- Prohibido: gasóleo');
  await page(browser, 'click', 'Guardar', null, 0);
  await eventually(() => read(space, CAPS), (file) => file.includes('## Todas mis obras\n- Prohibido: gasóleo'), { message: 'the caps file' });
  await write(browser, 'vv-caps textarea', 1, '- Dialecto: neutro');
  await page(browser, 'click', 'Guardar', null, 1);
  await eventually(() => read(space, CAPS), (file) => file.includes('- Dialecto: neutro'), { message: 'the work section' });
  await page(browser, 'click', 'Volver a Tu voz', null);
  await eventually(() => page(browser, 'shownWords', null), (words) => words.includes('Voz actual'), { message: 'back on Tu voz' });
  await browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  await openPart(browser, 'gasóleo');
  await pressComprobar(browser);
  await waitForResult(browser);
  const card = await eventually(() => browser.execute(() => document.querySelector('vv-style-findings')?.innerText.replace(/\s+/g, ' ')), Boolean, { message: 'the findings' });
  assert.match(card, /Usas «gasóleo», que has descartado\. · Párrafo 1 El muelle olía a gasóleo frío\./);
  assert.match(card, /Voseo en el diálogo: «Vos» · Párrafo 2/);
  assert.match(card, /Voseo en el diálogo: «tenés»/);
  assert.match(card, /Sería «tienes»\./);
});

test('style-3 · a line that is not a cap is refused with its words and the file stays as it was', async (t) => {
  const space = languageSpace(t, PART, { extra: [VOICE_INDEX] });
  const { browser } = await languageApp(t, space);
  await open(browser, 'Topes y dialecto', 'Todas mis obras');
  await write(browser, 'vv-caps textarea', 0, '- Frase larga: 3');
  await page(browser, 'click', 'Guardar', null, 0);
  const said = await eventually(() => page(browser, 'shownWords', null), (words) => words.includes('No se ha guardado. No entiendo la línea «- Frase larga: 3».') || words.some((w) => w.startsWith('No se ha guardado')), { message: 'the refusal' });
  assert.ok(said.some((w) => w.includes('Frase larga')));
  assert.throws(() => read(space, CAPS), /ENOENT/);
});

const PROPOSAL = '---\ntype: Preferences\n---\n\n# Preferencias\n\n## Diálogo críptico que no se entiende\n- Id: p1\n- Estado: propuesta\n- Escena:\n- Antes: «Eso lo sabes»\n- Después: «Ya sabes lo que pasó con Marc»\n- Desde: 2026-12-09\n- Veces: 1\n- Origen: Cierre de la parte 2\n';

test('prefs-1 and prefs-2 · a proposal made from a correction is a rule only when the author accepts it, with the kind of scene they choose', async (t) => {
  const space = languageSpace(t, PART, { extra: [VOICE_INDEX, [PREFERENCES, PROPOSAL]] });
  const { browser } = await languageApp(t, space);
  await open(browser, 'Preferencias', 'Una regla nueva, si la quieres');
  assert.match(read(space, PREFERENCES), /Estado: propuesta/, 'nothing changes until the author decides');
  await write(browser, 'vv-proposal-card input', 0, 'conversación');
  await page(browser, 'click', 'Aceptar', null);
  await eventually(() => read(space, PREFERENCES), (file) => !file.includes('Estado: propuesta') && file.includes('Escena: conversación'), { message: 'the accepted rule' });
  const shown = await eventually(() => page(browser, 'shownWords', null), (words) => words.includes('conversación'), { message: 'the group of the kind' });
  assert.ok(shown.includes('Diálogo críptico que no se entiende'));
});

test('prefs-3 · the author writes a rule by hand and removes it', async (t) => {
  const space = languageSpace(t, PART, { extra: [VOICE_INDEX] });
  const { browser } = await languageApp(t, space);
  await open(browser, 'Preferencias', 'Añadir una regla');
  await page(browser, 'click', 'Añadir una regla', null);
  await write(browser, 'vv-preferences textarea', 0, 'Nada de reproches fuera de lugar');
  await write(browser, 'vv-preferences input', 0, 'intimidad');
  await write(browser, 'vv-preferences textarea', 1, 'Siempre llegas tarde');
  await write(browser, 'vv-preferences textarea', 2, 'Se quedó mirando la puerta');
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-preferences ki-button')].some((b) => b.textContent.trim() === 'Guardar' && !b.hasAttribute('disabled'))), (ready) => ready, { message: 'the form ready to save' });
  await page(browser, 'click', 'Guardar', null);
  await eventually(() => read(space, PREFERENCES), (file) => file.includes('## Nada de reproches fuera de lugar') && file.includes('Escena: intimidad') && file.includes('Después: «Se quedó mirando la puerta»'), { message: 'the rule' });
  await page(browser, 'click', 'Quitar', null);
  await eventually(() => read(space, PREFERENCES), (file) => !file.includes('Nada de reproches'), { message: 'the rule removed' });
});
