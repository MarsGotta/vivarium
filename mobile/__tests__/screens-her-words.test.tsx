// What she typed stays until she sends or cancels it, and a press settles only what it was shown for.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { TextInput } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { ConflictSheet } from '../src/features/phone/ConflictSheet';
import { Decisions } from '../src/features/notebook/Decisions';
import { Composer } from '../src/features/library/new-tree/new-tree-parts';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import retired from './payloads/retired-tidewater.json';
import book from './payloads/notebook-tidewater.json';
import status from './payloads/space-status.json';
import mockView from './payloads/work-tidewater.json';

interface Conflict {
  readonly path: string;
  readonly note?: { id: string; mine: { rationale: string; status: string }; mac: null };
  readonly binary: boolean;
  readonly hasMac: boolean;
  readonly stamp: string;
  readonly hunks: readonly { base: string; mac: string; phone: string }[];
}
const work = status.works.find((item) => item.id === 'tidewater')!;
const mockSpace = { notebook: () => JSON.stringify(book), retiredEverywhere: () => JSON.stringify(retired), createDecision: () => '{}' };
let mockCurrent: { id: string; title: string } = work;
let mockConflicts: Conflict[] = [];
const mockResolved: [string, string, string, string | null | undefined][] = [];

jest.mock('../src/space/space-context', () => ({
  useSpace: () => ({ space: mockSpace, reading: { works: [mockCurrent], views: { [mockCurrent.id]: mockView } }, current: mockCurrent }),
}));
jest.mock('../src/features/phone/use-sync', () => ({
  useSync: () => {
    const [list, setList] = jest.requireActual<typeof import('react')>('react').useState(mockConflicts);
    const resolve = (path: string, choice: string, stamp: string, noteId?: string | null) => {
      mockResolved.push([path, choice, stamp, noteId]);
      setList((all) => all.filter((item) => item.path !== path || (item.note?.id ?? null) !== (noteId ?? null)));
      return true;
    };
    return { state: { files: 0, snapshots: 0, based: true, conflicts: list, left: [] }, sheetOpen: true, closeSheet: jest.fn(), resolve };
  },
}));
// Decisiones reads the link it was opened with (P16).
jest.mock('expo-router', () => ({ useLocalSearchParams: () => ({}), useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn(), back: jest.fn() } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ __esModule: true, default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }) }));

const wrap = (child: React.ReactElement) => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>{child}</KimenThemeProvider>
  </SafeAreaProvider>
);
const make = (child: React.ReactElement) => {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(wrap(child))));
  act(() => void jest.advanceTimersByTime(10));
  return tree;
};
const press = (tree: renderer.ReactTestRenderer, id: string) => {
  const found = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function' && !node.props.disabled)[0];
  if (found) act(() => found.props.onPress());
};
const field = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && node.type === TextInput)[0]!;
const type = (tree: renderer.ReactTestRenderer, id: string, text: string) => act(() => field(tree, id).props.onChangeText(text));

beforeEach(() => {
  jest.useFakeTimers();
  mockCurrent = work;
  mockResolved.length = 0;
});

test('the words of a decision for one work are not offered in another, and are there on coming back', () => {
  const tree = make(<Decisions />);
  const change = (next: typeof mockCurrent) => {
    mockCurrent = next;
    act(() => tree.update(wrap(<Decisions />)));
    act(() => void jest.advanceTimersByTime(10));
  };
  press(tree, 'new-decision');
  type(tree, 'new-decision-title', 'Solo de esta obra.');
  change({ id: 'otra', title: 'Otra' });
  expect(field(tree, 'new-decision-title').props.value).toBe('');
  change(work);
  expect(field(tree, 'new-decision-title').props.value).toBe('Solo de esta obra.');
});

test('cancelling a decision drops its words', () => {
  const tree = make(<Decisions />);
  press(tree, 'new-decision');
  type(tree, 'new-decision-title', 'Mejor no.');
  press(tree, 'new-decision-cancel');
  press(tree, 'new-decision');
  expect(field(tree, 'new-decision-title').props.value).toBe('');
});

test('what she types while her turn is being sent is kept', async () => {
  let done!: (sent: boolean) => void;
  const tree = make(<Composer onSend={() => new Promise<boolean>((resolve) => (done = resolve))} disabled={false} focusRef={{ current: null }} hold="turn-kept" />);
  type(tree, 'tree-input', 'Primera respuesta.');
  press(tree, 'tree-send');
  type(tree, 'tree-input', 'Primera respuesta. Y algo que no he enviado.');
  await act(async () => done(true));
  expect(field(tree, 'tree-input').props.value).toBe('Primera respuesta. Y algo que no he enviado.');
});

test('a turn that was sent leaves the field', async () => {
  const tree = make(<Composer onSend={() => Promise.resolve(true)} disabled={false} focusRef={{ current: null }} hold="turn-sent" />);
  type(tree, 'tree-input', 'Primera respuesta.');
  await act(async () => press(tree, 'tree-send'));
  expect(field(tree, 'tree-input').props.value).toBe('');
});

const text = (n: number): Conflict => ({ path: `tidewater/p${n}.md`, binary: false, hasMac: true, stamp: `s${n}`, hunks: [{ base: 'a', mac: `la del Mac ${n}`, phone: `la mía ${n}` }] });
const note = (n: number): Conflict => ({ path: text(1).path, binary: false, hasMac: true, stamp: `n${n}`, hunks: [], note: { id: `note-${n}`, mine: { rationale: `Mi nota ${n}.`, status: 'resolved' }, mac: null } });

test.each([
  ['texts', [text(1), text(2)]],
  ['notes of one part', [note(1), note(2)]],
])('a double tap settles only the conflict on screen (%s)', (_, conflicts) => {
  mockConflicts = conflicts;
  const tree = make(<ConflictSheet />);
  press(tree, 'sync-keep-mac');
  press(tree, 'sync-keep-mac');
  press(tree, 'sync-keep-mine');
  expect(mockResolved).toEqual([[conflicts[0]!.path, 'mac', conflicts[0]!.stamp, conflicts[0]!.note?.id ?? null]]);
  act(() => void jest.advanceTimersByTime(1000));
  press(tree, 'sync-keep-mine');
  expect(mockResolved[1]).toEqual([conflicts[1]!.path, 'mine', conflicts[1]!.stamp, conflicts[1]!.note?.id ?? null]);
});
