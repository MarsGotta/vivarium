// Métricas on the phone and the iPad (P13): the questions in whole sentences, what is set aside, and what a touch opens in place.
// Replaces the checks of the old «Raíces» and «Oficio» tabs, which the boards `iPhoneMetricas…` and `iPadMetricas…` redraw.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { Metrics } from '../src/features/story/metrics/Metrics';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import mockMetrics from './payloads/metrics-tidewater.json';
import status from './payloads/space-status.json';
import mockView from './payloads/work-tidewater.json';

const mockWork = status.works.find((item) => item.id === 'tidewater')!;
let mockWidth = 393;
const mockAsides: unknown[] = [];
const mockNotes: unknown[] = [];
const mockPush = jest.fn();
const done = (json: unknown) => ({ tag: 'Done', inner: { json: JSON.stringify(json) } });
let mockPayload: unknown = mockMetrics;
let mockSpecies: string | null = null;
let mockEarly = false;
const EARLY = {
  parts: [{ id: 'uno.md', label: '1.2 · Sal' }, { id: 'dos.md', label: '2.1 · Red' }],
  secrets: [{ name: 'La boya' }],
  looks: [{ kind: 'namedFirst', secret: 0, who: null, know: 'knows', at: 0, other: 1, key: 'k2', fact: 'f2' }],
};
const mockSpace = {
  workMetrics: () => JSON.stringify(mockPayload),
  species: () => JSON.stringify(mockSpecies ? { id: mockSpecies, own: true, narrative: false } : { id: 'long-form-narrative', own: false, narrative: true }),
  discoveries: () => JSON.stringify(mockEarly ? EARLY : { parts: [], secrets: [], looks: [] }),
  documentView: () => JSON.stringify({ view: null }),
  rootMentions: () =>
    JSON.stringify({ rows: [{ branchId: 'branches/ep1-first-tide/ch-01-nora/part-1.md', paragraph: 0, start: 0, sentence: 'Simón subió al faro.' }] }),
  setMetricsAside: (_: string, change: string) => (mockAsides.push(JSON.parse(change)), done(null)),
  createNote: (...args: unknown[]) => (mockNotes.push(args), done({})),
};

jest.mock('../src/space/space-context', () => ({
  useSpace: () => ({ space: mockSpace, reading: { works: [mockWork], views: { [mockWork.id]: mockView } }, current: mockWork }),
}));
jest.mock('expo-router', () => ({
  useFocusEffect: () => undefined,
  useLocalSearchParams: () => ({}),
  router: { navigate: jest.fn(), push: (...args: unknown[]) => mockPush(...args), back: jest.fn() },
}));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: 852, scale: 2, fontScale: 1 }),
}));

const make = () => {
  let tree!: renderer.ReactTestRenderer;
  act(
    () =>
      void (tree = renderer.create(
        <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
          <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>
            <Metrics />
          </KimenThemeProvider>
        </SafeAreaProvider>,
      )),
  );
  act(() => void jest.advanceTimersByTime(10));
  act(() => void jest.advanceTimersByTime(10));
  return tree;
};
const press = (tree: renderer.ReactTestRenderer, id: string) => {
  const found = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function' && !node.props.disabled)[0];
  if (!found) throw new Error(`nothing to press: ${id}`);
  act(() => found.props.onPress());
  act(() => void jest.advanceTimersByTime(10));
};
const has = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id).length > 0;
const words = (tree: renderer.ReactTestRenderer): string => {
  const out: string[] = [];
  const walk = (node: renderer.ReactTestRendererJSON | string) => (typeof node === 'string' ? out.push(node) : node.children?.forEach(walk));
  [tree.toJSON()].flat().forEach((node) => node && walk(node));
  return out.join('');
};

const GONE = 'gone:roots/characters/simon.md';
const SIMON = 'roots/characters/simon.md';

beforeEach(() => {
  jest.useFakeTimers();
  mockWidth = 393;
  mockPayload = mockMetrics;
  mockAsides.length = 0;
  mockNotes.length = 0;
  mockSpecies = null;
  mockEarly = false;
  mockPush.mockClear();
});

describe('Métricas, «La historia» on the iPhone', () => {
  it('E72 asks about who has gone missing as a whole sentence, and «Verlo» opens its way without leaving the page', () => {
    const tree = make();
    expect(words(tree)).toContain('Simón no sale desde 4 (I). Son ya 4 partes.');
    press(tree, `see-${GONE}`);
    expect(words(tree)).toContain('Lleva 4 partes sin salir. Si va a volver, decide dónde.');
    expect(words(tree)).toContain('Las últimas partes donde sale');
    expect(mockPush).not.toHaveBeenCalled();
  });

  it('E72 «Está bien así» sets the question aside with what it rested on, and «Deshacer» asks it again', () => {
    const tree = make();
    press(tree, `fine-${GONE}`);
    expect(mockAsides).toEqual([{ kind: 'question', key: GONE, fact: 'branches/ep2-the-crier/ch-04-iris/part-1.md' }]);
    expect(words(tree)).toContain('No te lo volverá a decir');
    press(tree, 'notice-action');
    expect(mockAsides[1]).toEqual({ kind: 'showQuestion', key: GONE });
  });

  it('a press on a root opens its way, then one of its parts and the sentences that name it, all in place', () => {
    const tree = make();
    press(tree, `root-${SIMON}`);
    const part = tree.root.findAll((node) => String(node.props.testID).startsWith('route-part-') && node.props.onPress)[0]!;
    press(tree, part.props.testID as string);
    expect(words(tree)).toContain('Aquí sale');
    expect(words(tree)).toMatch(/Estado(Publicada|Borrador|Aprobada|Programada)/);
    expect(has(tree, 'cell-read')).toBe(true);
    expect(mockPush).not.toHaveBeenCalled();
  });

  it('«Decidir dónde vuelve» notes it in the notebook about a part still to write', () => {
    const tree = make();
    press(tree, `root-${SIMON}`);
    press(tree, 'route-decide');
    const offered = tree.root.findAll((node) => String(node.props.testID).startsWith('decide-branches') && node.props.onPress)[0]!;
    press(tree, offered.props.testID as string);
    expect(mockNotes).toEqual([['tidewater', 'decision', expect.stringContaining('Simón vuelve en '), expect.stringContaining('branches/')]]);
  });

  it('asks whose a name two roots share is, and keeps the answer', () => {
    const tree = make();
    expect(words(tree)).toContain('«el muelle» puede ser dos raíces');
    press(tree, 'it-is-roots/places/la-lonja.md');
    expect(mockAsides).toEqual([{ kind: 'name', name: 'el muelle', root: 'roots/places/la-lonja.md' }]);
  });

  it('with parts that name no root says there is nothing to count, and never draws an empty grid', () => {
    mockPayload = { ...mockMetrics, board: { ...mockMetrics.board, rows: [], questions: [], sharedNames: [] } };
    const tree = make();
    expect(words(tree)).toContain('Aún no hay nada que contar');
    expect(words(tree)).toContain('Las métricas cuentan menciones de raíces en las ramas. Aparecen cuando haya ambas.');
    expect(words(tree)).toContain('La escritura');
    expect(words(tree)).not.toContain('Cómo se lee');
  });

  it('with no part written says what will appear and asks for nothing', () => {
    mockPayload = { ...mockMetrics, board: { ...mockMetrics.board, columns: [], rows: [], questions: [], sharedNames: [] } };
    const tree = make();
    expect(has(tree, 'metrics-empty')).toBe(true);
    expect(words(tree)).toContain('Aquí verás quién sale y cuándo');
  });
});

describe('Métricas, «La escritura»', () => {
  it('draws the pace, the talk and what repeats of the last part, and opens the part only when asked', () => {
    const tree = make();
    press(tree, 'seg-craft');
    expect(words(tree)).toContain('¿Va siempre al mismo paso?');
    expect(words(tree)).toContain('¿Cuánto se habla?');
    expect(words(tree)).toContain('¿Qué repites sin darte cuenta?');
    expect(mockPush).not.toHaveBeenCalled();
    press(tree, 'bar-0');
    press(tree, 'go-paragraph');
    expect(mockPush).toHaveBeenCalledWith(expect.objectContaining({ pathname: '/escribir' }));
  });

  it('takes a word out of the count when she says so', () => {
    const columns = mockMetrics.board.columns.map((column) => ({ ...column, words: [{ word: 'todavía', count: 5, paragraphs: [0], tracked: false }] }));
    mockPayload = { ...mockMetrics, board: { ...mockMetrics.board, columns } };
    const tree = make();
    press(tree, 'seg-craft');
    press(tree, 'word-todavía');
    press(tree, 'stop-counting');
    expect(mockAsides).toEqual([{ kind: 'word', word: 'todavía', on: true }]);
  });

  it('keeps a level stretch as meant with «Es a propósito»', () => {
    const columns = mockMetrics.board.columns.map((column) => ({ ...column, level: [{ first: 0, last: 5 }] }));
    mockPayload = { ...mockMetrics, board: { ...mockMetrics.board, columns } };
    const tree = make();
    press(tree, 'seg-craft');
    expect(words(tree)).toContain('Los párrafos 1 a 6 miden casi lo mismo.');
    press(tree, 'on-purpose');
    expect(mockAsides[0]).toMatchObject({ kind: 'level', on: true });
  });
});

describe('Métricas on the iPad', () => {
  it('draws the grid, and a square opens its count at the right without leaving', () => {
    mockWidth = 1366;
    const tree = make();
    expect(has(tree, 'grid')).toBe(true);
    expect(has(tree, 'how-to')).toBe(true);
    const square = tree.root.findAll((node) => String(node.props.testID).startsWith(`cell-${SIMON}-`) && node.props.onPress)[0]!;
    press(tree, square.props.testID as string);
    expect(has(tree, 'metrics-detail')).toBe(true);
    expect(has(tree, 'how-to')).toBe(false);
    expect(mockPush).not.toHaveBeenCalled();
  });

  it('E160 · a tree that tells no story asks everything in one card, over its grid, with no column until she picks', () => {
    mockWidth = 1366;
    mockSpecies = 'guide';
    mockEarly = true;
    const tree = make();
    expect(has(tree, 'how-to')).toBe(false);
    expect(has(tree, 'grid-card')).toBe(true);
    expect(words(tree)).toContain('Toca un cuadro para leer las frases. Cuenta nombres y alias, sin IA.');
    const card = tree.root.findAll((node) => node.props.testID === 'asked' && String(node.type) === 'View')[0]!;
    expect(card.findAll((node) => node.props.testID === 'early-k2').length).toBeGreaterThan(0);
    expect(has(tree, 'named-early')).toBe(false);
    press(tree, 'named-fine-k2');
    expect(mockAsides).toEqual([{ kind: 'question', key: 'k2', fact: 'f2' }]);
  });

  it('E166 · on the iPhone too a tree that tells no story draws the grid, not the strips', () => {
    mockSpecies = 'guide';
    const tree = make();
    expect(has(tree, 'grid-card')).toBe(true);
    expect(has(tree, 'strips')).toBe(false);
  });

  it('a column opens the part’s summary and who appears in it', () => {
    mockWidth = 1366;
    const tree = make();
    const column = tree.root.findAll((node) => String(node.props.testID).startsWith('column-') && node.props.onPress)[0]!;
    press(tree, column.props.testID as string);
    expect(words(tree)).toContain('Salen');
    expect(words(tree)).toMatch(/Estado(Publicada|Borrador|Aprobada|Programada)/);
    expect(has(tree, 'column-open')).toBe(true);
  });
});
