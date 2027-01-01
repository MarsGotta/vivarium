// Ramas and Raíces: what she opens in one work's tree stays that work's, a text both devices changed says «Hay que elegir» on its row,
// «Añadir» makes a root, and one scene is said as one.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { TextInput } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { edgeSummary } from '../src/features/story/maps/map';
import { relationSummary } from '../src/features/roots/root-card';
import { scenesTogether } from '../src/features/roots/roots-list';
import type { SyncStateView } from '../src/features/phone/sync';
import { PhoneBranches, SidebarBranches } from '../src/features/tree/Branches';
import { PhoneRoots } from '../src/features/roots/Roots';
import { PhoneTreePages, SideTreePages } from '../src/features/tree/TreePages';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import catalogue from './payloads/roots/roots.json';
import pages from './payloads/roots/pages.json';
import status from './payloads/space-status.json';
import view from './payloads/work-tidewater.json';

const mockPush = jest.fn();
const mockCreate = jest.fn((..._args: unknown[]) => JSON.stringify({ summary: { id: 'roots/characters/bruno.md' } }));
let mockWorkViews: object | null = null;
const mockRemember = jest.fn();
const mockSpace = {
  roots: () => JSON.stringify(catalogue),
  templates: () => JSON.stringify(pages.templates),
  species: () => JSON.stringify(pages.species),
  createRoot: (...args: unknown[]) => mockCreate(...args),
  workViews: () => JSON.stringify(mockWorkViews),
  rememberViews: (...args: unknown[]) => mockRemember(...args),
};
const tidewater = status.works.find((item) => item.id === 'tidewater')!;
let mockCurrent = tidewater;
let mockViews: Record<string, unknown> = {};
let mockSync: SyncStateView;

jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({ state: mockSync }) }));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: null }) }));
jest.mock('../src/space/space-context', () => ({
  useSpace: () => ({ space: mockSpace, reading: { works: [mockCurrent], views: mockViews, resumes: {} }, current: mockCurrent }),
}));
jest.mock('expo-router', () => ({
  useFocusEffect: () => undefined,
  router: { navigate: jest.fn(), push: (...args: unknown[]) => mockPush(...args), back: jest.fn() },
  useGlobalSearchParams: () => ({}),
  useSegments: () => [],
}));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ __esModule: true, default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }) }));

const wrap = (child: React.ReactElement) => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>{child}</KimenThemeProvider>
  </SafeAreaProvider>
);
const make = (child: React.ReactElement) => {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(wrap(child))));
  return tree;
};
const press = (tree: renderer.ReactTestRenderer, id: string) => {
  const found = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function' && !node.props.disabled)[0];
  expect(found).toBeDefined();
  act(() => found!.props.onPress());
};
const rows = (tree: renderer.ReactTestRenderer) =>
  [...new Set(tree.root.findAll((node) => String(node.props.testID).startsWith('row-')).map((node) => String(node.props.testID)))];

beforeEach(() => {
  mockCurrent = tidewater;
  mockViews = { tidewater: view, otra: view };
  mockSync = { files: 0, snapshots: 0, based: true, conflicts: [], left: [], choicesUnread: false };
  mockPush.mockClear();
  mockCreate.mockClear();
  mockWorkViews = null;
  mockRemember.mockClear();
});

test('what she opened in one work’s tree is not applied to another’s', () => {
  const tree = make(<PhoneBranches />);
  const atStart = rows(tree);
  press(tree, atStart[0]!);
  const opened = rows(tree);
  expect(opened).not.toEqual(atStart);
  const show = (next: typeof tidewater) => {
    mockCurrent = next;
    act(() => tree.update(wrap(<PhoneBranches />)));
  };
  show({ ...tidewater, id: 'otra' });
  expect(rows(tree)).toEqual(atStart);
  show(tidewater);
  expect(rows(tree)).toEqual(opened);
});

const PART = 'branches/ep1-first-tide/ch-01-nora/part-1.md';
const waiting = (path: string, note?: object) =>
  ({ ...mockSync, conflicts: [{ path, binary: false, hunks: [], hasMac: true, stamp: 's', ...(note ? { note } : {}) }] }) as SyncStateView;
/** The rows that say «Hay que elegir», as VoiceOver reads them. */
const marked = (tree: renderer.ReactTestRenderer) => [
  ...new Set(
    tree.root
      .findAll((node) => typeof node.props.accessibilityLabel === 'string' && node.props.accessibilityLabel.includes('Hay que elegir'))
      .map((node) => String(node.props.testID)),
  ),
];

test.each([
  ['iPhone', PhoneBranches],
  ['iPad', SidebarBranches],
])('Ramas says which text waits for her choice, and its row opens it (%s)', (_, Screen) => {
  mockSync = waiting(`tidewater/${PART}`);
  const tree = make(<Screen />);
  expect(marked(tree)).toEqual(['row-branches/ep1-first-tide/branch.md']);
  press(tree, 'row-branches/ep1-first-tide/branch.md');
  expect(marked(tree)).toEqual(['row-branches/ep1-first-tide/ch-01-nora/branch.md']);
  press(tree, 'row-branches/ep1-first-tide/ch-01-nora/branch.md');
  expect(marked(tree)).toEqual([`row-${PART}`]);
  press(tree, `row-${PART}`);
  expect(mockPush).toHaveBeenCalledWith(expect.objectContaining({ pathname: '/escribir', params: expect.objectContaining({ part: PART }) }));
  // Once she has chosen, nothing says it.
  mockSync = { ...mockSync, conflicts: [] };
  act(() => tree.update(wrap(<Screen key="chosen" />)));
  expect(marked(tree)).toEqual([]);
});

test.each([
  ['iPhone', PhoneTreePages],
  ['iPad', SideTreePages],
])('the Árbol marks the outline, and neither another work’s text nor a note (%s)', (_, Screen) => {
  mockSync = waiting('tidewater/outline.md');
  expect(marked(make(<Screen />))).toEqual(['tree-outline']);
  mockSync = waiting(`otra/${PART}`);
  expect(marked(make(<Screen />))).toEqual([]);
  mockSync = waiting(`tidewater/${PART}`, { id: 'n1', mine: null, mac: null });
  expect(marked(make(<Screen />))).toEqual([]);
});

test('a part at the top of the iPad’s tree opens', () => {
  const flat = { ...view, nodes: view.nodes.filter((node) => !node.container).slice(0, 2).map((node) => ({ ...node, depth: 0, parentId: null })) };
  mockViews = { tidewater: flat };
  const tree = make(<SidebarBranches />);
  press(tree, rows(tree)[0]!);
  expect(mockPush).toHaveBeenCalledWith(expect.objectContaining({ pathname: '/escribir' }));
});

test('E133 · «Añadir» on Raíces makes a root of the chosen template and opens it', () => {
  const tree = make(<PhoneRoots />);
  press(tree, 'add-root');
  act(() => tree.root.findAll((node) => node.props.testID === 'new-root-name' && node.type === TextInput)[0]!.props.onChangeText(' Bruno '));
  press(tree, 'new-root-type-Place');
  press(tree, 'new-root-create');
  expect(mockCreate).toHaveBeenCalledWith('tidewater', 'Place', 'Bruno');
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/raiz', params: { work: 'tidewater', root: 'roots/characters/bruno.md' } });
});

test('one scene is said in the singular', () => {
  expect(scenesTogether(1)).toBe('1 escena en común');
  expect(scenesTogether(2)).toBe('2 escenas juntas');
  expect(edgeSummary('amigas', 1)).toBe('amigas · 1 escena en común');
  expect(edgeSummary('amigas', 6)).toBe('amigas · 6 escenas juntas');
  expect(relationSummary(1, 1, 'episodio', 'episodios')).toBe('1 escena en 1 episodio');
});

const views = (more: object = {}) => ({ shown: ['chronology', 'discoveries', 'material', 'calendar'], materialName: 'Canon', materialCount: null, open: false, news: null, ...more });
const viewRowsOf = (tree: renderer.ReactTestRenderer) => [
  ...new Set(tree.root.findAll((node) => String(node.props.testID).startsWith('view-') && !String(node.props.testID).startsWith('view-notice')).map((node) => String(node.props.testID))),
];

describe.each([
  ['iPhone', PhoneTreePages],
  ['iPad', SideTreePages],
])('«Vistas» in the Árbol (%s)', (_, Screen) => {
  test('E167 · one folding line holds the views, each opening its page; E168 · the work is told whether it stands open', () => {
    mockWorkViews = views();
    const tree = make(<Screen />);
    expect(viewRowsOf(tree)).toEqual([]);
    press(tree, 'vistas');
    expect(mockRemember).toHaveBeenLastCalledWith('tidewater', true, false);
    expect(viewRowsOf(tree)).toEqual(['view-chronology', 'view-discoveries', 'view-material', 'view-calendar']);
    press(tree, 'view-discoveries');
    expect(mockPush).toHaveBeenLastCalledWith({ pathname: '/quien-sabe', params: { work: 'tidewater' } });
    press(tree, 'vistas');
    expect(mockRemember).toHaveBeenLastCalledWith('tidewater', false, false);
    expect(viewRowsOf(tree)).toEqual([]);
  });

  test('E161 · with nothing to show there is no line, and a view that appears is said once, with «Verla»', () => {
    mockWorkViews = views({ shown: [] });
    expect(make(<Screen />).root.findAll((node) => node.props.testID === 'vistas')).toEqual([]);
    mockWorkViews = views({ shown: ['chronology'], news: { view: 'chronology', dated: 'Poda' } });
    const tree = make(<Screen />);
    expect(mockRemember).toHaveBeenCalledWith('tidewater', undefined, true);
    expect(tree.root.findAll((node) => node.props.children === 'Ya tienes Cronología: «Poda» tiene fecha').length).toBeGreaterThan(0);
    press(tree, 'view-notice-see');
    expect(mockPush).toHaveBeenLastCalledWith({ pathname: '/cronologia', params: { work: 'tidewater' } });
    expect(tree.root.findAll((node) => node.props.testID === 'view-notice')).toEqual([]);
  });
});
