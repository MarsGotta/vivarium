// gdd:style-3 — the rows of «Topes y dialecto» and the lines of voice/caps.md: round trips of the pure module that turns one into the other.
// It reads the UI's own TypeScript (no framework in it); a line she did not change comes back byte for byte.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { add, change, dialectOf, parseEntries, remove, textOf, withDialect } from '../../../ui/src/rules/voice/caps-lines.ts';

const TEXT = '<!-- una nota mía -->\n- Frase media: 18\n* prohibido :  Gasóleo, brea\n-   Límite:  despacio  =  5\n\n- Rasgo: insomnio = insomnio, no podía dormir\n- Dialecto: Neutral';

test('style-3 · the text of a scope comes back byte for byte when nothing changed, whatever its bullets, spaces and comments', () => {
  assert.equal(textOf(parseEntries(TEXT)), TEXT);
  assert.equal(textOf(parseEntries('')), '');
});

test('style-3 · the rows read every kind, and the dialect is a choice', () => {
  const entries = parseEntries(TEXT);
  assert.deepEqual(entries.filter((entry) => entry.kind !== 'other').map((entry) => [entry.kind, entry.a, entry.b]), [
    ['sentence', '18', ''], ['forbidden', 'Gasóleo, brea', ''], ['limit', 'despacio', '5'], ['trait', 'insomnio', 'insomnio, no podía dormir'], ['dialect', 'Neutral', ''],
  ]);
  assert.equal(dialectOf(entries), 'neutro');
});

test('style-3 · changing a row rewrites only its line; the others keep their bytes', () => {
  const entries = parseEntries(TEXT);
  const next = change(entries, entries[1].id, { a: '20' });
  assert.equal(textOf(next), TEXT.replace('- Frase media: 18', '- Frase media: 20'));
  const limit = entries.find((entry) => entry.kind === 'limit');
  assert.equal(textOf(change(entries, limit.id, { b: '7' })), TEXT.replace('-   Límite:  despacio  =  5', '- Límite: despacio = 7'));
});

test('style-3 · removing a row takes its line and no other; a new row is written once it is complete', () => {
  const entries = parseEntries(TEXT);
  const forbidden = entries.find((entry) => entry.kind === 'forbidden');
  assert.equal(textOf(remove(entries, forbidden.id)), TEXT.replace('* prohibido :  Gasóleo, brea\n', ''));
  const fresh = add(entries, 'forbidden');
  assert.equal(textOf(fresh), TEXT, 'an empty row writes nothing');
  const filled = change(fresh, fresh.at(-1).id, { a: 'de repente' });
  assert.equal(textOf(filled), `${TEXT}\n- Prohibido: de repente`);
  const number = change(add(entries, 'comparisons'), entries.length, { a: 'tres' });
  assert.equal(textOf(number), TEXT, 'a number that is not one writes nothing');
});

test('style-3 · the dialect line is added, rewritten or taken away, and left alone when it is already the choice', () => {
  const entries = parseEntries(TEXT);
  assert.equal(textOf(withDialect(entries, 'neutro')), TEXT, 'the same choice keeps its line as it was');
  assert.equal(textOf(withDialect(entries, 'peninsular')).endsWith('- Dialecto: peninsular'), true);
  assert.equal(textOf(withDialect(entries, '')).includes('Dialecto'), false);
  assert.equal(textOf(withDialect(parseEntries('- Frase media: 18'), 'rioplatense')), '- Frase media: 18\n- Dialecto: rioplatense');
});

test('style-3 · a line she did not touch is written back though it cannot be read, and one inside a comment is no row', () => {
  const text = '<!-- notas\n- Frase media: 3\n-->\n- Comparaciones: muchas\n- Prohibido: brea';
  const entries = parseEntries(text);
  assert.deepEqual(entries.filter((entry) => entry.kind !== 'other').map((entry) => entry.kind), ['comparisons', 'forbidden']);
  assert.equal(textOf(change(entries, entries.at(-1).id, { a: 'gasóleo' })), text.replace('brea', 'gasóleo'));
});
