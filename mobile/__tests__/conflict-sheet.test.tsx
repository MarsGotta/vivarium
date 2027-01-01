import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { Text } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import type { ConflictView } from '../src/features/phone/sync';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const PATH = 'tidewater/branches/ep1/ch-01/part-1.md';
const mockResolve = jest.fn<Promise<boolean>, unknown[]>();
let mockConflicts: ConflictView[] = [];
let mockChoosing = false;
let mockUnread = false;

jest.mock('../src/features/phone/use-sync', () => ({
  useSync: () => ({ state: { files: 0, snapshots: 0, based: true, conflicts: mockConflicts, left: [], choicesUnread: mockUnread }, sheetOpen: true, closeSheet: jest.fn(), resolve: mockResolve, choosing: mockChoosing }),
}));
jest.mock('../src/space/space-context', () => ({
  useSpace: () => ({ reading: { works: [{ id: 'tidewater', title: 'Mareas' }], views: { tidewater: { nodes: [{ id: 'branches/ep1/ch-01/part-1.md', label: 'Parte (I)' }] } } } }),
}));

const { ConflictSheet } = require('../src/features/phone/ConflictSheet') as typeof import('../src/features/phone/ConflictSheet');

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

const buttons = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function');

const press = (tree: renderer.ReactTestRenderer, id: string): Promise<void> => act(async () => buttons(tree, id)[0]?.props.onPress());

describe('the sheet where she chooses', () => {
  beforeEach(() => {
    mockResolve.mockReset().mockResolvedValue(true);
    mockChoosing = false;
    mockUnread = false;
  });

  it('says that what waits for her cannot be read, and that it is all still kept', () => {
    const unread = 'Tus textos siguen guardados en este dispositivo, sin cambios, pero no se puede leer la lista de lo que queda por elegir.';
    mockConflicts = [];
    mockUnread = true;
    const alone = shown();
    expect(texts(alone)).toEqual(expect.arrayContaining(['No se puede leer lo que espera tu decisión', unread]));
    expect(buttons(alone, 'sync-keep-mine')).toHaveLength(0);
    expect(buttons(alone, 'sync-close').length).toBeGreaterThan(0);
    // One list reads and the other does not: what reads is chosen, and the rest is said.
    mockConflicts = [{ path: PATH, binary: false, hunks: [{ base: 'A.\n', mac: 'B.\n', phone: 'C.\n' }], hasMac: true, stamp: 's4' }];
    expect(texts(shown())).toEqual(expect.arrayContaining(['Dos versiones de «Parte (I)»', unread]));
  });

  it('shows a note both changed with both versions, and her choice settles that note', async () => {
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
    await press(tree, 'sync-keep-mac');
    expect(mockResolve).toHaveBeenCalledWith(PATH, 'mac', 's1', 'n1');
  });

  it('still settles a text as a text', async () => {
    mockConflicts = [{ path: PATH, binary: false, hunks: [{ base: 'A.\n', mac: 'B.\n', phone: 'C.\n' }], hasMac: true, stamp: 's2' }];
    const tree = shown();
    expect(texts(tree)).toEqual(expect.arrayContaining(['Dos versiones de «Parte (I)»', 'C.', 'B.']));
    await press(tree, 'sync-keep-mine');
    expect(mockResolve).toHaveBeenCalledWith(PATH, 'mine', 's2', null);
  });

  it('says that her choice waits for the sync that runs, and takes no other meanwhile', () => {
    mockConflicts = [{ path: PATH, binary: false, hunks: [{ base: 'A.\n', mac: 'B.\n', phone: 'C.\n' }], hasMac: true, stamp: 's3' }];
    const waits = 'Se están pasando cambios. Lo que has elegido se hará al terminar.';
    const before = shown();
    expect(texts(before)).not.toContain(waits);
    mockChoosing = true;
    const tree = shown();
    expect(texts(tree)).toContain(waits);
    for (const id of ['sync-keep-mine', 'sync-keep-mac']) expect(buttons(tree, id)[0]?.props.disabled).toBe(true);
    expect(buttons(tree, 'sync-close')[0]?.props.disabled).toBeFalsy();
  });

  it('says so when the text changed since she was shown it, and settles only what she sees then', async () => {
    jest.useFakeTimers();
    const text = (phone: string, stamp: string): ConflictView[] => [{ path: PATH, binary: false, hunks: [{ base: 'A.\n', mac: 'B.\n', phone }], hasMac: true, stamp }];
    const said = 'El texto ha cambiado mientras elegías. Mira las dos versiones otra vez.';
    mockConflicts = text('C.\n', 'old');
    // The engine refuses the old stamp, and the state is read again: another passage is what waits now.
    mockResolve.mockImplementationOnce(() => {
      mockConflicts = text('C, y algo más.\n', 'new');
      return Promise.resolve(false);
    });
    const tree = shown();
    expect(texts(tree)).not.toContain(said);
    await press(tree, 'sync-keep-mac');
    expect(texts(tree)).toEqual(expect.arrayContaining([said, 'C, y algo más.', 'B.']));
    act(() => void jest.advanceTimersByTime(1_000));
    await press(tree, 'sync-keep-mac');
    expect(mockResolve).toHaveBeenLastCalledWith(PATH, 'mac', 'new', null);
    expect(texts(tree)).not.toContain(said);
    jest.useRealTimers();
  });
});
