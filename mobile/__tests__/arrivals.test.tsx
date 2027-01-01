// What comes from the Mac is on her screens whichever call brought it: a request that syncs before asking brings files as the sync does.
// What the copy in the cloud brings comes with no call of hers, and is on them too.
import renderer, { act } from 'react-test-renderer';

import { CloudProvider } from '../src/features/cloud/cloud-provider';
import { askToTrash } from '../src/features/library/library-client';
import { SpaceProvider, useSpace } from '../src/space/space-context';
import { watchWrites } from '../src/space/space-writes';
import { useNotes } from '../src/features/notebook/notes/use-notes';

let mockCame = 0n;
let mockWorks: string[] = [];
const mockAsk = jest.fn<Promise<string>, []>();
const mockTrash = jest.fn<Promise<string>, []>();
/** Called each time the space is read. */
const mockRead = jest.fn(() => JSON.stringify({ state: 'space', works: mockWorks.map((id) => ({ id, title: id })) }));
jest.mock('vivarium-bridge', () => ({
  zoneAt: () => 0,
  Space: {
    open: () => ({
      arrivals: () => mockCame,
      aiAsk: () => mockAsk(),
      trashTreeOnMac: () => mockTrash(),
      spaceStatus: () => mockRead(),
      workTree: () => '{}',
      resume: () => '{}',
      startCloud: () => undefined,
      cloudStatus: () => Promise.resolve(JSON.stringify({ state: { type: 'upToDate' }, questions: [] })),
      githubSignIn: () => undefined,
      cloudArrived: () => undefined,
    }),
  },
}));
jest.mock('../src/features/cloud/cloud-keys', () => ({ phoneKeys: {} }));
jest.mock('../src/space/leaving', () => ({ useSaveOnLeaving: () => undefined }));
const mockFollows = jest.fn();
jest.mock('../src/features/notebook/note-store', () => ({ noteStore: { subscribe: () => () => undefined, version: 0, bind: () => undefined, follows: (work: string) => mockFollows(work) } }));
jest.mock('../src/space/space', () => ({ prepareSpace: () => '/space', prepareDeviceFolder: () => '/device' }));
jest.mock('../src/space/reading', () => ({
  readSpace: (space: { spaceStatus(): string }) => ({ works: (JSON.parse(space.spaceStatus()) as { works: unknown[] }).works }),
}));

let held: ReturnType<typeof useSpace>;
function Screen() {
  held = useSpace();
  return null;
}

const asks = () => (held.space as unknown as { aiAsk(): Promise<string> }).aiAsk();

test('a request that brought the space is on the screens, and one that brought nothing reads nothing again', async () => {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SpaceProvider>
        <Screen />
      </SpaceProvider>,
    );
  });
  expect(held.reading?.works).toHaveLength(0);
  mockAsk.mockImplementation(() => {
    mockWorks = ['faro'];
    mockCame += 3n;
    return Promise.resolve('{}');
  });
  await act(async () => void (await asks()));
  expect(held.reading?.works.map((work) => work.id)).toEqual(['faro']);
  expect(held.arrivals).toBe(3);
  mockAsk.mockImplementation(() => Promise.resolve('{}'));
  const { reading } = held;
  await act(async () => void (await asks()));
  expect(held.reading).toBe(reading);
  act(() => tree.unmount());
});

test('a tree sent to the Mac’s Trash leaves what the library lists: the space is read again', async () => {
  mockWorks = ['faro', 'cuentos'];
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SpaceProvider>
        <Screen />
      </SpaceProvider>,
    );
  });
  expect(held.reading?.works.map((work) => work.id)).toEqual(['faro', 'cuentos']);
  // The Mac moves it, and the sync that follows takes its files off the phone.
  mockTrash.mockImplementation(() => {
    mockWorks = ['faro'];
    mockCame += 1n;
    return Promise.resolve('done');
  });
  await act(async () => void (await askToTrash(held.space!, () => Promise.resolve([{}] as never), 'cuentos')));
  expect(held.reading?.works.map((work) => work.id)).toEqual(['faro']);
  act(() => tree.unmount());
});

describe('with the copy in the cloud', () => {
  function Notes() {
    useNotes('faro');
    return <Screen />;
  }
  const later = async (ms: number) => {
    for (let at = 0; at < ms; at += 1_000) await act(async () => void jest.advanceTimersByTime(1_000));
  };
  let tree!: renderer.ReactTestRenderer;
  beforeEach(async () => {
    jest.useFakeTimers();
    act(() => {
      tree = renderer.create(
        <SpaceProvider>
          <CloudProvider>
            <Notes />
          </CloudProvider>
        </SpaceProvider>,
      );
    });
    await later(6_000);
    mockRead.mockClear();
    mockFollows.mockClear();
  });
  afterEach(() => {
    act(() => tree.unmount());
    jest.useRealTimers();
  });

  test('what a request brought from the Mac is read once, and not again when the copy is looked at', async () => {
    mockAsk.mockImplementation(() => {
      mockCame += 2n;
      return Promise.resolve('{}');
    });
    await act(async () => void (await asks()));
    expect(mockRead).toHaveBeenCalledTimes(1);
    await later(12_000);
    expect(mockRead).toHaveBeenCalledTimes(1);
  });

  test('what the copy brought is read once, and the notes she has open follow it', async () => {
    mockCame += 1n;
    await later(12_000);
    expect(mockRead).toHaveBeenCalledTimes(1);
    expect(mockFollows.mock.calls).toEqual([['faro']]);
  });
});

test('a sync that was cut halfway tells what it had brought', async () => {
  let came = 0n;
  const arrived = jest.fn();
  const space = {
    arrivals: () => came,
    syncWithMac: () => {
      came = 2n;
      return Promise.reject(new Error('cut'));
    },
  };
  await expect(watchWrites(space, () => undefined, arrived).syncWithMac()).rejects.toThrow('cut');
  expect(arrived).toHaveBeenCalledTimes(1);
});

test('a change of levels that moved files of hers is told at once, so that what waits for them goes along', () => {
  let came = 0n;
  const arrived = jest.fn();
  const space = {
    arrivals: () => came,
    removeLevel: () => {
      came = 1n;
      return { tag: 'Done' };
    },
    renameRoot: () => ({ tag: 'Done' }),
  };
  const watched = watchWrites(space, () => undefined, arrived);
  watched.renameRoot();
  expect(arrived).not.toHaveBeenCalled();
  watched.removeLevel();
  expect(arrived).toHaveBeenCalledTimes(1);
});
