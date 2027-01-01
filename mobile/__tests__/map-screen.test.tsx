// The map as a screen that stays mounted: what a root's page asks of it, and what is of the work she was in. The read is what the engine
// sends for the invented Tidewater.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import Mapa from '../src/app/(shell)/mapa';
import { openMap } from '../src/space/routes';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import mockMap from './payloads/roots/map-all.json';

const NORA = 'roots/characters/nora.md';
const IRIS = 'roots/characters/iris.md';

let mockParams: Record<string, string> = {};
jest.mock('expo-router', () => ({
  useFocusEffect: () => undefined,
  router: { navigate: jest.fn(), back: jest.fn(), push: (to: { params: Record<string, string> }) => void (mockParams = to.params) },
  useLocalSearchParams: () => mockParams,
}));
/** Each work has its own chapters, and the engine knows no other. */
let mockGroups: Record<string, string> = {};
const mockSpace = {
  workMap: (work: string, group?: string) => {
    if (group && group !== mockGroups[work]) throw new Error('not found');
    return JSON.stringify({ ...mockMap, groupId: group ?? null, suggestedGroup: mockGroups[work] });
  },
  mapEdge: () => '{}',
  relationScenes: () => '{}',
};
/** Another one each time the space is read again. */
let mockReading = {};
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: mockReading, current: { id: 'tidewater', title: 'Tidewater' } }) }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ __esModule: true, default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }) }));

const page = () => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
      <Mapa />
    </KimenThemeProvider>
  </SafeAreaProvider>
);
let tree!: renderer.ReactTestRenderer;
const all = (id: string) => tree.root.findAll((node) => node.props.testID === id);
const press = (id: string) => act(() => void (all(id).find((node) => typeof node.props.onPress === 'function')!.props.onPress as () => void)());
/** The frame drawn first gives way to the map, which draws once it knows its room. */
function settle(): void {
  act(() => void jest.advanceTimersByTime(10));
  const measured = tree.root.findAll((node) => typeof node.props.onLayout === 'function');
  act(() => measured.forEach((node) => node.props.onLayout({ nativeEvent: { layout: { width: 393, height: 600 } } })));
}
function draw(): void {
  act(() => void (tree = renderer.create(page())));
  settle();
}
/** She presses something of another screen that opens the map. */
const from = (go: () => void) => {
  go();
  act(() => tree.update(page()));
  settle();
};
/** The root the map is drawn around: the one with the wide ring. */
const centre = () => tree.root.findAll((node) => String(node.props.testID).startsWith('node-') && node.findAll((one) => one.props.strokeWidth === 2.5).length > 0)[0]?.props.testID as string | undefined;

beforeEach(() => {
  jest.useFakeTimers();
  mockGroups = { tidewater: 'branches/ep4-the-storm/ch-07-iris/branch.md', sal: 'branches/ep1/ch-01/branch.md' };
});
afterEach(() => {
  act(() => tree.unmount());
  jest.useRealTimers();
});

it('opens around the root whose page asks for it each time she asks, wherever she had taken the map', () => {
  openMap('tidewater', NORA);
  draw();
  expect(centre()).toBe(`node-${NORA}`);
  press(`node-${IRIS}`);
  press('detail-secondary');
  expect(centre()).toBe(`node-${IRIS}`);
  from(() => openMap('tidewater', NORA));
  expect(centre()).toBe(`node-${NORA}`);
});

it('draws places and objects with a whole edge, as the Mac does', () => {
  openMap('tidewater', NORA);
  draw();
  const nodes = tree.root.findAll((node) => String(node.props.testID).startsWith('node-'));
  expect(nodes.length).toBeGreaterThan(3);
  // Counted, not compared: a failure that prints drawn nodes never ends.
  expect(nodes.reduce((dashed, node) => dashed + node.findAll((one) => one.props.strokeDasharray !== undefined).length, 0)).toBe(0);
});

it('stays where she took it when it is opened with no root', () => {
  openMap('tidewater', NORA);
  draw();
  press(`node-${IRIS}`);
  press('detail-secondary');
  from(() => openMap('tidewater'));
  expect(centre()).toBe(`node-${IRIS}`);
});

it('is drawn in another work, though she had one chapter of the last one in front', () => {
  openMap('tidewater');
  draw();
  press('map-modes-chapter');
  expect(centre()).toBeUndefined();
  expect(all(`node-${NORA}`)).not.toHaveLength(0);
  from(() => openMap('sal'));
  expect(all(`node-${NORA}`)).not.toHaveLength(0);
  press('map-modes-chapter');
  expect(all(`node-${NORA}`)).not.toHaveLength(0);
});

it('goes on to another chapter when the one in front was taken out on the Mac', () => {
  openMap('tidewater');
  draw();
  press('map-modes-chapter');
  expect(all(`node-${NORA}`)).not.toHaveLength(0);
  from(() => {
    mockGroups.tidewater = 'branches/ep3-harvest-festival/ch-06-nora/branch.md';
    mockReading = {};
  });
  expect(all(`node-${NORA}`)).not.toHaveLength(0);
});
