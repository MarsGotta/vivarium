// The Escaleta's page over the engine's own payload: «Añadir parte» asks the bridge for the desktop's `add_branch` (the column's last
// group, the outline's unit type), opens the new part and asks for a sync; «Hilos que se ven» chooses the lines the Recorrido draws.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { DocumentViewData, OutlineView } from '@engine/bindings';

import { OutlineDocument } from '../src/screens/OutlineDocument';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import docOutline from './payloads/doc-outline-tidewater.json';

const data = docOutline as unknown as DocumentViewData;
const outline = (data.view as unknown as { outline: OutlineView }).outline;
const NEW = 'branches/ep3-harvest-festival/ch-06-nora/part-2.md';

const mockSpace = {
  addBranch: jest.fn(() => JSON.stringify({ id: NEW, parent: null })),
  workTree: () => JSON.stringify({ nodes: [{ id: NEW, short: '6 (II)' }] }),
};
const mockReload = jest.fn();
const mockSyncNow = jest.fn();
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ space: mockSpace, reload: mockReload }) }));
jest.mock('../src/lib/use-sync', () => ({ useSync: () => ({ now: mockSyncNow }) }));
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn(), back: jest.fn(), canGoBack: () => true }, useLocalSearchParams: () => ({}) }));
let mockWidth = 1180;
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: mockWidth > 700 ? 820 : 852, scale: 2, fontScale: 1 }),
}));

const frame = { testID: 'doc-outline', title: 'Escaleta', back: { label: 'Ramas', onPress: () => undefined }, onText: () => undefined };

function render(mode: 'recorrido' | 'tablero', onOpenPart: (work: string, id: string, title: string) => void): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 820 }, insets: { top: 24, left: 0, right: 0, bottom: 20 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <OutlineDocument frame={frame} work="tidewater" data={data} failed={false} reload={mockReload} initialMode={mode} onOpenPart={onOpenPart} />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  return tree;
}

function press(tree: renderer.ReactTestRenderer, id: string) {
  const target = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0];
  if (!target) throw new Error(`no ${id}`);
  act(() => target.props.onPress());
}

describe('«Añadir parte»', () => {
  beforeEach(() => jest.clearAllMocks());

  it('adds in the column’s last group on the iPad, opens the part and asks for a sync', () => {
    mockWidth = 1180;
    const opened = jest.fn();
    const tree = render('tablero', opened);
    const at = outline.stations.findIndex((station) => station.groups.length > 1);
    const station = outline.stations[at];
    press(tree, `add-part-${at}`);
    expect(mockSpace.addBranch).toHaveBeenCalledWith('tidewater', station?.groups[station.groups.length - 1]?.id, outline.unitType.id);
    expect(opened).toHaveBeenCalledWith('tidewater', NEW, '6 (II)');
    expect(mockSyncNow).toHaveBeenCalledWith('saved');
    act(() => tree.unmount());
  });

  it('adds to the column in view from the iPhone’s bar', () => {
    mockWidth = 393;
    const tree = render('tablero', jest.fn());
    press(tree, 'add-part');
    const first = outline.here ?? 0;
    const station = outline.stations[first];
    expect(mockSpace.addBranch).toHaveBeenCalledWith('tidewater', station?.groups[station.groups.length - 1]?.id ?? station?.id, outline.unitType.id);
    act(() => tree.unmount());
  });
});

describe('«Hilos que se ven»', () => {
  it('opens the lines with the ones drawn ticked, and a press stops drawing one', () => {
    mockWidth = 393;
    const tree = render('recorrido', jest.fn());
    press(tree, 'lines-button');
    const row = (at: number) => tree.root.findAll((node) => node.props.testID === `line-${at}` && typeof node.type === 'string')[0];
    const ticked = () => outline.lines.map((_line, at) => (row(at)?.findAll((node) => node.props.name === 'check').length ?? 0) > 0);
    const before = ticked();
    expect(before).toEqual(outline.lines.map((line) => line.shown));
    const drawn = outline.lines.findIndex((line) => line.shown);
    press(tree, `line-${drawn}`);
    expect(ticked()[drawn]).toBe(false);
    act(() => tree.unmount());
  });
});
