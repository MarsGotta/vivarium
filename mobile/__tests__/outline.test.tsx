// The redesigned Escaleta (P19, boards iPhoneEscaleta, iPhoneEscaletaDetalle, iPhoneEscaletaTablero, iPadEscaleta, iPadEscaletaTablero)
// over the engine's own payload: a press explains or edits where it is, and every change is the desktop's `outline_change`.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { Alert } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { DocumentViewData, OutlineView } from '@engine/bindings';

import Documento from '../src/app/(shell)/documento';
import { watchWrites } from '../src/space/space-writes';
import { OutlineDocument } from '../src/features/documents/outline/OutlineDocument';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import docOutline from './payloads/doc-outline-tidewater.json';

const data = docOutline as unknown as DocumentViewData;
const outline = (data.view as unknown as { outline: OutlineView }).outline;
const here = outline.stations[outline.here ?? 0]!;
const [first, second] = here.units;

const mockSpace = {
  outlineChange: jest.fn((_work: string, _change: string) => JSON.stringify({ id: null, undo: null })),
  outlineMoveCheck: jest.fn(() => JSON.stringify({ breaks: null, part: '7 (II)', from: null, to: null, place: null, placeFrom: null, placeTo: null, neighbour: null, neighbourDay: null })),
  outlineUndo: jest.fn(),
  documentView: jest.fn((work: string) => JSON.stringify(mockOutlines[work])),
};
let mockOutlines: Record<string, unknown> = {};
let mockParams: Record<string, string> = {};
const mockReload = jest.fn();
const mockOpened = jest.fn();
/** Told of each change that was written: the space is read again, and the change goes to the Mac. */
const mockWrote = jest.fn();
const mockWatched = watchWrites(mockSpace, mockWrote);
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockWatched, reading: mockReading, current: null }) }));
let mockReading: { views: Record<string, { installments: boolean; pointOfView?: boolean }> } | undefined;
jest.mock('vivarium-bridge', () => ({ ViewChange_Tags: {} }));
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn(), back: jest.fn(), canGoBack: () => true }, useLocalSearchParams: () => mockParams }));
let mockWidth = 393;
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: mockWidth > 700 ? 820 : 852, scale: 2, fontScale: 1 }),
}));

const frame = { testID: 'doc-outline', title: 'Escaleta', back: { label: 'Ramas', onPress: () => undefined }, onText: () => undefined };

let tree!: renderer.ReactTestRenderer;

const over = (page: React.ReactElement) => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 820 }, insets: { top: 24, left: 0, right: 0, bottom: 20 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>{page}</KimenThemeProvider>
  </SafeAreaProvider>
);
function render(mode: 'recorrido' | 'tablero', width: number) {
  mockWidth = width;
  act(() => {
    tree = renderer.create(over(<OutlineDocument frame={frame} work="tidewater" data={data} failed={false} reload={mockReload} initialMode={mode} onOpenPart={mockOpened} />));
  });
}

const found = (id: string) => tree.root.findAll((node) => node.props.testID === id);
function press(id: string) {
  const target = found(id).find((node) => typeof node.props.onPress === 'function');
  if (!target) throw new Error(`no ${id}`);
  act(() => target.props.onPress({ nativeEvent: { pageX: 0, pageY: 0 } }));
}
function type(id: string, text: string) {
  const field = found(id).find((node) => typeof node.props.onChangeText === 'function');
  if (!field) throw new Error(`no ${id}`);
  act(() => field.props.onChangeText(text));
}
const changes = () => mockSpace.outlineChange.mock.calls.map((call) => JSON.parse(call[1]) as Record<string, unknown>);

beforeEach(() => {
  jest.clearAllMocks();
  mockReading = undefined;
});
afterEach(() => act(() => tree.unmount()));

describe('E74: on the iPhone', () => {
  it('opens the parts of a pressed episode below it, without leaving the Escaleta', () => {
    render('recorrido', 393);
    expect(found('units-0')).toHaveLength(0);
    press('stop-toggle-0');
    expect(found('units-0').length).toBeGreaterThan(0);
    expect(mockOpened).not.toHaveBeenCalled();
  });

  it('writes a summary in the part’s sheet, sends it to the Mac and leaves an unchanged one alone', () => {
    render('recorrido', 393);
    press(`unit-${first!.id}`);
    press('unit-summary');
    press('summary-done');
    expect(mockSpace.outlineChange).not.toHaveBeenCalled();
    press('unit-summary');
    type('summary-field', 'Iris lee la primera carta.');
    press('summary-done');
    expect(changes()).toEqual([{ kind: 'summary', branch: first!.id, text: 'Iris lee la primera carta.' }]);
    expect(mockWrote).toHaveBeenCalledTimes(1);
  });

  it('keeps the words as they were on «Cancelar»', () => {
    render('recorrido', 393);
    press(`unit-${first!.id}`);
    press('unit-edit');
    type('summary-field', 'Otra cosa.');
    press('summary-cancel');
    expect(mockSpace.outlineChange).not.toHaveBeenCalled();
  });

  it('tells VoiceOver which threads each episode carries, and whose narrator is chosen', () => {
    render('recorrido', 393);
    const station = found('stop-toggle-0').find((node) => typeof node.props.accessibilityLabel === 'string')!;
    expect(station.props.accessibilityLabel).toMatch(/^Episodio 1 · Primera marea, .*Nora/);
    press(`unit-${first!.id}`);
    const narrator = found('narrator-Nora').find((node) => node.props.accessibilityHint);
    expect(narrator?.props.accessibilityHint).toBe(`Quién narra ${first!.title}`);
  });

  it('opens a part only with «Abrir», and changes who narrates from the sheet', () => {
    render('recorrido', 393);
    press(`unit-${first!.id}`);
    press('narrator-Nora');
    expect(changes()).toEqual([{ kind: 'narrator', branch: first!.id, name: 'Nora' }]);
    press('unit-open');
    expect(mockOpened).toHaveBeenCalledWith('tidewater', first!.id, first!.code);
  });

  it('adds a part at the end of the episode and an episode from the bar', () => {
    render('recorrido', 393);
    press(`add-unit-${here.id}`);
    press('add-station');
    expect(changes()).toEqual([{ kind: 'addUnit', parent: here.groups.at(-1)?.id, before: null }, { kind: 'addStation' }]);
  });

  it('draws and hides threads from «Qué hilos se ven»', () => {
    render('recorrido', 393);
    press('lines-button');
    const ticked = (at: number) => found(`line-${at}`)[0]!.findAll((node) => node.props.name === 'check').length > 0;
    expect(outline.lines.map((_line, at) => ticked(at))).toEqual(outline.lines.map((line) => line.shown));
    press('line-0');
    expect(ticked(0)).toBe(false);
  });
});

describe('E74: on the iPad', () => {
  it('shows the parts of the episode under the route and edits a summary in its card', () => {
    render('recorrido', 1180);
    press('stop-0');
    const unit = outline.stations[0]!.units[0]!;
    press(`summary-${unit.id}`);
    type('summary-field', 'Nora vuelve.');
    press('summary-done');
    expect(changes()).toEqual([{ kind: 'summary', branch: unit.id, text: 'Nora vuelve.' }]);
  });

  it('adds between two parts with «+», in the group the desktop would', () => {
    render('recorrido', 1180);
    press('gap-1');
    expect(changes()).toEqual([{ kind: 'addUnit', parent: here.groups[0]?.id, before: second!.id }]);
  });

  it('explains a mark of a thread in the panel, and goes nowhere', () => {
    render('recorrido', 1180);
    const station = outline.stations.findIndex((one) => one.marks.length > 0);
    // Not the first line, which the test above stops drawing for as long as the app runs.
    const mark = outline.stations[station]!.marks.find((one) => one.line > 0 && outline.lines[one.line]?.shown)!;
    press(`mark-${mark.line}-${station}`);
    expect(found('touched-panel').length + found('touched-sheet').length).toBeGreaterThan(0);
    expect(mockOpened).not.toHaveBeenCalled();
  });
});

describe('the Tablero', () => {
  it('edits the card where it is and adds at the foot of a column', () => {
    render('tablero', 1180);
    press(`card-${first!.id}`);
    expect(found(`editing-${first!.id}`).length).toBeGreaterThan(0);
    press(`add-part-${outline.here}`);
    expect(changes()).toEqual([{ kind: 'addUnit', parent: here.groups.at(-1)?.id, before: null }]);
  });

  it('moves with a button, says it, and takes it back with «Deshacer»', () => {
    mockSpace.outlineChange.mockReturnValueOnce(JSON.stringify({ id: second!.id, undo: 'u1' }));
    render('tablero', 393);
    press(`card-${second!.id}`);
    press('card-up');
    expect(changes()).toEqual([{ kind: 'move', branch: second!.id, action: { kind: 'up' } }]);
    press('moved-undo');
    expect(mockSpace.outlineUndo).toHaveBeenCalledWith('tidewater', 'u1');
  });

  it('asks once when a move breaks the order of the days, and keeps the day she chooses', () => {
    mockSpace.outlineMoveCheck.mockReturnValueOnce(
      JSON.stringify({ breaks: 'afterNext', part: '7 (II)', from: '1986-10-20', to: null, place: null, placeFrom: null, placeTo: null, neighbour: '7 (I)', neighbourDay: '1986-10-19' }),
    );
    mockSpace.outlineChange.mockReturnValueOnce(JSON.stringify({ id: second!.id, undo: 'u2' }));
    render('tablero', 393);
    press(`card-${second!.id}`);
    press('card-up');
    press('day-keep');
    press('day-done');
    expect(changes()[1]).toEqual({ kind: 'day', branch: second!.id, day: '1986-10-20', after: 'u2' });
  });

  it('says that a change could not be kept, and leaves everything as it was', () => {
    const alert = jest.spyOn(Alert, 'alert').mockImplementation(() => undefined);
    mockSpace.outlineChange.mockImplementationOnce(() => {
      throw new Error('refused');
    });
    render('tablero', 393);
    press('add-station');
    expect(alert).toHaveBeenCalledWith('No se ha podido guardar el cambio. Todo sigue como estaba.');
    expect(mockWrote).not.toHaveBeenCalled();
    alert.mockRestore();
  });

  it('hides what is published', () => {
    render('tablero', 1180);
    const published = outline.stations[0]!.units[0]!;
    expect(found(`card-${published.id}`).length).toBeGreaterThan(0);
    press('hide-published');
    expect(found(`card-${published.id}`)).toHaveLength(0);
  });
});

describe('a station’s card', () => {
  it('writes only the fields she changed', () => {
    render('recorrido', 1180);
    press('edit-station');
    type('station-name', 'La galerna');
    press('station-sheet-close');
    expect(changes()).toEqual([{ kind: 'station', station: here.id, name: 'La galerna', summary: null, day: null }]);
  });
});

describe('the outline of a work that comes out together', () => {
  it('E154 · lists the stations in reading order, with their texts under the one she is in, and keeps the Tablero under «⋯»', () => {
    mockReading = { views: { tidewater: { installments: false } } };
    render('recorrido', 393);
    expect(found('recorrido')).toHaveLength(0);
    expect(found('reading-order').length).toBeGreaterThan(0);
    expect(found(`unit-${first!.id}`).length).toBeGreaterThan(0);
    press('reading-more');
    press('outline-board');
    expect(found('reading-order')).toHaveLength(0);
    expect(found('hide-published').length).toBeGreaterThan(0);
  });
});

describe('the outline of a work whose texts nobody tells', () => {
  const offered = () => tree.root.findAll((node) => /^(narrator|pov)-/.test(String(node.props.testID ?? '')));
  beforeEach(() => {
    mockReading = { views: { tidewater: { installments: true, pointOfView: false } } };
  });

  it('asks nobody who tells a poem, in its sheet or on its card of the Tablero', () => {
    render('recorrido', 393);
    press(`unit-${first!.id}`);
    expect(offered()).toHaveLength(0);
    expect(JSON.stringify(tree.toJSON())).not.toContain('"Narra"');
    act(() => tree.unmount());
    render('tablero', 393);
    press(`card-${first!.id}`);
    expect(found(`editing-${first!.id}`).length).toBeGreaterThan(0);
    expect(offered()).toHaveLength(0);
  });

  it('says nothing of who tells it under the route of the iPad', () => {
    render('recorrido', 1180);
    expect(found(`part-${first!.id}`).length).toBeGreaterThan(0);
    expect(offered()).toHaveLength(0);
  });
});

describe('the outline of another work', () => {
  const open = (work: string) => {
    mockParams = { doc: 'outline', work };
    act(() => (tree ? tree.update(over(<Documento />)) : void (tree = renderer.create(over(<Documento />)))));
    act(() => void jest.advanceTimersByTime(10));
  };
  /** Which of its first four threads are drawn, by the switches that show and hide them. */
  const drawn = () => [0, 1, 2, 3].filter((at) => found(`line-${at}`).some((node) => node.props.accessibilityState?.checked));

  beforeEach(() => {
    jest.useFakeTimers();
    mockWidth = 1180;
    tree = undefined as unknown as renderer.ReactTestRenderer;
    const other = structuredClone(data) as unknown as { view: { outline: { lines: { root: string }[] } } };
    other.view.outline.lines.forEach((line, at) => (line.root = `roots/threads/other-${at}.md`));
    mockOutlines = { mareas: data, sal: other };
  });
  afterEach(() => {
    jest.useRealTimers();
    mockParams = {};
  });

  it('draws its own threads, whatever she had hidden in the last one, and finds those as she left them', () => {
    open('mareas');
    expect(drawn()).toEqual([0, 1, 2, 3]);
    press('line-1');
    expect(drawn()).toEqual([0, 2, 3]);
    open('sal');
    expect(drawn()).toEqual([0, 1, 2, 3]);
    open('mareas');
    expect(drawn()).toEqual([0, 2, 3]);
  });

  it('has nothing to take back of what she moved in the last one', () => {
    mockSpace.outlineChange.mockReturnValueOnce(JSON.stringify({ id: first!.id, undo: 'token' }));
    open('mareas');
    press('move-in-board');
    press(`card-${first!.id}`);
    press('card-down');
    expect(found('moved')).not.toHaveLength(0);
    open('sal');
    expect(found('moved')).toHaveLength(0);
  });
});
