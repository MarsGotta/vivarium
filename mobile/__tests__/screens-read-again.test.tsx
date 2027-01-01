// What a screen read of the engine is read again: when the space's reading changes (a sync, a write of hers), when she comes back to
// the screen, when the app comes to the front, and when her calendar turns to another day.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { AppState, type AppStateStatus } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { SpaceProvider, useSpace } from '../src/space/space-context';
import { notifySaved, onSaved } from '../src/space/sync-events';
import { pinClock } from '../src/platform/clock';
import { Cuaderno } from '../src/features/notebook/Cuaderno';
import { PhoneRoots } from '../src/features/roots/Roots';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import book from './payloads/notebook-tidewater.json';
import resume from './payloads/resume-tidewater.json';
import catalogue from './payloads/roots/roots.json';
import status from './payloads/space-status.json';
import where from './payloads/where-tidewater.json';
import view from './payloads/work-tidewater.json';

let mockExtra = 0;
let mockExtraRoot = false;
let mockArrivals = 0n;
// The bridge's handle: the same object for as long as the app runs.
const mockSpace = {
  spaceStatus: jest.fn(() => JSON.stringify(status)),
  workTree: jest.fn((_work: string) => JSON.stringify(view)),
  resume: jest.fn((_work: string) => JSON.stringify(resume)),
  notebook: jest.fn(() => {
    const copy = JSON.parse(JSON.stringify(book)) as { sections: { kind: string; entries: { id: string }[] }[] };
    const decisions = copy.sections.find((section) => section.kind === 'decision');
    for (let at = 0; decisions && at < mockExtra; at++) decisions.entries.push({ ...decisions.entries[0]!, id: `new-${at}` });
    return JSON.stringify(copy);
  }),
  whereWeAreView: () => JSON.stringify(where),
  roots: () => {
    const copy = JSON.parse(JSON.stringify(catalogue)) as typeof catalogue;
    if (mockExtraRoot) copy.roots.push({ ...copy.roots[0]!, id: 'roots/zacarias.md', name: 'Zacarías' });
    return JSON.stringify(copy);
  },
  canonDocuments: () => '[]',
  createDecision: () => '{}',
  commentAction: (_work: string, tag: string) => ({ tag }),
  copyTemplate: (_work: string, _id: string, _to: string) => ({ tag: 'Done' }),
  changeVoice: (_kind: string, _action: string) => '{}',
  arrivals: () => mockArrivals,
  syncWithMac: async () => {
    mockArrivals += 1n;
  },
};

let mockFocus: (() => void) | null = null;
let mockLeave: (() => void) | null = null;
// The time zone the device is in.
let mockZone = 3600;
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: null }) }));
jest.mock('vivarium-bridge', () => ({ Space: { open: () => mockSpace }, zoneAt: () => mockZone }));
jest.mock('../src/space/space', () => ({ prepareSpace: () => '/space' }));
jest.mock('expo-router', () => ({
  useFocusEffect: (effect: () => (() => void) | undefined) => {
    const { useEffect } = jest.requireActual<typeof import('react')>('react');
    useEffect(() => {
      mockFocus = () => void (mockLeave = effect() ?? null);
      mockFocus();
    }, [effect]);
  },
  router: { navigate: jest.fn(), push: jest.fn(), back: jest.fn() },
  useGlobalSearchParams: () => ({}),
  useSegments: () => [],
}));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ __esModule: true, default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }) }));

let front: ((next: AppStateStatus) => void) | null = null;
let held: ReturnType<typeof useSpace>;
function Probe() {
  held = useSpace();
  return null;
}

const draw = (child: React.ReactElement) => {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>
          <SpaceProvider>
            <Probe />
            {child}
          </SpaceProvider>
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  wait(10);
  return tree;
};
const wait = (ms: number) => act(() => void jest.advanceTimersByTime(ms));
const decisions = (tree: renderer.ReactTestRenderer) => Number(tree.root.findAll((node) => node.props.testID === 'open-decisions')[0]!.props.meta);
const roots = (tree: renderer.ReactTestRenderer) =>
  tree.root
    .findAll((node) => String(node.props.testID).startsWith('type-') && typeof node.props.meta === 'string')
    .reduce((sum, node) => sum + Number(node.props.meta), 0);

beforeEach(() => {
  jest.useFakeTimers();
  mockExtra = 0;
  mockExtraRoot = false;
  mockFocus = null;
  mockSpace.spaceStatus.mockClear();
  jest.spyOn(AppState, 'addEventListener').mockImplementation((_type, listener) => {
    front = listener;
    return { remove: () => undefined };
  });
});
afterEach(() => pinClock(null));

test('Cuaderno counts the decisions again once the space is read again', () => {
  const tree = draw(<Cuaderno />);
  const before = decisions(tree);
  mockExtra = 2;
  act(() => held.reload());
  wait(10);
  expect(decisions(tree)).toBe(before + 2);
});

test('Raíces shows the root a sync brought', () => {
  const tree = draw(<PhoneRoots />);
  const before = roots(tree);
  expect(before).toBeGreaterThan(0);
  mockExtraRoot = true;
  act(() => held.reload());
  wait(10);
  expect(roots(tree)).toBeGreaterThan(before);
});

test('a screen she comes back to reads again', () => {
  const tree = draw(<Cuaderno />);
  const before = decisions(tree);
  mockExtra = 1;
  act(() => mockFocus?.());
  wait(10);
  expect(decisions(tree)).toBe(before + 1);
});

test('a screen she has left waits: it reads what changed once, as she comes back', () => {
  const tree = draw(<Cuaderno />);
  const before = decisions(tree);
  mockSpace.notebook.mockClear();
  act(() => mockLeave?.());
  mockExtra = 2;
  act(() => held.reload());
  act(() => held.reload());
  wait(10);
  expect(mockSpace.notebook).not.toHaveBeenCalled();
  act(() => mockFocus?.());
  wait(10);
  expect(mockSpace.notebook).toHaveBeenCalledTimes(1);
  expect(decisions(tree)).toBe(before + 2);
});

test('the app coming to the front reads the space again', () => {
  const tree = draw(<Cuaderno />);
  const before = decisions(tree);
  mockExtra = 1;
  act(() => front?.('active'));
  wait(10);
  expect(decisions(tree)).toBe(before + 1);
});

test('the space is read again when her calendar turns to another day, and not before', () => {
  pinClock('2026-12-22T23:59:00+01:00');
  draw(<Cuaderno />);
  mockSpace.spaceStatus.mockClear();
  wait(60_000);
  expect(mockSpace.spaceStatus).not.toHaveBeenCalled();
  pinClock('2026-12-23T00:00:30+01:00');
  wait(30_000);
  expect(mockSpace.spaceStatus).toHaveBeenCalledTimes(1);
});

test('the space is read again when she lands where it is another day, with the app open', () => {
  jest.setSystemTime(Date.parse('2026-12-22T23:30:00Z'));
  mockZone = 3600;
  draw(<Cuaderno />);
  mockSpace.spaceStatus.mockClear();
  mockZone = -5 * 3600;
  wait(30_000);
  expect(mockSpace.spaceStatus).toHaveBeenCalledTimes(1);
});

test('a write from any screen asks for a sync and reads the space again; a refused one does neither', () => {
  const saved = jest.fn();
  const off = onSaved(saved);
  draw(<Cuaderno />);
  const write = held.space as unknown as typeof mockSpace;
  mockSpace.spaceStatus.mockClear();
  act(() => void write.commentAction('tidewater', 'Failed'));
  act(() => void write.commentAction('tidewater', 'Stale'));
  expect(saved).not.toHaveBeenCalled();
  act(() => void write.commentAction('tidewater', 'Done'));
  act(() => void write.createDecision());
  off();
  expect(saved).toHaveBeenCalledTimes(2);
  expect(mockSpace.spaceStatus).toHaveBeenCalled();
});

test('a save of the editor is read at the next change of screen, not while she types', () => {
  draw(<Cuaderno />);
  mockSpace.spaceStatus.mockClear();
  act(() => held.freshen?.());
  expect(mockSpace.spaceStatus).not.toHaveBeenCalled();
  act(() => notifySaved('tidewater'));
  expect(mockSpace.spaceStatus).not.toHaveBeenCalled();
  act(() => held.freshen?.());
  expect(mockSpace.spaceStatus).toHaveBeenCalledTimes(1);
});

describe('of a space with several works, only what may have changed is read again', () => {
  const both = ['cuentos-de-casa', 'tidewater'];
  /** Draws the space and hands over its handle, with nothing counted yet. */
  const open = () => {
    draw(<Cuaderno />);
    expect(held.reading!.works.map((work) => work.id)).toEqual(both);
    forget();
    return held.space as unknown as typeof mockSpace;
  };
  const forget = () => [mockSpace.workTree, mockSpace.resume].forEach((read) => read.mockClear());
  /** The works read since, each time its tree and where she stands in it. */
  const read = () => {
    expect(mockSpace.resume.mock.calls).toEqual(mockSpace.workTree.mock.calls);
    return mockSpace.workTree.mock.calls.map(([work]) => work);
  };
  const nextScreen = () => act(() => held.freshen?.());

  test('a write in one work reads that one, once, and the other stays the same', () => {
    const write = open();
    const { views, resumes } = held.reading!;
    act(() => {
      write.commentAction('tidewater', 'Done');
      write.commentAction('tidewater', 'Done');
    });
    nextScreen();
    expect(read()).toEqual(['tidewater']);
    expect(held.reading!.views['tidewater']).not.toBe(views['tidewater']);
    expect(held.reading!.views['cuentos-de-casa']).toBe(views['cuentos-de-casa']);
    expect(held.reading!.resumes['cuentos-de-casa']).toBe(resumes['cuentos-de-casa']);
  });

  test('a template copied to another work reads both', () => {
    const write = open();
    act(() => void write.copyTemplate('tidewater', 'lugar', 'cuentos-de-casa'));
    expect(read()).toEqual(both);
  });

  test('a save of the editor is read at the next change of screen, in its work alone', () => {
    open();
    act(() => notifySaved('tidewater'));
    expect(read()).toEqual([]);
    nextScreen();
    nextScreen();
    expect(read()).toEqual(['tidewater']);
    forget();
    // The practice guide is a text of hers in no work.
    act(() => notifySaved(''));
    nextScreen();
    expect(read()).toEqual(both);
  });

  test('a write that names no work, what comes from the Mac and what a screen asks for read them all', async () => {
    const write = open();
    act(() => void write.changeVoice('novela', '{}'));
    expect(read()).toEqual(both);
    forget();
    await act(async () => void (await write.syncWithMac()));
    expect(read()).toEqual(both);
    forget();
    act(() => held.reload());
    expect(read()).toEqual(both);
    forget();
    nextScreen();
    expect(read()).toEqual([]);
  });
});
