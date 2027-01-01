// Any kind of work on the phone and the tablet: its names, its settings, approving a text and publishing it whole, with the Mac's
// words and rules. The tree is an invented bread guide in Libre; the engine is replaced at the bridge's edge.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { es } from '@ui/copy/es';
import { bookCopy } from '@ui/copy/book';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { BookSummary, SpeciesView } from '@engine/bindings';
import { markRefused } from '@ui/rules/publishing/book';
import { divisionLevels } from '@ui/rules/tree/divisions';
import { complete } from '@ui/rules/tree/level-form';

import { detailsOf } from '../src/features/library/new-tree/use-new-tree';
import { useTextMenu, type TextMenuOf } from '../src/features/writing/use-text-menu';
import { unitCounts } from '../src/features/library/library-model';
import { craftLines, footLine } from '../src/features/review/check-model';
import { LockLine } from '../src/features/writing/write-parts';
import { PublishWork } from '../src/features/publishing/PublishWork';
import { SinceLine } from '../src/features/publishing/SinceLine';
import { LevelRows } from '../src/features/library/new-tree/level-rows';
import { TreeSettings } from '../src/features/library/TreeSettings';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const level = (id: string, singular: string, plural: string) => ({ id, singular, plural, gender: 'masculine' as const, numbered: true });
const blocks = level('bloque', 'Bloque', 'Bloques');
const topics = level('tema', 'Tema', 'Temas');

const species: SpeciesView = {
  id: 'free',
  title: 'Libre',
  own: true,
  levels: [blocks, topics],
  numbers: '3.2',
  outlineName: 'Índice',
  materialName: 'Material',
  released: 'together',
  goesOut: 'text',
  dash: 'list',
  narrative: false,
  choices: [{ id: 'free', name: 'Libre' }, { id: 'long-form-narrative', name: 'Narrativa larga' }],
} as unknown as SpeciesView;

const book: BookSummary = {
  title: 'Pan de casa',
  author: 'Lena',
  noun: 'tema',
  plural: 'temas',
  gender: 'masculine',
  installments: false,
  done: 7,
  total: 14,
  groups: [{ name: 'Masas', done: 7, total: 14 }],
  onlyMe: 1,
  comments: 0,
  publishedOn: '2026-03-03',
  changed: ['1.1 La harina', '2.3 El horno'],
} as unknown as BookSummary;

const node = (id: string, of: string) => ({ id, level: { id: of }, status: 'draft' });
const mockSpace = {
  setSpecies: jest.fn(() => ({ tag: 'Done' })),
  addLevel: jest.fn(() => ({ tag: 'Done' })),
  removeLevel: jest.fn(() => ({ tag: 'Done' })),
  undoLevel: jest.fn(() => ({ tag: 'Done' })),
  species: () => JSON.stringify(species),
  workViews: () => JSON.stringify({ shown: [], materialName: 'Material' }),
  newTreeOptions: () => JSON.stringify({ kits: [] }),
  bookSummary: jest.fn(async () => JSON.stringify(book)),
  bookChanges: jest.fn(async () => JSON.stringify([])),
  saveBook: jest.fn(async () => JSON.stringify({ folder: '/Documents/Salidas', picturesLeft: 0, files: ['pan-de-casa.html', 'pan-de-casa.pdf'], failed: [] })),
  outputsFolder: () => null,
  markBookPublished: jest.fn(() => ({ tag: 'Done' })),
  cancelBook: jest.fn(),
};
const mockReading = { views: { guide: { types: [], nodes: [node('b1', 'bloque'), node('t1', 'tema'), node('t2', 'tema')] } } };
const mockState = { space: mockSpace, reading: mockReading, current: { id: 'guide' }, choose: jest.fn(), reload: jest.fn() };

jest.mock('expo-router', () => ({
  router: { push: jest.fn(), back: jest.fn(), replace: jest.fn(), canGoBack: () => true },
  useLocalSearchParams: () => ({ work: 'guide' }),
}));
jest.mock('../src/space/space-context', () => ({ useSpace: () => mockState }));
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({}) }));
jest.mock('../src/features/publishing/outputs-folder', () => ({ pickOutputsFolder: async () => null, treeFolder: (title: string) => `/Documents/${title}` }));
jest.mock('../src/ui/phone', () => ({
  NavBar: () => null,
  PhoneScreen: ({ children }: { children: React.ReactNode }) => children,
}));

let drawn: renderer.ReactTestRenderer | null = null;

async function draw(element: React.ReactElement): Promise<renderer.ReactTestRenderer> {
  let tree!: renderer.ReactTestRenderer;
  await act(async () => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          {element}
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  drawn = tree;
  return tree;
}

afterEach(() => {
  act(() => drawn?.unmount());
  drawn = null;
});

const words = (tree: renderer.ReactTestRenderer) => tree.root.findAll((one) => String(one.type) === 'Text').map((one) => one.children.join('')).join('\n');
const press = async (tree: renderer.ReactTestRenderer, id: string) => {
  const [found] = tree.root.findAll((one) => one.props.testID === id && typeof one.props.onPress === 'function');
  if (!found) throw new Error(`nothing to press at ${id}`);
  await act(async () => found.props.onPress());
};

describe('a new tree in Libre', () => {
  const libre = { id: 'free', ownLevels: true };
  it('E149 · starts divided in nothing more than its texts until she says how, and keeps what she says', () => {
    const none = detailsOf({ name: 'Pan de casa' } as never, libre, 'together');
    expect(none.levels?.map((one) => one.singular)).toEqual(divisionLevels('solo').map((one) => one.singular));
    const said = detailsOf({ name: 'Pan de casa', levels: [blocks, topics] } as never, libre, 'together');
    expect(said.levels).toEqual([blocks, topics]);
    expect(detailsOf({ name: 'Pan de casa', levels: [blocks] } as never, { id: 'long-form-narrative', ownLevels: false }, 'serial').levels).toBeUndefined();
  });

  it('E150 · says when two levels carry one name, and does not let her go on', async () => {
    const twice = [{ ...blocks, singular: 'Lección', proposed: false }, { ...topics, singular: 'Lección', proposed: false }];
    const tree = await draw(<LevelRows levels={twice} onChange={jest.fn()} onAdd={jest.fn()} onRemove={jest.fn()} />);
    expect(words(tree)).toContain('Ya hay un nivel «Lección»');
    expect(complete(twice)).toBe(false);
  });
});

describe('Ajustes del árbol', () => {
  it('E152 · says what a change of species keeps before it makes it', async () => {
    const tree = await draw(<TreeSettings />);
    await press(tree, 'tree-species');
    await press(tree, 'pick-long-form-narrative');
    expect(mockSpace.setSpecies).not.toHaveBeenCalled();
    await press(tree, 'question-confirm');
    expect(mockSpace.setSpecies).toHaveBeenCalledWith('guide', JSON.stringify({ species: 'long-form-narrative' }));
  });

  it('E153 · asks before a level goes, and writes a note of what it held', async () => {
    const tree = await draw(<TreeSettings />);
    const [rows] = tree.root.findAllByType(LevelRows);
    await act(async () => rows?.props.onRemove(0));
    expect(words(tree)).toContain('Bloque');
    await press(tree, 'question-confirm');
    expect(mockSpace.removeLevel).toHaveBeenCalledWith('guide', 'bloque', expect.stringContaining('bloques'));
  });
});

describe('approving a text', () => {
  const of = (over: Partial<TextMenuOf>): TextMenuOf => ({
    work: 'guide',
    together: true,
    label: '3.2 Las masas',
    status: 'draft',
    level: { noun: 'tema', gender: 'masculine' } as TextMenuOf['level'],
    gender: 'masculine',
    copy: jest.fn(),
    close: jest.fn(),
    closeCycle: jest.fn(),
    ...over,
  });
  const menuOf = async (given: TextMenuOf) => {
    let menu!: ReturnType<typeof useTextMenu>;
    function Probe() {
      menu = useTextMenu(given);
      return null;
    }
    await draw(<Probe />);
    return menu;
  };

  it('E154, E166 · offers «Aprobar el tema» where the work comes out together, and the cycle once approved', async () => {
    const draft = await menuOf(of({}));
    expect(draft.approve).toBe('Aprobar el tema');
    expect(draft.more.map((item) => item.label)).toContain('Copiar el tema');
    const approved = await menuOf(of({ status: 'approved' }));
    expect(approved.approve).toBeUndefined();
    expect(approved.more.map((item) => item.id)).toContain('cycle');
    const part = await menuOf(of({ together: false }));
    expect(part.approve).toBeUndefined();
  });
});

describe('the Árbol of a work that comes out together', () => {
  it('E149, E154 · counts what is approved beside its order', () => {
    const unit = (id: string, status: string) => ({ id, status, firm: status === 'approved', level: { id: 'tema', publishable: true } });
    const view = { installments: false, types: [{ id: 'tema', publishable: true, numbering: 'siblings' }], nodes: [unit('a', 'approved'), unit('b', 'draft')] };
    expect(unitCounts(view as never)).toEqual({ done: 1, total: 2 });
  });
});

describe('a locked text', () => {
  it('E157 · says it is protected and unlocks only when she asks, and says so when it cannot be written down', async () => {
    const unlock = jest.fn(async () => false);
    const drawn = await draw(<LockLine status="approved" unlock={unlock} />);
    expect(JSON.stringify(drawn.toJSON())).toContain('El texto aprobado está protegido.');
    expect(unlock).not.toHaveBeenCalled();
    await act(async () => drawn.root.findByProps({ testID: 'unlock' }).props.onPress());
    expect(JSON.stringify(drawn.toJSON())).toContain(es.lock.failed);
  });
});

describe('reviewing a work with no dialogue', () => {
  const craft = { rhythm: [[52, 8, 12]], dialogue: 0, crutch: [], repeats: [] } as never;

  it('E165 · says nothing of dialogue, and counts the sentences that are hard to follow', () => {
    const lines = craftLines(craft, false);
    expect(lines.detail).toBe('1 frase de más de 40 palabras');
    expect(`${lines.title} ${lines.detail}`.toLowerCase()).not.toContain('diálogo');
    expect(footLine(null, false, false, 0, true)).toContain('apruebas cuando quieras');
  });
});

describe('publishing the whole work', () => {
  it('E156 · says how much goes out and saves only what is approved', async () => {
    jest.useFakeTimers();
    const tree = await draw(<PublishWork work="guide" onClose={jest.fn()} />);
    expect(words(tree)).toContain('7 temas. Los bloques vacíos no salen.');
    expect(words(tree)).toContain('Publicar la obra');
    // Only what there is stays on the device: no «0 comentarios».
    expect(words(tree)).toContain('Se queda aquí 1 bloque «Solo para mí».');
    expect(words(tree)).not.toContain('0 comentarios');
    await press(tree, 'book-save');
    expect(mockSpace.saveBook).toHaveBeenCalledWith('guide', expect.stringContaining('"all":false'), `/Documents/${book.title}`);
    expect(words(tree)).toContain('En Archivos › Vivarium › Salidas.');
    jest.useRealTimers();
  });

  it('says the work could not be read when it cannot be marked as published, and lets her press again', async () => {
    jest.useFakeTimers();
    const close = jest.fn();
    const tree = await draw(<PublishWork work="guide" onClose={close} />);
    await press(tree, 'book-save');
    mockSpace.markBookPublished.mockReturnValueOnce({ tag: 'Failed' });
    await press(tree, 'book-mark');
    expect(words(tree)).toContain(bookCopy.unread);
    expect(close).not.toHaveBeenCalled();
    await press(tree, 'book-mark');
    expect(close).toHaveBeenCalled();
    jest.useRealTimers();
  });

  it.each([
    ['that the last publication cannot be read, when that record refuses the mark', true, 'Failed', 'No se ha podido leer la última publicación. No se ha marcado como publicada.'],
    ['that the work changed outside, when it did', false, 'Stale', markRefused('externalEditConflict', false)],
  ])('says %s', async (_, recordUnread, tag, said) => {
    jest.useFakeTimers();
    mockSpace.bookSummary.mockResolvedValueOnce(JSON.stringify({ ...book, publishedOn: null, changed: [], recordUnread }));
    const tree = await draw(<PublishWork work="guide" onClose={jest.fn()} />);
    await press(tree, 'book-save');
    mockSpace.markBookPublished.mockReturnValueOnce({ tag });
    await press(tree, 'book-mark');
    expect(words(tree)).toContain(said);
    expect(words(tree)).not.toContain(bookCopy.unread);
    jest.useRealTimers();
  });

  it('E156 · says that the last publication cannot be read, and not that there was none', async () => {
    mockSpace.bookSummary.mockResolvedValueOnce(JSON.stringify({ ...book, publishedOn: null, changed: [], recordUnread: true }));
    const tree = await draw(<PublishWork work="guide" onClose={jest.fn()} />);
    expect(words(tree)).toContain(bookCopy.unreadRecord);
  });

  it('E157 · says what she changed since it was published, and offers to see it and publish again', async () => {
    const tree = await draw(<SinceLine work="guide" />);
    expect(words(tree)).toContain('1.1 La harina · 2.3 El horno');
    await press(tree, 'since-see');
    expect(mockSpace.bookChanges).toHaveBeenCalledWith('guide');
  });
});
