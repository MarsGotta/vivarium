// A window that crosses the breakpoint between the iPhone's tabs and the iPad's sidebar (Split View, Slide Over, Stage Manager, an
// iPhone turned) must not lose a character she typed. The shell keeps one navigator mounted through the change, the fields that move
// between a sheet and a column hold their words outside themselves, and the proof counts every typed word in the saved text.
import { useEffect } from 'react';
import { Text, TextInput } from 'react-native';
import type { TabRouterOptions } from 'expo-router/react-navigation';
import renderer, { act } from 'react-test-renderer';

import { occurrences, typedOnce } from '../src/e2e/rotation';
import { heldText, holdText, useHeldText } from '../src/platform/held-text';
import { sidebarMode } from '../src/shell/shell';

let mockWidth = 402;
let mockRoute = 'escribir';
const mockMounts = { tabs: 0, unmounts: 0 };
let mockWayBack: TabRouterOptions['backBehavior'];
jest.mock('../src/features/writing/arrivals', () => ({ ArrivalNotice: () => null }));
jest.mock('../src/features/writing/WaitingWords', () => ({ WaitingWords: () => null }));
jest.mock('../src/ui/foot', () => ({ OverFoot: () => null }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: mockWidth > 700 ? 402 : 874, scale: 3, fontScale: 1 }),
}));
jest.mock('expo-router', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const React = require('react') as typeof import('react');
  function Tabs({ children, tabBar, backBehavior }: { children: React.ReactNode; tabBar: (props: unknown) => React.ReactNode; backBehavior?: TabRouterOptions['backBehavior'] }) {
    mockWayBack = backBehavior;
    React.useEffect(() => {
      mockMounts.tabs += 1;
      return () => {
        mockMounts.unmounts += 1;
      };
    }, []);
    return React.createElement(React.Fragment, null, tabBar({ state: { index: 0, routes: [{ name: mockRoute }] } }), children);
  }
  Tabs.Screen = () => null;
  return {
    useFocusEffect: () => undefined,
    Tabs, router: { navigate: jest.fn(), replace: jest.fn() }, useSegments: () => ['(shell)', mockRoute], useGlobalSearchParams: () => ({}) };
});
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ reading: { author: 'Autora' } }) }));
jest.mock('../src/features/tree/Branches', () => ({ SidebarBranches: () => null }));
jest.mock('../src/features/notebook/Cuaderno', () => ({ SidebarNotebook: () => null }));
jest.mock('../src/features/roots/Roots', () => ({ SidebarRoots: () => null }));
jest.mock('../src/shell/sidebar', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const { Text: T } = require('react-native') as typeof import('react-native');
  return { Sidebar: ({ mode }: { mode: string }) => <T testID="sidebar">{mode}</T> };
});
jest.mock('../src/shell/tab-bar', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const { Text: T } = require('react-native') as typeof import('react-native');
  return { PhoneTabBar: () => <T testID="phone-tabs">tabs</T> };
});

// eslint-disable-next-line @typescript-eslint/no-require-imports
const ShellLayout = (require('../src/app/(shell)/_layout') as { default: () => React.JSX.Element }).default;

describe('the shell across the breakpoint', () => {
  beforeEach(() => {
    mockMounts.tabs = 0;
    mockMounts.unmounts = 0;
  });

  function draw(): renderer.ReactTestRenderer {
    let tree!: renderer.ReactTestRenderer;
    act(() => {
      tree = renderer.create(<ShellLayout />);
    });
    return tree;
  }
  const shown = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string').length > 0;

  it('keeps its one navigator, and so every screen, mounted while the window narrows and widens', () => {
    mockRoute = 'raices';
    mockWidth = 402;
    const tree = draw();
    expect(shown(tree, 'phone-tabs')).toBe(true);
    expect(shown(tree, 'sidebar')).toBe(false);
    for (const width of [874, 402, 1180, 694, 820]) {
      mockWidth = width;
      act(() => tree.update(<ShellLayout />));
    }
    expect(shown(tree, 'sidebar')).toBe(true);
    expect(shown(tree, 'phone-tabs')).toBe(false);
    expect(mockMounts).toEqual({ tabs: 1, unmounts: 0 });
  });

  it('draws no tabs over a part and no sidebar beside a whole page', () => {
    mockRoute = 'escribir';
    mockWidth = 402;
    expect(shown(draw(), 'phone-tabs')).toBe(false);
    mockRoute = 'biblioteca';
    mockWidth = 1180;
    expect(shown(draw(), 'sidebar')).toBe(false);
  });

  it('goes back to the page she came from, by the tabs’ own rule', () => {
    draw();
    const { TabRouter } = jest.requireActual<typeof import('expo-router/build/react-navigation/routers/TabRouter')>('expo-router/build/react-navigation/routers/TabRouter');
    const tabs = TabRouter({ backBehavior: mockWayBack });
    const routeNames = ['ramas', 'raices', 'tipo', 'escribir', 'raiz'];
    let state = { type: 'tab', key: 'shell', index: 0, routeKeySeq: 0, routeNames, routes: [{ key: 'ramas-0', name: 'ramas' }] } as unknown as Parameters<typeof tabs.getStateForAction>[0];
    const go = (action: Parameters<typeof tabs.getStateForAction>[1]) => {
      state = (tabs.getStateForAction(state, action, { routeNames, routeGetIdList: {} }) as { state: typeof state }).state;
      return state.routes[state.index]!.name;
    };
    const open = (name: string) => go({ type: 'NAVIGATE', payload: { name } });
    const back = () => go({ type: 'GO_BACK' });
    // A root she looks up while she writes, and one of the list of its type.
    expect([open('escribir'), open('raiz'), back()]).toEqual(['escribir', 'raiz', 'escribir']);
    expect([open('raices'), open('tipo'), open('raiz'), back(), back()]).toEqual(['raices', 'tipo', 'raiz', 'tipo', 'raices']);
  });

  it('chooses the sidebar by the route', () => {
    expect(sidebarMode('escribir')).toBe('ramas');
    expect(sidebarMode('ramas')).toBe('ramas');
    expect(sidebarMode('mapa')).toBe('raices');
    expect(sidebarMode('entregas')).toBeNull(); // E167: a view of the Árbol, over the three tabs
    for (const page of ['biblioteca', 'ajustes', 'voz', 'documento', 'tu']) expect(sidebarMode(page)).toBeNull();
  });
});

/** A field as the chat's composer is: its words in `useHeldText`, and a mount counter. */
function Field({ hold, onMount }: { hold: string; onMount: () => void }) {
  const [text, setText] = useHeldText(hold);
  useEffect(onMount, [onMount]);
  return <TextInput testID="field" value={text} onChangeText={setText} />;
}

describe('a field drawn again in the other layout', () => {
  it('starts with the words she had typed and not sent, and lets them go when she sends them', () => {
    const mounted = jest.fn();
    let tree!: renderer.ReactTestRenderer;
    act(() => {
      tree = renderer.create(<Field hold="chat:tidewater/part-3.md:" onMount={mounted} />);
    });
    act(() => tree.root.findByType(TextInput).props.onChangeText('¿La madre sabe ya lo de las cartas?'));
    // The iPad's column becomes the iPhone's sheet: another view, so the field is drawn anew.
    act(() => tree.update(<Text>sheet</Text>));
    act(() => tree.update(<Field hold="chat:tidewater/part-3.md:" onMount={mounted} />));
    expect(mounted).toHaveBeenCalledTimes(2);
    expect(tree.root.findByType(TextInput).props.value).toBe('¿La madre sabe ya lo de las cartas?');
    act(() => tree.root.findByType(TextInput).props.onChangeText(''));
    expect(heldText('chat:tidewater/part-3.md:')).toBeUndefined();
  });

  it('keeps each place its own words', () => {
    holdText('comment:tidewater/part-1.md:[1]', 'Mirar esto');
    let tree!: renderer.ReactTestRenderer;
    act(() => {
      tree = renderer.create(<Field hold="comment:tidewater/part-1.md:[2]" onMount={() => undefined} />);
    });
    expect(tree.root.findByType(TextInput).props.value).toBe('');
    act(() => tree.update(<Field hold="comment:tidewater/part-1.md:[1]" onMount={() => undefined} />));
    expect(tree.root.findByType(TextInput).props.value).toBe('Mirar esto');
    holdText('comment:tidewater/part-1.md:[1]', '');
  });
});

describe('the proof counts what was saved', () => {
  it('finds every typed word once, and fails a word lost or saved twice', () => {
    const saved = 'La madre de Nora había encendido el farol. despacio123 y luego123';
    expect(occurrences(saved, ' despacio123')).toBe(1);
    expect(typedOnce(saved, [' despacio123', ' y luego123'])).toBe(true);
    expect(typedOnce(`${saved} y luego123`, [' despacio123', ' y luego123'])).toBe(false);
    expect(typedOnce('La madre de Nora había encendido el farol. despacio123', [' despacio123', ' y luego123'])).toBe(false);
    expect(occurrences('aaaa', 'aa')).toBe(2);
    expect(occurrences('texto', '')).toBe(0);
  });
});
