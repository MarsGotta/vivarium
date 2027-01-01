// What she chooses on the sheet while a sync runs, which would write over it what it knew before: it is put away once that sync has ended.
import renderer, { act } from 'react-test-renderer';

import { SyncProvider } from '../src/features/phone/sync-context';
import { useSync } from '../src/features/phone/use-sync';
import { NO_SYNC } from '../src/features/phone/sync';

const PATH = 'tidewater/branches/part-1.md';
const mockSettle = jest.fn<string, string[]>();
const mockReload = jest.fn();
const mockSpace = { syncState: () => JSON.stringify({ ...NO_SYNC, based: true }), resolveSyncConflict: mockSettle };

jest.mock('vivarium-bridge', () => ({ syncProgress: () => undefined }));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: null, state: { kind: 'unpaired' }, refresh: () => Promise.resolve() }) }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: { works: [] }, reload: mockReload, arrivals: 0 }) }));

let sync: ReturnType<typeof useSync>;
function Screen() {
  sync = useSync();
  return null;
}

let tree: renderer.ReactTestRenderer;
let settled: boolean | null;
async function choose(...answers: string[]) {
  settled = null;
  mockReload.mockReset();
  mockSettle.mockReset();
  for (const answer of answers) mockSettle.mockReturnValueOnce(answer);
  await act(async () => {
    tree = renderer.create(
      <SyncProvider>
        <Screen />
      </SyncProvider>,
    );
  });
  await act(async () => void sync.resolve(PATH, 'mine', 's1').then((how) => (settled = how)));
}

const pass = (ms: number) => act(async () => void (await jest.advanceTimersByTimeAsync(ms)));

beforeEach(() => jest.useFakeTimers());
afterEach(() => {
  act(() => tree.unmount());
  jest.useRealTimers();
});

test('her choice waits for the sync to end, and then counts', async () => {
  await choose('busy', 'busy', 'done');
  expect([sync.choosing, settled]).toEqual([true, null]);
  await pass(2_000);
  expect([sync.choosing, settled]).toEqual([false, true]);
  expect(mockSettle.mock.calls).toEqual(Array(3).fill([PATH, 'mine', 's1']));
  expect(mockReload).toHaveBeenCalledTimes(1);
});

test('with no sync running it counts at once', async () => {
  await choose('done');
  expect([sync.choosing, settled]).toEqual([false, true]);
});

test('when the sync changed what she was shown nothing is chosen for her', async () => {
  await choose('busy', 'changed');
  await pass(2_000);
  expect([sync.choosing, settled]).toEqual([false, false]);
  expect(mockReload).not.toHaveBeenCalled();
});
