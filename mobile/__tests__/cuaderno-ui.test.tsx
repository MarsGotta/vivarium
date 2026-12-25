// Entregas, Decisiones and Revisiones on the phone and the iPad (P16): each opens and changes where she is, and every change can be
// taken back. Replaces the checks of the old list of planned days, which `iPhoneEntregas` and `iPadEntregas` redraw as a month.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { Clipboard, TextInput } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { pinClock } from '../src/model/clock';
import { Decisions } from '../src/screens/Decisions';
import { Deliveries } from '../src/screens/Deliveries';
import { LooseNotes } from '../src/screens/Notes';
import { Revisions } from '../src/screens/Revisions';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import mockDeliveries from './payloads/deliveries-tidewater.json';
import mockBook from './payloads/notebook-tidewater.json';
import mockRetired from './payloads/retired-tidewater.json';
import status from './payloads/space-status.json';
import mockView from './payloads/work-notebook.json';

const mockWork = status.works.find((item) => item.id === 'tidewater')!;
let mockWidth = 393;
let mockParts: unknown = mockDeliveries;
const mockCalls: unknown[][] = [];
const mockPush = jest.fn();
let mockAnswer: string = 'Done';
const mockNote = {
  ...mockBook.sections[0]!.entries[0]!,
  id: 'notebook/notes/la-campana.md',
  kind: 'note',
  title: 'La campana',
  text: '> ¿Quién oye la campana?\n\nSolo Theo, desde el muelle.',
  conversation: '22222222-3333-4444-5555-666666666666' as string | undefined,
};
let mockNotes: (typeof mockNote)[] = [];
const answer = (name: string, args: unknown[], json: unknown) => {
  mockCalls.push([name, ...args]);
  return mockAnswer === 'Done' ? { tag: 'Done', inner: { json: JSON.stringify(json) } } : { tag: mockAnswer };
};
const mockSpace = {
  deliveries: () => JSON.stringify(mockParts),
  documentView: () => JSON.stringify({ view: null }),
  notebook: () => JSON.stringify({ sections: [...mockBook.sections.filter((section) => section.kind !== 'note'), { kind: 'note', label: null, hint: null, entries: mockNotes, ledger: [] }] }),
  createNote: (...args: unknown[]) => {
    mockNotes = [{ ...mockNote, id: 'notebook/notes/el-faro.md', title: String(args[2]), text: '', conversation: undefined }, ...mockNotes];
    return answer('createNote', args, mockNotes[0]);
  },
  retiredEverywhere: () => JSON.stringify(mockRetired),
  changeDeliveries: (work: string, moves: string) => answer('changeDeliveries', [work, JSON.parse(moves)], { undo: 'back-1' }),
  takeBack: (...args: unknown[]) => answer('takeBack', args, null),
  copyPart: (...args: unknown[]) => answer('copyPart', args, { plain: 'El texto de la parte.', receipt: { minutes: 1, recorded: true, left: [] } }),
  markDecision: (...args: unknown[]) => answer('markDecision', args, { entry: {}, undo: { undo: 'back-2' } }),
  editNotebookEntry: (...args: unknown[]) => {
    mockNotes = mockNotes.map((note) => (note.id === args[1] ? { ...note, ...(JSON.parse(String(args[3])) as object) } : note));
    return answer('editNotebookEntry', args, { entry: {}, undo: { undo: 'back-3' } });
  },
  writeDownDecision: (...args: unknown[]) => answer('writeDownDecision', args, { entry: {}, undo: { undo: null } }),
};

jest.mock('../src/review/use-second-reading', () => ({ useReadsFirst: () => () => false }));
jest.mock('../src/lib/space-context', () => ({
  useSpace: () => ({ space: mockSpace, reading: { works: [mockWork], views: { [mockWork.id]: mockView } }, current: mockWork }),
}));
jest.mock('expo-router', () => ({ useLocalSearchParams: () => ({}), useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: (...args: unknown[]) => mockPush(...args), back: jest.fn() } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: 852, scale: 2, fontScale: 1 }),
}));

const make = (page: React.ReactElement) => {
  let tree!: renderer.ReactTestRenderer;
  act(
    () =>
      void (tree = renderer.create(
        <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
          <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>
            {page}
          </KimenThemeProvider>
        </SafeAreaProvider>,
      )),
  );
  act(() => void jest.advanceTimersByTime(10));
  act(() => void jest.advanceTimersByTime(10));
  return tree;
};
const found = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function' && !node.props.disabled)[0];
const press = (tree: renderer.ReactTestRenderer, id: string) => {
  const node = found(tree, id);
  if (!node) throw new Error(`nothing to press: ${id}`);
  act(() => node.props.onPress());
  act(() => void jest.advanceTimersByTime(10));
};
const has = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id).length > 0;
const type = (tree: renderer.ReactTestRenderer, id: string, text: string) =>
  act(() => tree.root.findAll((node) => node.props.testID === id && node.type === TextInput)[0]!.props.onChangeText(text));
const words = (tree: renderer.ReactTestRenderer): string => {
  const out: string[] = [];
  const walk = (node: renderer.ReactTestRendererJSON | string) => (typeof node === 'string' ? out.push(node) : node.children?.forEach(walk));
  [tree.toJSON()].flat().forEach((node) => node && walk(node));
  return out.join('');
};

const FIFTH = 'branches/ep3-harvest-festival/ch-05-iris/part-3.md';
const partId = (short: string) => mockDeliveries.parts.find((part) => part.short === short)!.branchId;

beforeEach(() => {
  jest.useFakeTimers();
  pinClock('2026-12-15T09:41:00+01:00');
  mockWidth = 393;
  mockParts = mockDeliveries;
  mockAnswer = 'Done';
  mockCalls.length = 0;
  mockPush.mockClear();
});
afterAll(() => pinClock(null));

describe('Entregas', () => {
  it('E73 changes the day of a part with «Cambiar de día» and a press, and «Deshacer» takes it back', () => {
    const tree = make(<Deliveries />);
    const id = partId('Capítulo 5 (I)');
    press(tree, `delivery-${id}`);
    press(tree, 'delivery-move');
    expect(words(tree)).toContain('Toca el día nuevo para Capítulo 5 (I).');
    press(tree, 'day-2026-12-22');
    // The parts behind it would be overtaken: it asks what goes with it.
    if (has(tree, 'order-question')) {
      press(tree, 'move-only');
      press(tree, 'move-answer');
    }
    expect(mockCalls[0]).toEqual(['changeDeliveries', 'tidewater', [{ branchId: id, change: { kind: 'day', day: '2026-12-22' } }]]);
    expect(words(tree)).toContain('Capítulo 5 (I), el martes 22');
    press(tree, 'notice-action');
    expect(mockCalls[1]).toEqual(['takeBack', 'tidewater', 'back-1']);
    expect(mockPush).not.toHaveBeenCalled();
  });

  it('E73 a published part has no way to change its day', () => {
    const tree = make(<Deliveries />);
    press(tree, 'month-before');
    press(tree, 'day-2026-11-21');
    press(tree, `delivery-${partId('Capítulo 1 (I)')}`);
    expect(has(tree, 'delivery-detail')).toBe(true);
    expect(has(tree, 'delivery-move')).toBe(false);
    expect(has(tree, 'delivery-drop')).toBe(false);
  });

  it('a day can be written instead of pressed', () => {
    const tree = make(<Deliveries />);
    press(tree, `delivery-${partId('Capítulo 5 (I)')}`);
    press(tree, 'delivery-move');
    type(tree, 'moving-written', '22');
    expect(has(tree, 'suggest-2026-12-22')).toBe(true);
  });

  it('approves a draft, and copies an approved part to publish without opening it', () => {
    const set = jest.spyOn(Clipboard, 'setString').mockImplementation(() => undefined);
    const tree = make(<Deliveries />);
    press(tree, `delivery-${partId('Capítulo 5 (I)')}`);
    press(tree, 'delivery-approve');
    expect(mockCalls[0]?.[2]).toEqual([{ branchId: partId('Capítulo 5 (I)'), change: { kind: 'approve' } }]);
    mockParts = { parts: mockDeliveries.parts.map((part) => (part.short === 'Capítulo 5 (I)' ? { ...part, status: 'approved' } : part)) };
    const again = make(<Deliveries />);
    press(again, `delivery-${partId('Capítulo 5 (I)')}`);
    press(again, 'delivery-copy');
    expect(set).toHaveBeenCalledWith('El texto de la parte.');
    expect(has(again, 'delivery-out')).toBe(true);
    expect(mockPush).not.toHaveBeenCalled();
    set.mockRestore();
  });

  it('a date that went by offers what she may say about it and does nothing by itself', () => {
    pinClock('2026-12-16T09:41:00+01:00');
    const tree = make(<Deliveries />);
    press(tree, 'day-2026-12-15');
    press(tree, `delivery-${partId('Capítulo 5 (I)')}`);
    expect(words(tree)).toContain('Capítulo 5 (I) era para ayer.');
    expect(mockCalls).toEqual([]);
  });

  it('says what stays where it was when the change was not saved, with the way to try again', () => {
    mockAnswer = 'Failed';
    const tree = make(<Deliveries />);
    press(tree, `delivery-${partId('Capítulo 5 (I)')}`);
    press(tree, 'delivery-approve');
    expect(words(tree)).toContain('Capítulo 5 (I) sigue como estaba');
    expect(words(tree)).toContain('Volver a intentarlo');
  });

  it('on the iPad opens the detail at the right of the month, and lists the parts when asked', () => {
    mockWidth = 1366;
    const tree = make(<Deliveries />);
    expect(has(tree, 'delivery-aside')).toBe(true);
    press(tree, `delivery-${FIFTH}`);
    expect(has(tree, 'delivery-detail')).toBe(true);
    press(tree, 'seg-list');
    expect(has(tree, `row-${FIFTH}`)).toBe(true);
    expect(mockPush).not.toHaveBeenCalled();
  });
});

describe('Decisiones', () => {
  const first = () => mockBook.sections.find((section) => section.kind === 'decision')!.entries[0]!;

  // Corrected for E114: a press brings its detail out in a sheet; after the action the sheet goes, so «Deshacer» is seen.
  it('opens a decision in a sheet, and «Ya no vale» is done over what she read and can be taken back', () => {
    const tree = make(<Decisions />);
    press(tree, `decision-${first().id}`);
    expect(has(tree, 'entry-detail')).toBe(true);
    press(tree, `retire-${first().id}`);
    expect(mockCalls[0]).toEqual(['markDecision', 'tidewater', first().id, first().revision, '"retired"']);
    expect(has(tree, 'entry-detail')).toBe(false);
    press(tree, 'notice-action');
    expect(mockCalls[1]).toEqual(['takeBack', 'tidewater', 'back-2']);
    expect(mockPush).not.toHaveBeenCalled();
  });

  it('edits a decision in its detail and writes nothing when nothing changed', () => {
    const tree = make(<Decisions />);
    press(tree, `decision-${first().id}`);
    press(tree, `edit-${first().id}`);
    press(tree, 'edit-decision-create');
    expect(mockCalls).toEqual([]);
    press(tree, `edit-${first().id}`);
    type(tree, 'edit-decision-title', 'Nora ya lo sabe.');
    press(tree, 'edit-decision-create');
    expect(mockCalls[0]).toEqual(['editNotebookEntry', 'tidewater', first().id, first().revision, JSON.stringify({ decision: 'Nora ya lo sabe.' })]);
  });

  // Corrected for P16 (iPhoneDecisiones): the iPhone writes a new one from the «+» of its bar; the iPad from the line at the top.
  it.each([[393, 'new-decision'], [1366, 'write-decision']])('writes a new one at the top of the page (%i wide)', (width, button) => {
    mockWidth = width;
    const tree = make(<Decisions />);
    press(tree, button);
    type(tree, 'new-decision-title', 'Iris no sube al faro.');
    press(tree, 'new-decision-create');
    expect(mockCalls[0]).toEqual(['writeDownDecision', 'tidewater', 'Iris no sube al faro.']);
  });
});

describe('Revisiones', () => {
  const revision = () => mockBook.sections.find((section) => section.kind === 'revision')!.entries[0]!;

  // Corrected for E114 and P16 (iPhoneRevisiones): one list with no headings of parts, and the reason in the sheet.
  it('E71 keeps the reason she writes in a revision, without leaving', () => {
    const tree = make(<Revisions />);
    press(tree, `revision-${revision().id}`);
    press(tree, `why-${revision().id}`);
    type(tree, 'reason-title', 'Demasiada densidad.');
    press(tree, 'reason-create');
    expect(mockCalls[0]).toEqual(['editNotebookEntry', 'tidewater', revision().id, revision().revision, JSON.stringify({ text: 'Demasiada densidad.' })]);
    expect(mockPush).not.toHaveBeenCalled();
  });

  it('«Convertir en decisión» writes it in place and saves nothing until she does', () => {
    const tree = make(<Revisions />);
    press(tree, `revision-${revision().id}`);
    press(tree, `to-decision-${revision().id}`);
    expect(mockCalls).toEqual([]);
    press(tree, 'new-decision-create');
    expect(mockCalls[0]?.[0]).toBe('writeDownDecision');
    expect(mockPush).not.toHaveBeenCalled();
  });
});

describe('E114 · the detail of an entry', () => {
  const decisions = () => mockBook.sections.find((section) => section.kind === 'decision')!.entries;
  const revision = () => mockBook.sections.find((section) => section.kind === 'revision')!.entries[0]!;
  const rows = (tree: renderer.ReactTestRenderer) => [...new Set(tree.root.findAll((node) => /^decision-/.test(String(node.props.testID)) && typeof node.props.onPress === 'function').map((node) => node.props.testID as string))];
  const written = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && node.type === TextInput)[0]!.props.value;

  it('comes out in a sheet on the iPhone, only when pressed, and its cross closes it with the list as it was', () => {
    const tree = make(<Decisions />);
    expect(has(tree, 'entry-detail')).toBe(false);
    const list = rows(tree);
    press(tree, `decision-${decisions()[0]!.id}`);
    expect(has(tree, 'entry-detail')).toBe(true);
    expect(rows(tree)).toEqual(list);
    press(tree, 'entry-detail-x');
    expect(has(tree, 'entry-detail')).toBe(false);
    expect(rows(tree)).toEqual(list);
    expect(mockCalls).toEqual([]);
  });

  it('is at the right on the iPad, the first at first; another press changes it and the cross closes it', () => {
    mockWidth = 1366;
    const tree = make(<Decisions />);
    const [one, two] = rows(tree).map((id) => id.replace('decision-', ''));
    const shows = (id: string) => has(tree, `edit-${id}`) || has(tree, `restore-${id}`);
    expect(shows(one!)).toBe(true);
    press(tree, `decision-${two}`);
    expect([shows(one!), shows(two!)]).toEqual([false, true]);
    press(tree, 'entry-detail-x');
    expect(has(tree, 'entry-detail')).toBe(false);
  });

  it('keeps what she was writing in a decision while she closes it or presses another', () => {
    const tree = make(<Decisions />);
    const [one, two] = decisions();
    press(tree, `decision-${one!.id}`);
    press(tree, `edit-${one!.id}`);
    type(tree, 'edit-decision-title', 'A medias.');
    press(tree, 'entry-detail-x');
    press(tree, `decision-${two!.id}`);
    press(tree, 'entry-detail-x');
    press(tree, `decision-${one!.id}`);
    expect(written(tree, 'edit-decision-title')).toBe('A medias.');
    press(tree, 'edit-decision-cancel');
    expect(mockCalls).toEqual([]);
  });

  it('keeps a reason half written while she closes the sheet or changes the filter', () => {
    const tree = make(<Revisions />);
    press(tree, `revision-${revision().id}`);
    press(tree, `why-${revision().id}`);
    type(tree, 'reason-title', 'A medias.');
    press(tree, 'entry-detail-x');
    press(tree, 'seg-all');
    press(tree, `revision-${revision().id}`);
    expect(written(tree, 'reason-title')).toBe('A medias.');
    press(tree, 'reason-cancel');
    expect(mockCalls).toEqual([]);
  });
});

describe('Notas', () => {
  beforeEach(() => {
    mockNotes = [mockNote];
  });

  it('opens a conversation that was kept, with her questions apart, and changes its text where it is', () => {
    const tree = make(<LooseNotes />);
    press(tree, `note-${mockNote.id}`);
    expect(words(tree)).toContain('¿Quién oye la campana?');
    expect(words(tree)).toContain('Solo Theo, desde el muelle.');
    expect(words(tree)).not.toContain('> ');
    press(tree, `edit-${mockNote.id}`);
    type(tree, 'note-text-title', 'La oye Theo.');
    press(tree, 'note-text-create');
    expect(mockCalls[0]).toEqual(['editNotebookEntry', 'tidewater', mockNote.id, mockNote.revision, JSON.stringify({ text: 'La oye Theo.' })]);
  });

  it('starts one with its name and opens it ready to be written in', () => {
    mockNotes = [];
    const tree = make(<LooseNotes />);
    expect(words(tree)).toContain('Aún no hay notas.');
    press(tree, 'write-note');
    type(tree, 'new-note-title', ' El faro ');
    press(tree, 'new-note-create');
    expect(mockCalls[0]).toEqual(['createNote', 'tidewater', 'note', 'El faro', undefined]);
    type(tree, 'note-text-title', 'Se apaga dos veces.');
    press(tree, 'note-text-create');
    expect(mockCalls[1]?.slice(0, 3)).toEqual(['editNotebookEntry', 'tidewater', 'notebook/notes/el-faro.md']);
    // What she saved is there when she folds the note and opens it again, not a blank field that would go over it.
    press(tree, 'note-notebook/notes/el-faro.md');
    press(tree, 'note-notebook/notes/el-faro.md');
    expect(words(tree)).toContain('Se apaga dos veces.');
    expect(tree.root.findAll((node) => node.props.testID === 'note-text-title')).toHaveLength(0);
  });
});
