// Where the «+» of Ramas puts a new branch, in an invented bread guide.
import { newBranchLabel } from '@ui/rules/phrases';

import { addPlaces } from '../src/features/tree/add-places';

const block = { id: 'bloque', noun: 'bloque', gender: 'masculine' };
const topic = { id: 'tema', noun: 'tema', gender: 'masculine' };
const view = {
  nodes: [
    { id: 'b3', parentId: null, depth: 0, container: true, level: block, label: 'El horno', numberText: '3' },
    { id: 't32', parentId: 'b3', depth: 1, container: false, level: topic, label: 'La corteza', numberText: '3.2' },
  ],
} as unknown as Parameters<typeof addPlaces>[0];

describe('the «+» of Ramas', () => {
  it('E153 · offers one more text beside the one she is writing and one more block, in the work’s words', () => {
    expect(addPlaces(view, 't32').map(newBranchLabel)).toEqual(['Nuevo tema en el bloque 3', 'Nuevo bloque']);
    expect(addPlaces(view, null).map(newBranchLabel)).toEqual(['Nuevo tema en el bloque 3', 'Nuevo bloque']);
  });

  it('offers nothing to branch from in an empty tree', () => {
    expect(addPlaces({ nodes: [] }, null)).toEqual([]);
  });
});
