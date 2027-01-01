// What the app does as it leaves the screen: everything she has written goes to its files, then into one version, and then to the copy.
import { AppState, type AppStateStatus } from 'react-native';
import renderer, { act } from 'react-test-renderer';

const mockCalls: string[] = [];
const mockGaveUp: string[] = [];
const mockSpace = {
  recordVersion: () => void mockCalls.push('version'),
  catchUpCloud: () => void mockCalls.push('copy'),
  createNotePage: () => (mockCalls.push('note'), JSON.stringify({ entry: { id: 'notebook/notes/faro.md', revision: 'r1' }, title: 'El faro', parts: [] })),
};
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockSpace }) }));
jest.mock('../src/platform/record', () => ({ gaveUp: (what: string) => void mockGaveUp.push(what) }));
jest.mock('expo-file-system', () => require('../jest/files-fake').files);

const { LONGEST_MS, LeavingKeeper, useSaveOnLeaving } = require('../src/space/leaving') as typeof import('../src/space/leaving');
const { noteStore } = require('../src/features/notebook/note-store') as typeof import('../src/features/notebook/note-store');
const { HeldNotesWriter } = require('../src/features/notebook/notes/use-notes') as typeof import('../src/features/notebook/notes/use-notes');

/** A place that holds words of hers, which says when it saves them. */
function Writing({ save }: { save: () => unknown }) {
  useSaveOnLeaving(save);
  return null;
}

let hears: ((state: AppStateStatus) => void)[] = [];
const settle = () => act(async () => { for (let i = 0; i < 10; i += 1) await Promise.resolve(); });
async function app(...states: AppStateStatus[]) {
  for (const state of states) act(() => hears.forEach((hear) => hear(state)));
  await settle();
}
function draw(...saves: (() => unknown)[]): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(<>{saves.map((save, at) => <Writing key={at} save={save} />)}<LeavingKeeper /></>)));
  return tree;
}

beforeEach(() => {
  jest.useFakeTimers();
  mockCalls.length = 0;
  mockGaveUp.length = 0;
  hears = [];
  jest.spyOn(AppState, 'addEventListener').mockImplementation((_event, hear) => {
    hears.push(hear as (state: AppStateStatus) => void);
    return { remove: () => void (hears = hears.filter((one) => one !== hear)) } as never;
  });
});
afterEach(() => jest.useRealTimers());

it('waits for the last save, then records one version and sends it, once each time the app leaves', async () => {
  let answered = () => undefined as void;
  draw(
    () => mockCalls.push('root'),
    () => new Promise<void>((done) => (answered = () => (mockCalls.push('part'), done()))),
  );
  await app('inactive', 'background');
  expect(mockCalls).toEqual(['root']);
  answered();
  await settle();
  expect(mockCalls).toEqual(['root', 'part', 'version', 'copy']);
  await app('active');
  expect(mockCalls).toHaveLength(4);
  await app('background');
  answered();
  await settle();
  expect(mockCalls.slice(4)).toEqual(['root', 'part', 'version', 'copy']);
});

it('records what the files have when a save fails, or says nothing in the time there is', async () => {
  draw(
    () => { throw new Error('no page'); },
    () => new Promise(() => undefined),
    () => mockCalls.push('root'),
  );
  await app('background');
  expect(mockCalls).toEqual(['root']);
  expect(mockGaveUp).toEqual(['leaving-save']);
  act(() => jest.advanceTimersByTime(LONGEST_MS));
  await settle();
  expect(mockCalls).toEqual(['root', 'version', 'copy']);
});

it('asks nothing of a place she is no longer in', async () => {
  draw(() => mockCalls.push('root')).unmount();
  draw();
  await app('background');
  expect(mockCalls).toEqual(['version', 'copy']);
});

it('writes a note in its file before the version, whichever screen she is on', async () => {
  act(() => void renderer.create(<><HeldNotesWriter /><LeavingKeeper /></>));
  noteStore.titled('mareas', noteStore.begin('mareas'), 'El faro');
  await app('inactive');
  expect(mockCalls).toEqual(['note', 'version', 'copy']);
  noteStore.reset();
});
