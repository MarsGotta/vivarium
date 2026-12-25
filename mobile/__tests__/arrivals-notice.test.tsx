// E16 on the phone and the iPad: the notice of what a sync brought, over the real hook and a fake space.
import renderer, { act } from 'react-test-renderer';

const mockLog: string[] = [];
let mockNotices: object[] = [];
let mockArrivals = 0;
let mockWidth = 390;
let mockSegments = ['(shell)', 'escribir'];
let mockParams: { part?: string } = { part: 'branches/a.md' };
const mockPush = jest.fn();
const mockSpace = {
  takeArrived: () => {
    const out = JSON.stringify(mockNotices);
    mockNotices = [];
    return out;
  },
  arrivedPassages: () => JSON.stringify([{ label: null, pieces: [{ kind: 'removed', text: 'antes' }, { kind: 'added', text: 'ahora' }] }]),
  takeBackArrived: (_w: string, id: string) => {
    mockLog.push(`back ${id}`);
    return { tag: 'Done', inner: { json: 'null' } };
  },
};
const node = (id: string, short: string) => ({ id, short, name: null, title: short, level: { noun: 'parte', gender: 'feminine' } });
const mockReading = { views: { w: { nodes: [node('branches/a.md', '8 (II)'), node('branches/b.md', '8 (III)')], documents: [], types: [] } } };
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: mockReading, current: { id: 'w' }, arrivals: mockArrivals }) }));
jest.mock('expo-router', () => ({ router: { push: (...args: unknown[]) => mockPush(...args), navigate: jest.fn() }, useSegments: () => mockSegments, useGlobalSearchParams: () => mockParams }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ default: () => ({ width: mockWidth, height: 844, scale: 3, fontScale: 1 }) }));
jest.mock('../src/screens/Roots', () => ({ openRoot: () => undefined }));
jest.mock('../src/screens/TreePages', () => ({ openTreePage: () => undefined }));
jest.mock('../src/screens/write-parts', () => ({ useKeyboard: () => ({ shown: false, height: 0 }) }));
jest.mock('../src/ui/insets', () => ({ useInsets: () => ({ top: 0, bottom: 34 }) }));
jest.mock('../src/ui/Icon', () => ({ Icon: () => null }));
jest.mock('../src/review/second-reading', () => ({ Passages: () => null }));
jest.mock('../src/ui/kit', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const { Pressable } = require('react-native') as typeof import('react-native');
  return { IconButton: ({ testID, onPress }: { testID: string; onPress: () => void }) => <Pressable testID={testID} onPress={onPress} /> };
});

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { ArrivalNotice } = require('../src/review/arrivals') as typeof import('../src/review/arrivals');
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { noteTyping } = require('../src/lib/typing') as typeof import('../src/lib/typing');

const file = (id: string, change = 'changed') => ({ id, was: null, place: 'branch', name: id, typeId: null, change });
const notice = (...files: object[]) => ({ workId: 'w', at: 1_766_670_000, kept: false, files });

let tree: renderer.ReactTestRenderer;
const all = (testID: string) => tree.root.findAll((one) => one.props.testID === testID && typeof one.type === 'string');
const said = () => JSON.stringify(tree.toJSON());
const press = (testID: string) => act(() => tree.root.findAll((one) => one.props.testID === testID && typeof one.props.onPress === 'function')[0]!.props.onPress());
function sync(...news: object[]) {
  mockNotices = news;
  mockArrivals += 1;
  act(() => tree.update(<ArrivalNotice />));
}

beforeEach(() => {
  jest.useFakeTimers({ now: 1_766_670_100_000 });
  noteTyping(0);
  mockLog.length = 0;
  mockNotices = [];
  mockWidth = 390;
  mockSegments = ['(shell)', 'escribir'];
  mockParams = { part: 'branches/a.md' };
  mockPush.mockClear();
  act(() => { tree = renderer.create(<ArrivalNotice />); });
});
afterEach(() => act(() => tree.unmount()));

it('E16 says how many changed, that they are here already, and each with what happened to it', () => {
  expect(tree.toJSON()).toBeNull();
  sync(notice(file('branches/a.md'), file('branches/b.md', 'new')));
  expect(said()).toContain('2 archivos han cambiado fuera');
  expect(said()).toContain('Aquí ya están al día.');
  expect(said()).toContain('cambiada');
  expect(said()).toContain('nueva');
});

it('E16 a later sync adds to the same notice, and × dismisses it', () => {
  sync(notice(file('branches/a.md')));
  sync(notice(file('branches/b.md')));
  expect(all('arrived-branches/a.md')).not.toHaveLength(0);
  expect(all('arrived-branches/b.md')).not.toHaveLength(0);
  press('arrivals-close');
  expect(tree.toJSON()).toBeNull();
});

it('E16 waits until she stops writing', () => {
  noteTyping();
  sync(notice(file('branches/a.md')));
  act(() => void jest.advanceTimersByTime(2_000));
  noteTyping();
  act(() => void jest.advanceTimersByTime(2_000));
  expect(tree.toJSON()).toBeNull();
  act(() => void jest.advanceTimersByTime(1_100));
  expect(said()).toContain('Esta parte ha cambiado fuera');
});

it('E16 a tap opens the file, and another place closes the iPhone notice', () => {
  sync(notice(file('branches/b.md')));
  press('arrived-branches/b.md');
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/escribir', params: { work: 'w', part: 'branches/b.md' } });
  mockParams = { part: 'branches/b.md' };
  act(() => tree.update(<ArrivalNotice />));
  expect(tree.toJSON()).toBeNull();
});

it('E16 nothing is said of another tree', () => {
  sync({ ...notice(file('branches/a.md')), workId: 'other' });
  expect(tree.toJSON()).toBeNull();
});

it('E16 on the iPad shows what changed, puts it back, and leaves a line when closed without looking', () => {
  mockWidth = 1180;
  sync(notice(file('branches/a.md'), file('branches/b.md')));
  press('arrivals-close');
  expect(said()).toContain('2 cambios de fuera');
  press('arrivals-line');
  press('arrived-branches/b.md');
  expect(all('arrived-changes-branches/b.md')).toHaveLength(1);
  press('arrived-back-branches/b.md');
  expect(mockLog).toEqual(['back branches/b.md']);
  expect(all('arrived-branches/b.md')).toHaveLength(0);
  press('arrivals-close');
  expect(tree.toJSON()).toBeNull();
});
