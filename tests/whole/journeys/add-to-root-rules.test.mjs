// The two steps of «Añadir a una raíz» that both apps draw (P21); no window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { additionAs, firstField, keepLabels, learnsSinceLine, namedIn, rootLists } = await import('../../../ui/src/rules/roots/add-to-root.ts');

const roots = ['Nora Vance', 'Iris', 'Theo'].map((name) => ({ id: `${name.split(' ')[0].toLowerCase()}.md`, name, typeId: 'Character', aliases: [] }));
const listed = (options, query = '') => rootLists({ roots, near: [], recent: [], ...options }, query).map(({ key, roots }) => [key, roots.map((root) => root.id)]);

test('the first step lists those near, then the ones used last that are not near; every root with neither, or by what she writes', () => {
  assert.deepEqual(listed({ near: ['iris.md'], recent: ['iris.md', 'nora.md'] }), [['near', ['iris.md']], ['recent', ['nora.md']]]);
  assert.deepEqual(listed({}), [['all', ['nora.md', 'iris.md', 'theo.md']]]);
  assert.deepEqual(listed({ near: ['iris.md'] }, ' the '), [['all', ['theo.md']]]);
});

test('the field and the knower the second step starts on', () => {
  const fields = [{ key: 'Coche', value: 'azul' }, { key: 'Casa', value: null }];
  assert.equal(firstField(fields, 'Coche'), 'Coche');
  assert.equal(firstField(fields, undefined), 'Casa');
  assert.equal(namedIn(roots, 'Theo lo oye'), 'theo.md');
  assert.equal(namedIn(roots, 'alguien lo oye'), 'nora.md');
});

test('what each way is called, what is asked of the engine and since when a secret is learnt', () => {
  assert.match(keepLabels(null, 2).alias.help, /2/);
  assert.equal(keepLabels({ learns: 'Lo descubre', together: null }, 0).learns.label, 'Lo descubre');
  const said = { who: 'iris.md', suspects: true, field: 'Coche' };
  assert.deepEqual(additionAs('learns', said), { kind: 'learns', who: 'iris.md', suspects: true });
  assert.deepEqual(additionAs('field', said), { kind: 'field', key: 'Coche' });
  assert.deepEqual(additionAs('quote', said), { kind: 'quote' });
  assert.equal(learnsSinceLine(null), '');
  assert.match(learnsSinceLine('8 (III)'), /^Desde 8 \(III\)\./);
});
