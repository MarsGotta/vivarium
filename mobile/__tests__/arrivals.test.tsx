// What comes from the Mac is on her screens whichever call brought it: a request that syncs before asking brings files as the sync does.
import renderer, { act } from 'react-test-renderer';

import { SpaceProvider, useSpace } from '../src/lib/space-context';
import { watchWrites } from '../src/lib/space-writes';

let mockCame = 0n;
let mockWorks: string[] = [];
const mockAsk = jest.fn<Promise<string>, []>();
jest.mock('vivarium-bridge', () => ({
  zoneAt: () => 0,
  Space: {
    open: () => ({
      arrivals: () => mockCame,
      aiAsk: () => mockAsk(),
      spaceStatus: () => JSON.stringify({ state: 'space', works: mockWorks.map((id) => ({ id, title: id })) }),
      workTree: () => '{}',
      resume: () => '{}',
    }),
  },
}));
jest.mock('../src/lib/space', () => ({ prepareSpace: () => '/space' }));
jest.mock('../src/model/reading', () => ({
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
  expect(held.arrivals).toBe(1);
  mockAsk.mockImplementation(() => Promise.resolve('{}'));
  const { reading } = held;
  await act(async () => void (await asks()));
  expect(held.reading).toBe(reading);
  act(() => tree.unmount());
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
