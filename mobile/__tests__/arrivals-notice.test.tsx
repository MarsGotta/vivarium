// E16 on the phone and the iPad: the notice of what a sync brought, over the real hook and a fake space.
import renderer, { act } from 'react-test-renderer';

import type { Part } from '../src/space/part';

const mockLog: string[] = [];
let mockNotices: object[] = [];
/** Where the syncs and the copy took each thing, as the engine tells it. */
let mockMoves: [from: string, to: string][] = [];
let mockArrivals = 0;
let mockWidth = 390;
let mockSegments = ['(shell)', 'escribir'];
let mockParams: { part?: string } = { part: 'branches/a.md' };
/** The part the editor holds. */
let mockPlace: object | null = null;
const mockPush = jest.fn();
const mockSpace = {
  linkedSpace: () => 'the-mac',
  openPlace: () => mockPlace && JSON.stringify(mockPlace),
  takeArrived: () => {
    const out = JSON.stringify(mockNotices);
    mockNotices = [];
    return out;
  },
  takeMoved: () => JSON.stringify(mockMoves.splice(0)),
  arrivedPassages: () => JSON.stringify([{ label: null, pieces: [{ kind: 'removed', text: 'antes' }, { kind: 'added', text: 'ahora' }] }]),
  takeBackArrived: (_w: string, id: string) => {
    mockLog.push(`back ${id}`);
    return { tag: 'Done', inner: { json: 'null' } };
  },
};
const node = (id: string, short: string) => ({ id, short, code: short, name: null, title: short, level: { noun: 'parte', gender: 'feminine' } });
const mockReading = { views: { w: { nodes: [node('branches/a.md', '8 (II)'), node('branches/b.md', '8 (III)')], documents: [], types: [] } } };
jest.mock('expo-file-system', () => require('../jest/files-fake').files);
jest.mock('../src/platform/record', () => ({ gaveUp: () => undefined }));
jest.mock('../src/features/writing/part-bridge', () => ({ savedFrom: (outcome: unknown) => outcome }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: mockReading, current: { id: 'w' }, arrivals: mockArrivals }) }));
jest.mock('expo-router', () => ({ router: { push: (...args: unknown[]) => mockPush(...args), navigate: jest.fn() }, useSegments: () => mockSegments, useGlobalSearchParams: () => mockParams }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ default: () => ({ width: mockWidth, height: 844, scale: 3, fontScale: 1 }) }));
jest.mock('../src/features/tree/TreePages', () => ({ openTreePage: () => undefined }));
jest.mock('../src/features/writing/write-parts', () => ({ useKeyboard: () => ({ shown: false, height: 0 }) }));
jest.mock('../src/ui/insets', () => ({ useInsets: () => ({ top: 0, bottom: 34 }) }));
jest.mock('../src/ui/Icon', () => ({ Icon: () => null }));
jest.mock('../src/features/review/second-reading', () => ({ Passages: () => null }));
jest.mock('../src/ui/kit', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const { Pressable } = require('react-native') as typeof import('react-native');
  return { IconButton: ({ testID, onPress }: { testID: string; onPress: () => void }) => <Pressable testID={testID} onPress={onPress} /> };
});

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { ArrivalNotice } = require('../src/features/writing/arrivals') as typeof import('../src/features/writing/arrivals');
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { noteTyping } = require('../src/platform/typing') as typeof import('../src/platform/typing');
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { forgetWords, holdWords, wordsOf } = require('../src/space/held-words') as typeof import('../src/space/held-words');
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { forgetTexts, heldText, holdText } = require('../src/space/held-root-text') as typeof import('../src/space/held-root-text');
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { PartSession } = require('../src/features/writing/part-session') as typeof import('../src/features/writing/part-session');

const file = (id: string, change = 'changed') => ({ id, was: null, place: 'branch', name: id, typeId: null, change });
const moved = (was: string, id: string, place = 'branch') => ({ ...file(id, 'renamed'), was, place });
const notice = (...files: { was: string | null; id: string; change?: string }[]) => ({ workId: 'w', at: 1_766_670_000, kept: false, files });
/** What she wrote in a part, or in a root, and no file has yet. */
const wrote = (part: string, words: string) => act(() => void holdWords({ space: 'the-mac', work: 'w', part, as: { label: words } as Part, kept: false }));
const waits = () => Object.fromEntries(wordsOf('the-mac').map(({ part, as }) => [part, as.label]));
const inRoot = (work: string, root: string) => ({ space: 'the-mac', work, root });
/** The writing screen, with this part open. */
async function writesIn(part: string) {
  mockPlace = { work: 'w', part };
  const read = { id: part, label: part, gender: 'feminine', status: 'draft', locked: false, blocksJson: '[]', verse: false, words: 0, readingMinutes: 0, revision: '1', modifiedAt: 0 };
  const session = new PartSession({ ...mockSpace, openPart: () => read, partStamp: () => read } as never, { page: () => null, asked: () => ({ work: 'w', part }), go: () => undefined, changed: () => undefined });
  await session.open();
  return session;
}

let tree: renderer.ReactTestRenderer;
const all = (testID: string) => tree.root.findAll((one) => one.props.testID === testID && typeof one.type === 'string');
const said = () => JSON.stringify(tree.toJSON());
const press = (testID: string) => act(() => tree.root.findAll((one) => one.props.testID === testID && typeof one.props.onPress === 'function')[0]!.props.onPress());
/** What a sync tells as moved of what it says is new. */
const movesIn = ({ workId, files }: ReturnType<typeof notice>): [string, string][] =>
  files.flatMap(({ was, id }): [string, string][] => (was === null ? [] : [[`${workId}/${was}`, `${workId}/${id}`]]));
function sync(...news: ReturnType<typeof notice>[]) {
  mockNotices = news;
  mockMoves.push(...news.flatMap(movesIn));
  mockArrivals += 1;
  act(() => tree.update(<ArrivalNotice />));
}

beforeEach(() => {
  jest.useFakeTimers({ now: 1_766_670_100_000 });
  noteTyping(0);
  mockLog.length = 0;
  mockNotices = [];
  mockMoves = [];
  mockWidth = 390;
  mockSegments = ['(shell)', 'escribir'];
  mockParams = { part: 'branches/a.md' };
  mockPlace = null;
  mockPush.mockClear();
  forgetWords('the-mac');
  forgetTexts('the-mac');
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

it('takes what waits on the device for each text to where a sync took it, in any of her works', () => {
  wrote('branches/a.md', 'hers of a');
  wrote('branches/b.md', 'hers of b');
  holdText({ ...inRoot('other', 'roots/nora.md'), revision: '1', base: [], blocks: [], edits: [] });
  // The place of the second is free by the time the first goes there.
  sync(notice({ ...moved('branches/b.md', 'branches/two/b.md'), change: 'changed' }, moved('branches/a.md', 'branches/b.md')), { ...notice(moved('roots/nora.md', 'roots/lena.md', 'root')), workId: 'other' });
  expect(waits()).toEqual({ 'branches/two/b.md': 'hers of b', 'branches/b.md': 'hers of a' });
  expect(heldText(inRoot('other', 'roots/lena.md'))).not.toBeNull();
  expect(heldText(inRoot('other', 'roots/nora.md'))).toBeNull();
});

it('leaves to the editor what waits for the part it holds, and never puts there what waits for the one that comes to its place', () => {
  mockPlace = { work: 'w', part: 'branches/two/a.md' };
  wrote('branches/a.md', 'hers of the part in the editor');
  wrote('branches/b.md', 'hers of b');
  sync(notice(moved('branches/a.md', 'branches/two/a.md'), moved('branches/b.md', 'branches/a.md')));
  expect(waits()).toEqual({ 'branches/a.md': 'hers of the part in the editor', 'branches/b.md': 'hers of b' });
});

it('puts nothing where the part in the editor still is for its session, which goes with it later', async () => {
  const session = await writesIn('branches/a.md');
  wrote('branches/b.md', 'hers of b');
  mockPlace = { work: 'w', part: 'branches/two/a.md' };
  sync(notice(moved('branches/a.md', 'branches/two/a.md'), moved('branches/b.md', 'branches/a.md')));
  await act(() => session.look());
  expect(session.place.current?.part).toBe('branches/two/a.md');
  expect(waits()).toEqual({ 'branches/b.md': 'hers of b' });
});

it('takes nothing from where the session has the part in the editor, which went to another place and came back', async () => {
  await writesIn('branches/a.md');
  wrote('branches/a.md', 'hers of the part in the editor');
  sync(notice(moved('branches/a.md', 'branches/two/a.md'), moved('branches/two/a.md', 'branches/a.md')));
  expect(waits()).toEqual({ 'branches/a.md': 'hers of the part in the editor' });
});

it('takes along what waits for the part in the editor when the engine has let it go, as its session cannot say where it went', async () => {
  await writesIn('branches/a.md');
  wrote('branches/a.md', 'hers of the part in the editor');
  mockPlace = null;
  sync(notice(moved('branches/a.md', 'branches/two/a.md')));
  expect(waits()).toEqual({ 'branches/two/a.md': 'hers of the part in the editor' });
});

it('takes along what waits for a text moved with nothing to tell her of it', () => {
  wrote('branches/a.md', 'hers of a');
  holdText({ ...inRoot('w', 'roots/nora.md'), revision: '1', base: [], blocks: [], edits: [] });
  mockMoves = [['w/branches/a.md', 'w/branches/two/a.md'], ['w/roots/nora.md', 'other/roots/nora.md']];
  sync();
  expect(waits()).toEqual({ 'branches/two/a.md': 'hers of a' });
  expect(heldText(inRoot('other', 'roots/nora.md'))).not.toBeNull();
  expect(tree.toJSON()).toBeNull();
});

it('takes along all that waits in a work whose folder has another name, and leaves the editor its own', async () => {
  await writesIn('branches/a.md');
  wrote('branches/a.md', 'hers of the part in the editor');
  wrote('branches/b.md', 'hers of b');
  holdText({ ...inRoot('w', 'roots/nora.md'), revision: '1', base: [], blocks: [], edits: [] });
  mockPlace = { work: 'obra', part: 'branches/a.md' };
  mockMoves = [['w', 'obra']];
  sync();
  expect(wordsOf('the-mac').map(({ work, part }) => `${work}/${part}`).sort()).toEqual(['obra/branches/b.md', 'w/branches/a.md']);
  expect(heldText(inRoot('obra', 'roots/nora.md'))).not.toBeNull();
});
