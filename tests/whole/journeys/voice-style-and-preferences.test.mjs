// gdd:style-1, style-2, style-3, style-4, prefs-1, prefs-2, prefs-3 — The author's caps and dialect, checked in Comprobar,
// and the preference rules with the proposals a correction makes.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { languageApp, languageSpace, openPart } from '../support/language.mjs';
import { pressReview, waitForResult } from '../support/norm.mjs';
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

/** Sets the value of a Kimen input of a row: what typing then leaving the field does. */
const typeRow = (browser, scope, row, field, value) => browser.execute((scope, row, field, value) => {
  const input = document.querySelectorAll('vv-caps-scope')[scope].querySelectorAll('.cap-row')[row].querySelectorAll('ki-input')[field];
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  input.dispatchEvent(new Event('change', { bubbles: true }));
}, scope, row, field, value);

test('style-1 and style-2 · the caps are written in voice/caps.md, and Comprobar names what the part does against them with quote and place', async (t) => {
  const space = languageSpace(t, PART, { extra: [VOICE_INDEX] });
  const { browser } = await languageApp(t, space);
  await open(browser, 'Topes y dialecto', 'Todas mis obras');
  await page(browser, 'click', 'Añadir un tope', null, 0);
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-caps-scope')[0].querySelectorAll('.cap-row').length), (n) => n === 1, { message: 'the new row' });
  await typeRow(browser, 0, 0, 0, 'gasóleo');
  await eventually(() => read(space, CAPS), (file) => file.includes('## Todas mis obras\n- Prohibido: gasóleo'), { message: 'the caps file' });
  await browser.execute(() => {
    const select = document.querySelectorAll('vv-caps-scope')[1].querySelector('.dialect ki-select');
    select.value = 'neutro';
    select.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await eventually(() => read(space, CAPS), (file) => file.includes('- Dialecto: neutro'), { message: 'the work section' });
  await page(browser, 'click', 'Volver a Tu voz', null);
  await eventually(() => page(browser, 'shownWords', null), (words) => words.includes('Voz actual'), { message: 'back on Tu voz' });
  await browser.execute(() => document.querySelector('vv-voice').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })));
  await openPart(browser, 'gasóleo');
  await pressReview(browser);
  await waitForResult(browser);
  const card = await eventually(() => browser.execute(() => document.querySelector('vv-style-findings')?.innerText.replace(/\s+/g, ' ')), Boolean, { message: 'the findings' });
  assert.match(card, /Usas «gasóleo», que has descartado\. · Párrafo 1 El muelle olía a gasóleo frío\./);
  assert.match(card, /Voseo en el diálogo: «Vos» · Párrafo 2/);
  assert.match(card, /Voseo en el diálogo: «tenés»/);
  assert.match(card, /Sería «tienes»\./);
});

const KEPT = '---\ntype: Style\n---\n\n# Topes\n\nMi nota.\n\n## Todas mis obras\n<!-- una nota mía -->\n- Frase media: 18\n* prohibido :  Gasóleo, brea\n\n## Tidewater\n- Dialecto: rioplatense\n';

test('style-3 · a comment, a line written another way and every row she did not change are kept as they were', async (t) => {
  const space = languageSpace(t, PART, { extra: [VOICE_INDEX, [CAPS, KEPT]] });
  const { browser } = await languageApp(t, space);
  await open(browser, 'Topes y dialecto', 'Todas mis obras');
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-caps-scope')[0].querySelectorAll('.cap-row').length), 2, 'two rows: the two caps it reads, and the comment is no row');
  await typeRow(browser, 0, 0, 0, '20');
  const saved = await eventually(() => read(space, CAPS), (file) => file.includes('- Frase media: 20'), { message: 'the row saved' });
  assert.equal(saved, KEPT.replace('- Frase media: 18', '- Frase media: 20'), 'only the changed line changed; the comment, the other row (as «* prohibido :  Gasóleo, brea») and the work section are byte for byte');
});

const HAND_TYPED = '---\ntype: Style\n---\n\n# Topes\n\n## Todas mis obras\n- Frase media: muchas\n- Dialecto: mexicano\n- Prohibido: brea\n';

test('style-2 · a line typed outside the app that says no cap is told, the others are rows, and it is kept when one of them changes', async (t) => {
  const space = languageSpace(t, PART, { extra: [VOICE_INDEX, [CAPS, HAND_TYPED]] });
  const { browser } = await languageApp(t, space);
  await open(browser, 'Topes y dialecto', 'Todas mis obras');
  const told = await browser.execute(() => document.querySelector('vv-caps-scope .unread')?.innerText);
  assert.match(told, /no se aplican[\s\S]*«Frase media: muchas»[\s\S]*«Dialecto: mexicano»/);
  // The first row is the unread «Frase media», with its words to be corrected; the second is the cap that applies.
  await typeRow(browser, 0, 1, 0, 'gasóleo');
  const saved = await eventually(() => read(space, CAPS), (file) => file.includes('- Prohibido: gasóleo'), { message: 'the row saved' });
  assert.equal(saved, HAND_TYPED.replace('- Prohibido: brea', '- Prohibido: gasóleo'));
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

// Bug review item 13: one save per committed row, and a save that comes back while she types in another row leaves her words alone.
test('style-5 · each committed row is saved once, and a save coming back never wipes what she types in another row', async (t) => {
  const space = languageSpace(t, PART, { extra: [VOICE_INDEX] });
  const { browser } = await languageApp(t, space);
  await open(browser, 'Topes y dialecto', 'Todas mis obras');
  // The calls to the engine go out through `fetch` (its address ends with the command), the one thing a page can watch.
  await browser.execute(() => {
    const send = window.fetch;
    window.__saves = 0;
    window.fetch = function (input, ...rest) {
      if (String(input?.url ?? input).endsWith('/edit_style_caps')) window.__saves += 1;
      return send.call(this, input, ...rest);
    };
  });
  await page(browser, 'click', 'Añadir un tope', null, 0);
  await typeRow(browser, 0, 0, 0, 'gasóleo');
  await eventually(() => read(space, CAPS), (file) => file.includes('- Prohibido: gasóleo'), { message: 'the first row saved' });
  await new Promise((resolve) => setTimeout(resolve, 800));
  assert.equal(await browser.execute(() => window.__saves), 1, 'one save for one committed row');
  // A second row is typed (not left yet) while the first is committed again: what she is typing in the second stays.
  await page(browser, 'click', 'Añadir un tope', null, 0);
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-caps-scope')[0].querySelectorAll('.cap-row').length), (n) => n === 2, { message: 'the second row' });
  await browser.execute(() => {
    const input = document.querySelectorAll('vv-caps-scope')[0].querySelectorAll('.cap-row')[1].querySelectorAll('ki-input')[0];
    input.value = 'brea';
    input.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await typeRow(browser, 0, 0, 0, 'gasoil');
  await eventually(() => read(space, CAPS), (file) => file.includes('- Prohibido: gasoil'), { message: 'the first row changed' });
  await new Promise((resolve) => setTimeout(resolve, 600));
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-caps-scope')[0].querySelectorAll('.cap-row')[1].querySelectorAll('ki-input')[0].value), 'brea', 'her uncommitted words stay');
});
