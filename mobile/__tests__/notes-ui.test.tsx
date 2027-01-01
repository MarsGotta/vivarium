// Notas on the iPhone and the iPad (E99–E105 as they apply to touch): the list and its filters, a note that opens to be
// written where it is, «Quitar» with its question, and the empty page.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { noteStore } from '../src/features/notebook/note-store';
import { conflictName } from '../src/features/phone/sync';
import { pinClock } from '../src/platform/clock';
import { LooseNotes } from '../src/features/notebook/Notes';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import status from './payloads/space-status.json';
import mockView from './payloads/work-notebook.json';

const mockWork = status.works.find((item) => item.id === 'tidewater')!;
const mockOther = { ...mockWork, id: 'manual', title: 'El manual' };
let mockCurrent = mockWork;
let mockLinked: string | undefined;
let mockAsked: { work?: string; note?: string; asked?: string } = {};
let mockWidth = 393;
let mockEntries: ReturnType<typeof entry>[] = [];
const mockCalls: string[] = [];
let mockNoVersions = false;
let mockWeb: Record<string, unknown> = {};

const id = (name: string) => `notebook/notes/${name}.md`;
function entry(name: string, title: string, conversation?: string) {
  return { id: id(name), revision: `r-${name}`, kind: 'note', title, date: '2026-12-12', edited: null, untitled: false, excerpt: `Lo de ${title}.`, conversation };
}
const mockIn = (work: string) => (work === mockWork.id ? mockEntries : [entry('indice', 'El índice')]);
const paragraph = { kind: 'paragraph', id: 'b0', runs: [] };

const mockSpace = {
  notebook: (work: string) => JSON.stringify({ sections: [{ kind: 'note', label: null, hint: null, entries: mockIn(work) }] }),
  retiredEverywhere: () => '[]',
  roots: () => '{"types":[],"roots":[]}',
  recordVersion: () => void mockCalls.push('version'),
  readNote: (work: string, note: string) => {
    const found = mockIn(work).find((one) => one.id === note)!;
    const voices = found.conversation ? ['Tú', 'Claude'] : [null];
    return JSON.stringify({ entry: found, source: 'x', title: found.title, parts: voices.map((speaker) => ({ speaker, mine: speaker !== 'Claude', proposal: false, first: 0, blocks: [paragraph] })) });
  },
  // The file is gone, so nothing is written over it.
  saveNote: () => 'null',
  keepBothNotes: () => {
    if (mockNoVersions) throw new Error('nothing could be kept');
    mockCalls.push('both');
  },
  removeNote: (_work: string, note: string) => {
    mockCalls.push(`remove ${note}`);
    mockEntries = mockEntries.filter((one) => one.id !== note);
  },
};

jest.mock('../src/space/held-notes', () => ({ readHeldNotes: () => [], writeHeldNotes: () => undefined }));
jest.mock('../src/editor/NoteWeb', () => ({
  NoteWeb: (props: Record<string, unknown>) => {
    mockWeb = props;
    return null;
  },
}));
jest.mock('../src/space/space-context', () => ({
  useSpace: () => ({ space: mockSpace, reading: { works: [mockWork, mockOther], views: { [mockWork.id]: mockView, [mockOther.id]: mockView }, resumes: {} }, current: mockCurrent, reload: () => undefined }),
}));
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ client: null }) }));
jest.mock('../src/features/search/search-context', () => ({ useTrip: () => null, useSearchSession: () => null }));
jest.mock('../src/features/search/strip', () => ({ SearchStrip: () => null }));
jest.mock('../src/shell/bar', () => ({ WideBar: () => null }));
jest.mock('../src/features/story/Health', () => ({ HealthSheet: () => null, useHealth: () => null }));
jest.mock('../src/features/roots/Roots', () => ({ SearchField: () => null }));
jest.mock('expo-router', () => ({ useLocalSearchParams: () => ({ entry: mockLinked, ...mockAsked }), useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn(), back: jest.fn() } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: 852, scale: 2, fontScale: 1 }),
}));

const wait = () => {
  act(() => void jest.advanceTimersByTime(10));
  act(() => void jest.advanceTimersByTime(10));
};
const make = () => {
  let tree!: renderer.ReactTestRenderer;
  act(
    () =>
      void (tree = renderer.create(
        <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
          <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>
            <LooseNotes />
          </KimenThemeProvider>
        </SafeAreaProvider>,
      )),
  );
  wait();
  return tree;
};
const node = (tree: renderer.ReactTestRenderer, testID: string) => tree.root.findAll((one) => one.props.testID === testID && typeof one.props.onPress === 'function')[0];
const press = (tree: renderer.ReactTestRenderer, testID: string) => {
  const found = node(tree, testID);
  if (!found) throw new Error(`nothing to press: ${testID}`);
  act(() => found.props.onPress({ nativeEvent: { pageX: 0, pageY: 0 } }));
  wait();
};
const said = (tree: renderer.ReactTestRenderer) =>
  tree.root
    .findAll((one) => (one.type as unknown) === 'Text')
    .map((one) => one.children.filter((child) => typeof child === 'string').join(''))
    .join('\n');

beforeEach(() => {
  jest.useFakeTimers();
  pinClock('2026-12-15T09:41:00+01:00');
  noteStore.reset();
  mockWidth = 393;
  mockCurrent = mockWork;
  mockLinked = undefined;
  mockAsked = {};
  mockNoVersions = false;
  mockCalls.length = 0;
  mockWeb = {};
  mockEntries = [entry('cocina', 'La cocina'), entry('leo', 'La sospecha', 'c1')];
});
afterAll(() => pinClock(null));

it('lists the notes with their day and line, and filters them only when there are both kinds', () => {
  const tree = make();
  expect(said(tree)).toContain('Todas · 2');
  expect(said(tree)).toContain('12 dic ·');
  expect(node(tree, `note-${id('leo')}`)!.props.accessibilityLabel).toBe('La sospecha, 12 dic, Conversación, Lo de La sospecha.');
  press(tree, 'seg-mine');
  expect(node(tree, `note-${id('leo')}`)).toBeUndefined();
  mockEntries = [mockEntries[0]!];
  expect(said(make())).not.toContain('Todas · ');
});

it('opens a note to be written where it is, under the line that says it is saved', () => {
  const tree = make();
  press(tree, `note-${id('leo')}`);
  expect(said(tree)).toContain('Conversación guardada el 12 dic · Guardado');
  expect((mockWeb['note'] as () => { places: { speaker: string | null }[] })().places.map((place) => place.speaker)).toEqual(['Tú', 'Claude']);
  expect(node(tree, 'note-tool-bold')!.props.accessibilityLabel).toBe('Negrita');
});

it('starts a new one with nothing written and leaves no trace of it', () => {
  const tree = make();
  press(tree, 'write-note');
  expect(said(tree)).toContain('Nota nueva');
  expect(node(tree, 'note-more')).toBeUndefined();
  press(tree, 'nav-back');
  expect(said(tree)).toContain('Todas · 2');
  expect(mockCalls).toEqual([]);
});

it('asks before «Quitar», from ⋯ inside the note, and says it was taken out', () => {
  const tree = make();
  press(tree, `note-${id('cocina')}`);
  press(tree, 'note-more');
  press(tree, 'note-quit');
  expect(said(tree)).toContain('¿Quitar «La cocina»?');
  press(tree, 'note-remove');
  expect(mockCalls).toContain(`remove ${id('cocina')}`);
  expect(said(tree)).toContain('Nota quitada');
  expect(node(tree, `note-${id('leo')}`)).toBeDefined();
});

it('offers «Quitar» among the actions of a line, with the question of a conversation', () => {
  const tree = make();
  act(() => node(tree, `note-${id('leo')}`)!.props.onAccessibilityAction({ nativeEvent: { actionName: 'remove' } }));
  expect(said(tree)).toContain('La conversación sigue en el chat.');
  press(tree, 'note-keep');
  expect(mockCalls).toEqual([]);
});

it('draws the empty page with its button', () => {
  mockEntries = [];
  const tree = make();
  expect(said(tree)).toContain('Todavía no hay notas');
  press(tree, 'notes-empty-write');
  expect(said(tree)).toContain('Nota nueva');
});

it('opens the first one beside the list on the iPad, with «Quitar» in sight, and the next one after taking it out', () => {
  mockWidth = 1180;
  const tree = make();
  expect(node(tree, `note-${id('cocina')}`)!.props.accessibilityState).toEqual({ selected: true });
  press(tree, 'note-quit');
  press(tree, 'note-remove');
  expect(node(tree, `note-${id('leo')}`)!.props.accessibilityState).toEqual({ selected: true });
});

it('calls a note that waits after a sync by its title on «Hay que elegir»', () => {
  const names = { workTitle: () => undefined, partLabel: () => undefined, noteTitle: () => 'La cocina' };
  expect(conflictName('tidewater/notebook/notes/cocina.md', names)).toBe('La cocina');
});

it('tries again to open a note that could not be read, beside the way to Salud (E105)', () => {
  const read = mockSpace.readNote;
  mockSpace.readNote = () => {
    throw new Error('not read');
  };
  try {
    const tree = make();
    press(tree, `note-${id('cocina')}`);
    expect(said(tree)).toContain('No se ha podido abrir esta nota. Las demás están bien.');
    mockSpace.readNote = read;
    press(tree, 'note-reread');
    expect(said(tree)).toContain('12 dic · Guardado');
  } finally {
    mockSpace.readNote = read;
  }
});

it('keeps in the list a note whose file is gone while it holds words of hers, to be opened and chosen', () => {
  const tree = make();
  press(tree, `note-${id('cocina')}`);
  act(() => (mockWeb['onTitle'] as (title: string) => void)('La cocina de Nora'));
  mockEntries = mockEntries.filter((one) => one.id !== id('cocina'));
  press(tree, 'nav-back');
  act(() => tree.unmount());
  const again = make();
  expect(node(again, `note-${id('cocina')}`)!.props.accessibilityLabel).toContain('La cocina de Nora');
  press(again, `note-${id('cocina')}`);
  expect(node(again, 'keep-mine')).toBeDefined();
  expect(mockCalls).toContain('both');
});

/** She goes to another work in the library, with Notas still behind. */
const change = (tree: renderer.ReactTestRenderer, to = mockOther) => {
  mockCurrent = to;
  act(() => noteStore.begin('nowhere') as unknown as void);
  wait();
  return tree;
};

it('shows the notes of the work she goes to, and not the one she had open in the other', () => {
  const tree = make();
  press(tree, `note-${id('cocina')}`);
  change(tree);
  expect(node(tree, `note-${id('indice')}`)).toBeDefined();
  expect(said(tree)).not.toContain('La cocina');
  expect(said(tree)).not.toContain('No se ha podido abrir');
  change(tree, mockWork);
  expect(node(tree, `note-${id('cocina')}`)).toBeDefined();
});

it('opens the first note of the work she goes to beside the list on the iPad', () => {
  mockWidth = 1180;
  const tree = make();
  change(tree);
  expect(node(tree, `note-${id('indice')}`)!.props.accessibilityState).toEqual({ selected: true });
  expect(said(tree)).not.toContain('No se ha podido abrir');
});

it('follows a link once: the note it named is not asked of the next work', () => {
  mockLinked = id('leo');
  const tree = make();
  expect(node(tree, 'note-more')).toBeDefined();
  change(tree);
  expect(node(tree, `note-${id('indice')}`)).toBeDefined();
  expect(said(tree)).not.toContain('No se ha podido abrir');
});

it('opens the note the notice of what waits asks for, in its tree, each time it asks', () => {
  mockAsked = { work: mockWork.id, note: id('leo'), asked: '1' };
  const tree = make();
  expect(said(tree)).toContain('Conversación guardada el 12 dic');
  press(tree, 'nav-back');
  expect(said(tree)).toContain('Todas · 2');
  mockAsked = { ...mockAsked, asked: '2' };
  press(tree, 'seg-mine');
  expect(said(tree)).toContain('Conversación guardada el 12 dic');
});

it('says so when the two texts of a note cannot be put in its versions, and leaves hers as it was', () => {
  const tree = make();
  press(tree, `note-${id('cocina')}`);
  act(() => noteStore.outside(mockWork.id, id('cocina')));
  mockNoVersions = true;
  for (const answer of ['keep-mine', 'follow-outside']) {
    press(tree, answer);
    expect(said(tree)).toContain('No se ha podido. Lo que has escrito sigue aquí.');
    expect(noteStore.note(mockWork.id, id('cocina'))!.state).toBe('conflict');
  }
  mockNoVersions = false;
  press(tree, 'follow-outside');
  expect(node(tree, 'follow-outside')).toBeUndefined();
});
