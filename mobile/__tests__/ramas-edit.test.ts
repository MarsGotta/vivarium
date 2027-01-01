// «Editar» in Ramas: a dragged branch lands among its siblings, whatever the rows of what they hold.
import { dropOf, type BranchRow } from '../src/features/tree/ramas';

const row = (id: string, parentId: string | null): BranchRow => ({ id, parentId, depth: parentId ? 1 : 0, label: id, meta: null, container: !parentId, open: true, strong: false, waits: false, movable: true });
const ROWS = [row('a', null), row('a1', 'a'), row('a2', 'a'), row('b', null), row('b1', 'b'), row('c', null)];
const drop = (id: string, dy: number) => dropOf(ROWS, () => 44, id, dy);

test('E153 · a branch is dragged among its siblings only', () => {
  expect(drop('a', 44 * 3)).toEqual({ kind: 'after', target: 'b' });
  expect(drop('c', -44 * 5)).toEqual({ kind: 'before', target: 'a' });
  expect(drop('a1', 44)).toEqual({ kind: 'after', target: 'a2' });
  expect(drop('a2', 44 * 3)).toBeNull();
  expect(drop('b1', 12)).toBeNull();
});
