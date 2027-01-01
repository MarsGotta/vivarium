// The folded Preparar line both apps draw above a part that is being written (PropEscribir); no window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { preparationLine } = await import('../../../ui/src/rules/documents/preparation.ts');

const context = {
  plan: '- **18 (I)** Nora llega tarde (y lo sabe) a la cena del faro, donde nadie la espera ya.', part_item: null, plan_label: 'Plan',
  roots: ['Nora Vidal', 'Iris', 'Theo'].map((name) => ({ name, typeId: 'person', mentioned: true, planned: false })),
  practice: 'Primer párrafo de la guía.', practice_now: 'Practicar subtexto.',
};
const part = { names: ['18 (I)'], catalogue: undefined, plans: true };

test('the line says the plan, who comes out and what to practise, each cut to its room', () => {
  assert.equal(preparationLine(context, part), 'Nora llega tarde a la cena del faro · Salen Nora Vidal, Iris y 1 más · Practicar practicar subtexto');
});

test('with nothing to say it names what the card holds, the plan only while the work keeps plans', () => {
  const bare = { ...context, plan: null, roots: [], practice: null, practice_now: null };
  assert.equal(preparationLine(bare, part), 'Plan, quién sale y qué practicar');
  assert.equal(preparationLine(undefined, { ...part, plans: false }), 'Quién sale y qué practicar');
});
