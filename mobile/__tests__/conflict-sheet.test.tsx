import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { Text } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import type { ConflictView } from '../src/model/sync';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const PATH = 'tidewater/branches/ep1/ch-01/part-1.md';
const mockResolve = jest.fn();
let mockConflicts: ConflictView[] = [];

jest.mock('../src/lib/use-sync', () => ({
  useSync: () => ({ state: { files: 0, snapshots: 0, based: true, conflicts: mockConflicts, left: [] }, sheetOpen: true, closeSheet: jest.fn(), resolve: mockResolve }),
}));
jest.mock('../src/lib/space-context', () => ({
  useSpace: () => ({ reading: { works: [{ id: 'tidewater', title: 'Mareas' }], views: { tidewater: { nodes: [{ id: 'branches/ep1/ch-01/part-1.md', label: 'Parte (I)' }] } } } }),
}));

const { ConflictSheet } = require('../src/screens/ConflictSheet') as typeof import('../src/screens/ConflictSheet');

function shown(): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <ConflictSheet />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  return tree;
}

const texts = (tree: renderer.ReactTestRenderer): string[] =>
  tree.root.findAllByType(Text).map((node) => [node.props.children].flat().join(''));

const press = (tree: renderer.ReactTestRenderer, id: string): void => {
  const target = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0];
  act(() => target?.props.onPress());
};

describe('the sheet where she chooses', () => {
  beforeEach(() => mockResolve.mockClear());

  it('shows a note both changed with both versions, and her choice settles that note', () => {
    mockConflicts = [
      {
        path: PATH,
        binary: false,
        hunks: [],
        hasMac: true,
        stamp: 's1',
        note: { id: 'n1', mine: { rationale: 'Revisar el ritmo.', status: 'resolved' }, mac: null },
      },
    ];
    const tree = shown();
    const all = texts(tree);
    expect(all).toEqual(
      expect.arrayContaining([
        'Dos versiones de una nota de «Parte (I)»',
        'Cambiaste la misma nota aquí y en el Mac. No se ha perdido nada: elige con cuál seguir.',
        'Revisar el ritmo. · Resuelta',
        'Se borró en el Mac.',
        'Si cierras esto, la nota espera aquí hasta que elijas.',
      ]),
    );
    press(tree, 'sync-keep-mac');
    expect(mockResolve).toHaveBeenCalledWith(PATH, 'mac', 's1', 'n1');
  });

  it('still settles a text as a text', () => {
    mockConflicts = [{ path: PATH, binary: false, hunks: [{ base: 'A.\n', mac: 'B.\n', phone: 'C.\n' }], hasMac: true, stamp: 's2' }];
    const tree = shown();
    expect(texts(tree)).toEqual(expect.arrayContaining(['Dos versiones de «Parte (I)»', 'C.', 'B.']));
    press(tree, 'sync-keep-mine');
    expect(mockResolve).toHaveBeenCalledWith(PATH, 'mine', 's2', null);
  });

  it('says so when the text changed since she was shown it, and settles only what she sees then', () => {
    jest.useFakeTimers();
    const text = (phone: string, stamp: string): ConflictView[] => [{ path: PATH, binary: false, hunks: [{ base: 'A.\n', mac: 'B.\n', phone }], hasMac: true, stamp }];
    const said = 'El texto ha cambiado mientras elegías. Mira las dos versiones otra vez.';
    mockConflicts = text('C.\n', 'old');
    // The engine refuses the old stamp, and the state is read again: another passage is what waits now.
    mockResolve.mockImplementationOnce(() => {
      mockConflicts = text('C, y algo más.\n', 'new');
      return false;
    });
    const tree = shown();
    expect(texts(tree)).not.toContain(said);
    press(tree, 'sync-keep-mac');
    expect(texts(tree)).toEqual(expect.arrayContaining([said, 'C, y algo más.', 'B.']));
    act(() => void jest.advanceTimersByTime(1_000));
    mockResolve.mockReturnValueOnce(true);
    press(tree, 'sync-keep-mac');
    expect(mockResolve).toHaveBeenLastCalledWith(PATH, 'mac', 'new', null);
    expect(texts(tree)).not.toContain(said);
    jest.useRealTimers();
  });
});
