// gdd:craft-flat-1, craft-flat-2, craft-crutch-1, craft-crutch-2
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { SETTINGS, languageApp, languageSpace, openPart } from '../support/language.mjs';
import { choosePart, openMetrics } from '../support/metrics.mjs';
import { pressReview, waitForResult } from '../support/norm.mjs';
import { editInput } from '../support/roots.mjs';
import { git } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';

// E72, MetricasOficio.dc.html: the pace is told paragraph by paragraph; a level stretch is six or more paragraphs within
// three words of each other. It replaces the flat stretches of sentences the page listed before.
const VARIED = 'Corre. La marea subió muy deprisa sobre el muelle viejo y nadie lo vio llegar. Sí.';
const LONG = 'La marea subió muy deprisa sobre el muelle viejo del puerto y nadie en todo el pueblo lo vio llegar aquella tarde de invierno.';
const FLAT = ['Iris cruzó la puerta.', 'Nora cerró la ventana.', 'Theo guardó las cartas.', 'Mara abrió el cajón.',
  'Iris miró el cordel.', 'Nora dejó la lámpara.', 'Theo subió la escalera.', 'Mara bajó al puerto.'].join('\n\n');

const writing = (browser, selector) => browser.execute((selector) => document.querySelector(`vv-metrics-writing ${selector}`)?.innerText.replace(/\s+/g, ' ').trim() ?? null, selector);

test('craft-flat-1 · E72 · eight paragraphs of the same pace are said to be level, and «Ir al párrafo» opens the part there', async (t) => {
  const space = languageSpace(t, `${LONG}\n\n${FLAT}\n\n${LONG}\n`);
  const { browser } = await languageApp(t, space);
  await openWork(browser);
  await openMetrics(browser, true);
  await choosePart(browser, '(II)');
  await eventually(() => writing(browser, '.note p'), (note) => note?.startsWith('Los párrafos 2 a 9 miden casi lo mismo.'), { message: 'the level stretch' });
  await page(browser, 'click', 'Ir al párrafo');
  // The caret's own text node can be a piece of the paragraph (a mention or a spelling mark splits it once they are drawn), so the
  // paragraph that holds the caret is what is read.
  await eventually(() => browser.execute(() => {
    const node = getSelection()?.anchorNode;
    const element = node?.nodeType === Node.TEXT_NODE ? node.parentElement : node;
    return element?.closest('p')?.textContent ?? '';
  }), (text) => text.startsWith('Iris cruzó la puerta.'), { message: 'the caret in the first level paragraph' });
});

test('craft-flat-2 · E72 · a part that changes pace says there is no stretch that sounds the same', async (t) => {
  const space = languageSpace(t, `${VARIED}\n\n${LONG}\n`);
  const { browser } = await languageApp(t, space);
  await openWork(browser);
  await openMetrics(browser, true);
  await choosePart(browser, '(II)');
  await eventually(() => writing(browser, '.note'), (note) => note === 'Cambia de paso a menudo. No hay ningún tramo que suene igual.', { message: 'the varied pace' });
});

test('craft-crutch-1 · the author adds and removes the words to watch, kept in the space settings in a version', async (t) => {
  const space = languageSpace(t, `${VARIED}\n`);
  const { browser } = await languageApp(t, space, { env: { VIVARIUM_DEBUG_VERSION_PAUSE_MS: '100' } });
  await openWork(browser);
  await openMetrics(browser, true);
  const card = () => eventually(() => browser.execute(() => {
    const card = document.querySelector('vv-metrics-writing .crutch');
    const title = card?.querySelector('h2');
    // The eyebrow is drawn in capitals by the style; the words are what is written.
    return title ? card.innerText.replace(/\s+/g, ' ').trim().replace(title.innerText.trim(), title.textContent.trim()) : null;
  }), Boolean, { message: 'the words she watches' });
  assert.equal(await card(), 'Tus muletillas Cambiar Aún no has elegido ninguna. Las eliges tú. Se cuentan en cada parte y en Revisar.');
  await page(browser, 'click', 'Cambiar');
  for (const word of ['todavía', 'de repente']) {
    await editInput(browser, 'ki-input[name="crutch"]', word);
    await page(browser, 'click', 'Añadir');
    await eventually(() => page(browser, 'find', `Quitar ${word}`), (hits) => hits.length > 0);
  }
  await page(browser, 'click', 'Listo');
  assert.match(await card(), /«todavía», «de repente»/);
  await eventually(() => JSON.parse(readFileSync(path.join(space, SETTINGS), 'utf8')).craft?.crutchWords, (words) => words?.length === 2);
  assert.deepEqual(JSON.parse(readFileSync(path.join(space, SETTINGS), 'utf8')).craft.crutchWords, ['todavía', 'de repente']);
  await eventually(() => git(space, 'show', `HEAD:${SETTINGS}`), (saved) => saved.includes('crutchWords'));
  await page(browser, 'click', 'Cambiar');
  await page(browser, 'click', 'Quitar todavía');
  await eventually(() => JSON.parse(readFileSync(path.join(space, SETTINGS), 'utf8')).craft.crutchWords, (words) => words.length === 1);
  assert.deepEqual(JSON.parse(readFileSync(path.join(space, SETTINGS), 'utf8')).craft.crutchWords, ['de repente']);
});

test('craft-crutch-2 · watched words are counted whole, ignoring accents and capitals, in the part row and in «Revisar»', async (t) => {
  const space = languageSpace(t, 'Todavía no. Todavia sí, y de repente se fue. De Repente volvió. Se miraron y mirarse fue todo.\n',
    { extra: [['.vivarium/space.json', JSON.stringify({ craft: { crutchWords: ['todavía', 'de repente', 'mirar'] } })]] });
  const { browser } = await languageApp(t, space);
  await openPart(browser, 'Todavía no');
  await pressReview(browser);
  await waitForResult(browser);
  const checked = await eventually(() => browser.execute(() => document.querySelector('vv-craft-card')?.innerText.replace(/\s+/g, ' ')), Boolean);
  // R75 of the design review (PropComprobar): one line under the rhythm, «Diálogo … · lo que más repites: …».
  assert.match(checked, /lo que más repites: «todavía» ×2, «de repente» ×2/);
  assert.doesNotMatch(checked, /«mirar»/);
  await page(browser, 'click', 'Ver en Métricas');
  await choosePart(browser, '(II)');
  // E72: the watched words are chips on «La escritura».
  await eventually(() => writing(browser, '.chips'), (text) => text?.includes('«todavía» · 2') && text.includes('«de repente» · 2'), { message: 'the watched words counted' });
});
