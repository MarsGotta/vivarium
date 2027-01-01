// gdd:tone-view-1, guide-view-1 — What the Vistas of the Tono and of the guide write around the author's words: an example as the
// text writes it, and what settled inside the line of the card (DocTono, DocGuia).
// The rule is plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { bareExample, settledLine } = await import('../../../ui/src/rules/documents/tone-guide.ts');

test('tone-view-1 · an example is drawn without the marks that wrap the whole of it, and none are added', () => {
  assert.equal(bareExample('Lo había leído dos veces. Eso no lo hacía cierto.'), 'Lo había leído dos veces. Eso no lo hacía cierto.');
  assert.equal(bareExample(' «La marea no sabe de promesas.» '), 'La marea no sabe de promesas.');
  // Marks that do not wrap the whole of it are hers.
  assert.equal(bareExample('«Ven», dijo. Y luego: «Ahora».'), '«Ven», dijo. Y luego: «Ahora».');
});

const settled = (text, names = []) => settledLine({ text }, names);

test('guide-view-1 · what settled goes on in lower case after the colon', () => {
  assert.equal(settled('Sin avisos en las últimas partes.'), 'Asentado: sin avisos en las últimas partes');
  assert.equal(settled('Ahora lo mira la Cronología'), 'Asentado: ahora lo mira la Cronología');
  assert.equal(settled('Élite de la frase corta'), 'Asentado: élite de la frase corta');
  assert.equal(settled(''), 'Asentado');
});

test('guide-view-1 · a name of the work and a word all in capitals keep theirs', () => {
  const names = ['Iris Calloway', 'El faro'];
  assert.equal(settled('Iris ya no lo explica', names), 'Asentado: Iris ya no lo explica');
  assert.equal(settled('El faro se nombra una vez', names), 'Asentado: El faro se nombra una vez');
  assert.equal(settled('El gesto se queda solo', names), 'Asentado: el gesto se queda solo');
  assert.equal(settled('IA fuera del diálogo'), 'Asentado: IA fuera del diálogo');
});

test('guide-view-1 · a name keeps its capital when a sign of punctuation follows it', () => {
  assert.equal(settled('Nora, por fin sin miedo', ['Nora']), 'Asentado: Nora, por fin sin miedo');
  assert.equal(settled('Nora: sin avisos', ['Nora']), 'Asentado: Nora: sin avisos');
  assert.equal(settled('El faro, una sola vez', ['El faro']), 'Asentado: El faro, una sola vez');
  assert.equal(settled('Norah no está', ['Nora']), 'Asentado: norah no está');
});
