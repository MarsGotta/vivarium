// What the chat knows of the screen, when a question asks to be taken somewhere, where a quote is in the editor and
// what a link of an answer names. Plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { screenOf } = await import('../../../ui/src/rules/shell/screen.ts');
const { asksToGo } = await import('../../../ui/src/rules/shell/ask-to-go.ts');
const { findQuote } = await import('../../../ui/src/rules/writing/find-quote.ts');
const { citationsOf, firstWords, linkedPlace } = await import('../../../ui/src/rules/team/chat-places.ts');

const PART = 'branches/ep3/part-2.md';
const nowhere = { page: null, view: null, notebook: false, root: null, newRoot: false, branch: PART, document: null };
/** What the engine accepts as the name of a screen. */
const PLAIN = /^[a-z-]{1,24}$/;

test('screen · the part in the editor goes with its id, her selection and where she is', () => {
  const words = { selected: '  Nora  mira\nel muelle ', near: 'La campana suena dos veces.' };
  assert.deepEqual(screenOf(nowhere, words, false), { view: 'editor', open: PART, selected: 'Nora mira el muelle', near: 'La campana suena dos veces.' });
});

test('screen · a quoted fragment is not sent again as a selection, and long words are cut', () => {
  const long = 'ñ'.repeat(900);
  const screen = screenOf(nowhere, { selected: long, near: long }, false);
  assert.equal(screen.selected.length, 400);
  assert.equal(screen.near.length, 160);
  assert.equal(screenOf(nowhere, { selected: long, near: null }, true).selected, null);
});

test('screen · every place has a plain word, and only the editor sends her words', () => {
  const words = { selected: 'Iris', near: 'Theo llega.' };
  const places = [
    ['mapa', null, { view: 'map' }],
    ['cronologia', null, { view: 'timeline' }],
    ['canon', null, { view: 'canon' }],
    ['quien-sabe', null, { view: 'knowledge' }],
    ['calendario', null, { view: 'calendar' }],
    ['metricas', null, { view: 'metrics-roots' }],
    ['metricas-de-escritura', null, { view: 'metrics-craft' }],
    ['voz', null, { page: 'voice' }],
    ['preferencias', null, { page: 'preferences' }],
    ['topes', null, { page: 'caps' }],
    ['guia-de-practica', null, { page: 'practice' }],
    ['cuaderno', null, { notebook: true }],
    ['raiz', 'roots/nora.md', { root: 'roots/nora.md' }],
    ['raiz', null, { newRoot: true }],
    ['obra', null, { branch: null }],
  ];
  for (const [view, open, change] of places) {
    const screen = screenOf({ ...nowhere, ...change }, words, false);
    assert.deepEqual(screen, { view, open, selected: null, near: null }, view);
    assert.match(screen.view, PLAIN);
  }
  for (const [document, view] of [['zeed', 'semilla'], ['tone', 'tono'], ['outline', 'escaleta'], ['whereWeAre', 'donde-estamos']]) {
    const screen = screenOf({ ...nowhere, branch: 'outline.md', document }, words, false);
    assert.deepEqual([screen.view, screen.open, screen.near], [view, 'outline.md', 'Theo llega.']);
  }
});

test('asking · imperatives and requests to the app ask to be taken there', () => {
  const asks = [
    'Ábreme la parte en la que suena la campana',
    'abre la escaleta',
    'Vale, abre la raíz de Nora.',
    'Llévame a donde Iris encuentra la carta',
    'llevame al faro',
    'Ve a la parte 2',
    'Vamos a la escaleta',
    'vamos a Semilla',
    'Enséñame la frase de Theo',
    'Muéstrame a Nora',
    'Déjame ver la escaleta',
    '¿Puedes abrir la parte anterior?',
    '¿Me puedes enseñar la escaleta?',
    '¿Me llevas a la escena del muelle?',
    'Busca la campana y llévame allí',
    'Sí, ábrela',
    'MUÉSTRAMELO',
  ];
  for (const question of asks) assert.equal(asksToGo(question), true, question);
});

test('asking · a question about the story, or about writing, asks for nothing', () => {
  const others = [
    '¿qué abre la puerta en esta parte?',
    '¿Abre bien esta parte?',
    'Abre con fuerza o con calma, ¿qué prefieres?',
    'Abre el capítulo con una imagen más fuerte',
    'Vale, abre la escena del muelle con la campana.',
    'Nora abre la carta y no dice nada',
    'La frase «ábreme la puerta» suena rara',
    '¿Qué ve al fondo del muelle?',
    'Si abre la puerta, ¿qué pasa?',
    'Vamos a ver si funciona',
    'Vamos a revisar el diálogo',
    'Enséñame a escribir diálogos',
    'Muéstrame cómo sonaría más corto',
    'Déjame ver si lo entiendo: Theo no sabe nada',
    '¿Qué muestra esta escena de Iris?',
    '¿Dónde está la campana?',
    '',
  ];
  for (const question of others) assert.equal(asksToGo(question), false, question);
});

test('quote · it is found in the block that says it, without the Markdown and however its lines are wrapped', () => {
  const blocks = ['Capítulo cinco', null, 'La campana suena dos veces antes de la niebla.', 'Iris no contesta.'];
  assert.deepEqual(findQuote(blocks, 'campana suena\n*dos veces*'), { index: 2, start: 3, end: 26 });
  assert.equal(blocks[2].slice(3, 26), 'campana suena dos veces');
  assert.deepEqual(findQuote(blocks, '> Iris no contesta.'), { index: 3, start: 0, end: 17 });
  assert.deepEqual(findQuote(['Ve al faro ya'], 'al [faro](roots/faro.md) ya'), { index: 0, start: 3, end: 13 });
});

test('quote · a quote of several paragraphs is found by its first, and words that are not there are not found', () => {
  const blocks = ['Nora espera.', 'Theo llega.'];
  assert.deepEqual(findQuote(blocks, 'Nora espera.\n\nTheo llega.'), { index: 0, start: 0, end: 12 });
  assert.equal(findQuote(blocks, 'Lena canta.'), null);
  assert.equal(findQuote(blocks, '**'), null);
});

test('places · quotes without a place are told apart, once each, and a long one is cut between words', () => {
  const place = { kind: 'branch', id: PART, label: 'Parte (II)', quote: 'Iris' };
  const { found, missing } = citationsOf([{ quote: 'Iris', place }, { quote: 'Lena', place: null }, { quote: 'Lena', place: null }]);
  assert.equal(found.length, 1);
  assert.deepEqual(missing, ['Lena']);
  assert.equal(firstWords('La campana suena dos veces antes de que la niebla llegue al muelle', 30), 'La campana suena dos veces…');
});

test('places · a link names a place only when it is an id of the work', () => {
  const ids = new Map([['roots/nora.md', 'root'], [PART, 'branch'], ['outline.md', 'document']]);
  assert.deepEqual(linkedPlace('roots/nora.md', ids), { kind: 'root', id: 'roots/nora.md' });
  assert.deepEqual(linkedPlace(`/${PART}#escena`, ids), { kind: 'branch', id: PART });
  assert.deepEqual(linkedPlace('./outline.md', ids), { kind: 'document', id: 'outline.md' });
  for (const href of ['https://example.com/roots/nora.md', '../roots/nora.md', 'roots/theo.md', '', '%']) assert.equal(linkedPlace(href, ids), null, href);
});
