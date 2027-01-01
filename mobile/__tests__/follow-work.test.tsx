import renderer, { act } from 'react-test-renderer';

import { useFollowWork } from '../src/space/use-follow-work';

const mockChoose = jest.fn();
let mockParam: string | undefined;
let mockCurrent = 'tidewater';
jest.mock('expo-router', () => ({ useGlobalSearchParams: () => ({ work: mockParam }) }));
jest.mock('../src/space/space-context', () => ({
  useSpace: () => ({ choose: mockChoose, current: { id: mockCurrent }, reading: { works: [{ id: 'tidewater' }, { id: 'sal' }, { id: 'vieja', archived: true }] } }),
}));

function Shell({ here, beside = true }: { here: string; beside?: boolean }) {
  useFollowWork(here, beside);
  return null;
}

beforeEach(() => mockChoose.mockClear());

it('P6 · the iPad’s sidebar opens the tree of what a route shows, and keeps what she chooses afterwards', () => {
  mockParam = 'sal';
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(<Shell here="quien-sabe" />)));
  expect(mockChoose).toHaveBeenCalledWith('sal');
  mockChoose.mockClear();
  mockCurrent = 'tidewater';
  act(() => tree.update(<Shell here="quien-sabe" />));
  expect(mockChoose).not.toHaveBeenCalled();
});

it('P6 · leaves the tree alone with no sidebar, for a tree that is put away and for one that is not there', () => {
  mockCurrent = 'tidewater';
  for (const [work, beside] of [['sal', false], ['vieja', true], ['otra', true], [undefined, true]] as const) {
    mockParam = work;
    act(() => void renderer.create(<Shell here="documento" beside={beside} />));
  }
  expect(mockChoose).not.toHaveBeenCalled();
});
