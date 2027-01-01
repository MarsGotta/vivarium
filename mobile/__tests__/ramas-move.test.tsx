// «Editar» in Ramas: the tree is read again once after a drag, by the write that moved the branch or, when the engine did not move it, by
// the list itself, which then shows the tree as it is.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import renderer, { act } from 'react-test-renderer';

import type { ReviewedLike } from '../src/space/reviewed';
import { watchWrites } from '../src/space/space-writes';
import type { BranchRow } from '../src/features/tree/ramas';
import { EditRows } from '../src/features/tree/ramas-edit';
import { Handle } from '../src/ui/sortable';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const mockSpace = { moveBranch: jest.fn((_work: string, _branch: string, _action: string): ReviewedLike => ({ tag: 'Done' })) };
const mockRead = jest.fn();
const mockWatched = watchWrites(mockSpace, mockRead);
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockWatched, current: { id: 'tidewater' }, reload: mockRead }) }));

const row = (id: string): BranchRow => ({ id, parentId: null, depth: 0, label: id, meta: null, container: false, open: false, strong: false, waits: false, movable: true });

function drag(): void {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
        <EditRows rows={[row('uno'), row('dos')]} toggle={() => undefined} />
      </KimenThemeProvider>,
    );
  });
  act(() => tree.root.findAllByType(Handle)[0]!.props.drag(44));
  act(() => tree.unmount());
}

beforeEach(() => jest.clearAllMocks());

test('a branch that moved is read by its write alone', () => {
  drag();
  expect(mockSpace.moveBranch).toHaveBeenCalledWith('tidewater', 'uno', JSON.stringify({ kind: 'after', target: 'dos' }));
  expect(mockRead).toHaveBeenCalledTimes(1);
});

test('one the engine did not move is read again all the same', () => {
  mockSpace.moveBranch.mockReturnValueOnce({ tag: 'Stale' });
  drag();
  expect(mockRead).toHaveBeenCalledTimes(1);
  mockSpace.moveBranch.mockImplementationOnce(() => {
    throw new Error('refused');
  });
  drag();
  expect(mockRead).toHaveBeenCalledTimes(2);
});
