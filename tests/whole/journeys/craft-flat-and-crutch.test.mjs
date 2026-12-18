// gdd:craft-flat-1, craft-flat-2, craft-crutch-1, craft-crutch-2
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { SETTINGS, languageApp, languageSpace, openPart } from '../support/language.mjs';
import { openMetrics } from '../support/metrics.mjs';
import { pressComprobar, waitForResult } from '../support/norm.mjs';
import { editInput } from '../support/roots.mjs';
import { git } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';

const VARIED = 'Corre. La marea subió muy deprisa sobre el muelle viejo y nadie lo vio llegar. Sí.';
const FLAT = ['Iris cruzó la puerta.', 'Nora cerró la ventana.', 'Theo guardó las cartas.', 'Mara abrió el cajón.',
  'Iris miró el cordel.', 'Nora dejó la lámpara.', 'Theo subió la escalera.', 'Mara bajó al puerto.'].join(' ');

const cards = (browser) => browser.execute(() => [...document.querySelectorAll('vv-metric-cards section')].map((card) => ({
  title: card.querySelector('h2')?.textContent.trim(),
  // The eyebrow is drawn in capitals by the style; the words are what is written.
  text: card.innerText.replace(/\s+/g, ' ').trim().replace(card.querySelector('h2').innerText.trim(), card.querySelector('h2').textContent.trim()),
})));
const row = (browser, label) => browser.execute((label) => [...document.querySelectorAll('main [role=table] [role=row]')]
  .find((entry) => entry.innerText.includes(label))?.innerText.replace(/\s+/g, ' ').trim(), label);

test('craft-flat-1 · eight similar sentences in a row are a flat stretch, named by part and paragraph, and its name opens the part there', async (t) => {
  const space = languageSpace(t, `${VARIED}\n\n${FLAT}\n\n${VARIED}\n`);
  const { browser } = await languageApp(t, space);
  await openWork(browser);
  await openMetrics(browser, true);
  const flat = await eventually(async () => (await cards(browser)).find((card) => card.title === 'Tramos planos'),
    (card) => card && !card.text.includes('Nada destacable'), { message: 'the flat stretch card' });
  assert.equal(flat.text, 'Tramos planos Cap. 5 · Parte (II), párrafos 2 a 2 Ocho frases seguidas de largo parecido. Puede ser a propósito.');
  assert.equal((await page(browser, 'find', 'Un tramo plano en medio')).length, 1, 'the row says where the stretch is');
  await page(browser, 'click', 'Abrir Cap. 5 · Parte (II) en el párrafo 2');
  // The caret's own text node can be a piece of the paragraph (a mention or a spelling mark splits it once they are drawn), so the
  // paragraph that holds the caret is what is read.
  await eventually(() => browser.execute(() => {
    const node = getSelection()?.anchorNode;
    const element = node?.nodeType === Node.TEXT_NODE ? node.parentElement : node;
    return element?.closest('p')?.textContent ?? '';
  }), (text) => text.startsWith('Iris cruzó la puerta.'), { message: 'the caret in the flat paragraph' });
});

test('craft-flat-2 · a part without a flat stretch says «Nada destacable.» and no row notes one', async (t) => {
  const space = languageSpace(t, `${VARIED}\n\n${VARIED}\n`);
  const { browser } = await languageApp(t, space);
  await openWork(browser);
  await openMetrics(browser, true);
  const flat = await eventually(async () => (await cards(browser)).find((card) => card.title === 'Tramos planos'), Boolean);
  assert.equal(flat.text, 'Tramos planos Nada destacable.');
  assert.equal((await page(browser, 'find', 'Un tramo plano en medio')).length, 0);
});

test('craft-crutch-1 · the author adds and removes the words to watch, kept in the space settings in a version', async (t) => {
  const space = languageSpace(t, `${VARIED}\n`);
  const { browser } = await languageApp(t, space, { env: { VIVARIUM_DEBUG_VERSION_PAUSE_MS: '100' } });
  await openWork(browser);
  await openMetrics(browser, true);
  const card = async () => (await eventually(async () => (await cards(browser)).find((entry) => entry.title === 'Tus muletillas'), Boolean)).text;
  assert.equal(await card(), 'Tus muletillas Cambiar Aún no has elegido ninguna. Las eliges tú. Se cuentan en cada parte y en Comprobar.');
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

test('craft-crutch-2 · watched words are counted whole, ignoring accents and capitals, in the part row and in Comprobar', async (t) => {
  const space = languageSpace(t, 'Todavía no. Todavia sí, y de repente se fue. De Repente volvió. Se miraron y mirarse fue todo.\n',
    { extra: [['.vivarium/space.json', JSON.stringify({ craft: { crutchWords: ['todavía', 'de repente', 'mirar'] } })]] });
  const { browser } = await languageApp(t, space);
  await openPart(browser, 'Todavía no');
  await pressComprobar(browser);
  await waitForResult(browser);
  const checked = await eventually(() => browser.execute(() => document.querySelector('vv-craft-card')?.innerText.replace(/\s+/g, ' ')), Boolean);
  // R75 of the design review (PropComprobar): one line under the rhythm, «Diálogo … · lo que más repites: …».
  assert.match(checked, /lo que más repites: «todavía» ×2, «de repente» ×2/);
  assert.doesNotMatch(checked, /«mirar»/);
  await page(browser, 'click', 'Ver más');
  await eventually(() => row(browser, 'Parte (II)'), (text) => text?.includes('«todavía» ×2, «de repente» ×2'), { message: 'the part row counting the watched words' });
});
