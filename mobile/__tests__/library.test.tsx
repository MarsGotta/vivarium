// The library on the phone and the tablet (P2, P4; E78–E80): the five states and their order, putting a tree away and taking it
// back, its sheet, «Eliminar…» with and without the Mac, and what «Añadir árbol» lists.
import type { FolderOffer, WorkSummary } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { library } from '../src/model/copy';
import { askToTrash, stayedBecause } from '../src/model/library-client';
import { offered, shelfOf } from '../src/model/library';
import { worksOf, parseStatus } from '../src/model/payload';
import type { Reading } from '../src/model/reading';
import { Library } from '../src/screens/Library';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import offers from './payloads/folder-offers.json';
import status from './payloads/space-status.json';

let mockWidth = 393;
let mockReading: Reading;
let mockOrder = 'recent';
const mockPush = jest.fn();
const mockReload = jest.fn();
const mockTrash = jest.fn<Promise<string>, [unknown, string]>();
let mockLinks: readonly unknown[] | null = [{}];
const mockSpace = {
  libraryOrder: jest.fn((next?: string) => {
    mockOrder = next ?? mockOrder;
    return JSON.stringify(mockOrder);
  }),
  setTreeState: jest.fn(),
  archiveTree: jest.fn(),
  renameTree: jest.fn(),
  folderOffers: jest.fn<Promise<string>, []>(),
  trashTreeOnMac: (link: unknown, id: string) => mockTrash(link, id),
  newTreeOptions: () => JSON.stringify({ kinds: [], drafts: [] }),
};
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: mockReading, failure: null, choose: jest.fn(), reload: mockReload }) }));
jest.mock('../src/lib/hub-context', () => ({ useHub: () => ({ mac: null }) }));
jest.mock('../src/lib/mac-links', () => ({ linksFor: () => Promise.resolve(mockLinks) }));
jest.mock('../src/lib/use-sync', () => ({ useSync: () => ({ state: { conflicts: [] }, running: false, progress: null }) }));
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: (...args: unknown[]) => mockPush(...args) } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: 852, scale: 3, fontScale: 1 }),
}));

const [base] = worksOf(parseStatus(JSON.stringify(status)));

function work(id: string, over: Partial<WorkSummary>): WorkSummary {
  if (!base) throw new Error('a work expected');
  return { ...base, id, title: id, state: null, archived: false, archivedOn: null, missing: false, begun: false, followed: null, openedAt: null, ...over };
}

const TREES = [
  work('mareas', { title: 'Mareas', state: 'writing', openedAt: 500 }),
  work('cuentos', { title: 'Cuentos', state: 'paused', openedAt: 400 }),
  work('faro', { title: 'El faro', begun: true, openedAt: 300 }),
  work('cartas', { title: 'Cartas', state: 'finished', archived: true, archivedOn: '2026-12-02' }),
];

function reading(works: readonly WorkSummary[]): Reading {
  return { status: parseStatus(JSON.stringify(status)), works, views: {}, resumes: {}, author: 'lia-montero' } as Reading;
}

let drawn: renderer.ReactTestRenderer;
function draw(works: readonly WorkSummary[] = TREES): void {
  mockReading = reading(works);
  act(() => {
    drawn = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>
          <Library />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
}

const byId = (id: string) => drawn.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string');
const has = (id: string) => byId(id).length > 0;
const press = (id: string, event: object = { nativeEvent: { pageX: 300, pageY: 200 } }) => {
  const [node] = byId(id);
  if (!node) throw new Error(`nothing called ${id}`);
  act(() => (node.props.onPress ?? node.props.onClick ?? node.props.work)(event));
};
const words = () => drawn.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''));
const settle = () => act(async () => new Promise((done) => setImmediate(done)));
const rows = () => [...new Set(drawn.root.findAll((node) => /^tree-(mareas|cuentos|faro|cartas)$/.test(String(node.props.testID))).map((node) => String(node.props.testID).slice(5)))];

beforeEach(() => {
  mockWidth = 393;
  mockOrder = 'recent';
  mockLinks = [{}];
  jest.clearAllMocks();
});
afterEach(() => act(() => drawn?.unmount()));

describe('what the library lists', () => {
  it('keeps the ones she put away apart, and the one in progress apart on the iPad only while the last used come first', () => {
    expect(shelfOf(TREES, 'recent', false).trees.map((each) => each.id)).toEqual(['mareas', 'cuentos', 'faro']);
    expect(shelfOf(TREES, 'recent', false).archived.map((each) => each.id)).toEqual(['cartas']);
    expect(shelfOf(TREES, 'name', true).featured).toBeNull();
    expect(shelfOf(TREES, 'state', false).groups.map((group) => group.state)).toEqual(['writing', 'idea', 'paused']);
  });

  it('lists only the folders this device can do something with', () => {
    const tree: FolderOffer = { ...(offers as FolderOffer[])[0]!, folder: 'faro', can: 'tree' };
    const texts: FolderOffer = { ...tree, folder: 'textos', can: 'import', whole: false };
    expect(offered([...(offers as FolderOffer[]), tree, texts]).map((each) => each.folder)).toEqual(['cuaderno-azul', 'recetas-y-notas']);
  });
});

describe('E78: what each tree is at, on the iPhone', () => {
  it('says it on each row, proposes the next one without setting it, and groups by state when she asks', () => {
    draw();
    expect(rows()).toEqual(['mareas', 'cuentos', 'faro']);
    expect(words()).toEqual(expect.arrayContaining(['En curso', 'En pausa', 'Idea', es.library.begun, es.library.begunAction]));
    expect(mockSpace.setTreeState).not.toHaveBeenCalled();
    press('begin-faro');
    expect(mockSpace.setTreeState).toHaveBeenLastCalledWith('faro', 'writing');
    press('order');
    press('order-state');
    expect(mockSpace.libraryOrder).toHaveBeenLastCalledWith('state');
    expect(rows()).toEqual(['mareas', 'faro', 'cuentos']);
  });

  it('remembers the order she chose last', () => {
    mockOrder = 'name';
    draw();
    expect(rows()).toEqual(['cuentos', 'faro', 'mareas']);
  });

  it('changes a state from the sheet, and takes it back with «Deshacer»', () => {
    draw();
    press('tree-more-cuentos');
    expect(byId('state-paused').some((node) => node.props.accessibilityState?.checked)).toBe(true);
    press('state-finished');
    expect(mockSpace.setTreeState).toHaveBeenLastCalledWith('cuentos', 'finished');
    expect(words()).toContain('«Cuentos», Terminado');
    expect(has('tree-sheet')).toBe(false);
    press('notice-action');
    expect(mockSpace.setTreeState).toHaveBeenLastCalledWith('cuentos', 'paused');
  });

  it('renames from the sheet, and keeps the field open on an empty name', () => {
    draw();
    press('tree-more-mareas');
    press('tree-rename');
    act(() => byId('rename-field')[0]?.props.onChangeText('  '));
    press('rename-save');
    expect(words()).toContain(es.editableTitle.empty);
    expect(mockSpace.renameTree).not.toHaveBeenCalled();
    act(() => byId('rename-field')[0]?.props.onChangeText('Las mareas'));
    press('rename-save');
    expect(mockSpace.renameTree).toHaveBeenCalledWith('mareas', 'Las mareas');
    expect(has('rename-dialog')).toBe(false);
  });
});

describe('E79: putting a tree away, and deleting it', () => {
  it('archives without asking, says it and takes it back', () => {
    draw();
    press('tree-more-mareas');
    press('tree-archive');
    expect(mockSpace.archiveTree).toHaveBeenLastCalledWith('mareas', true, undefined);
    expect(words()).toContain('«Mareas» archivado');
    press('notice-action');
    expect(mockSpace.archiveTree).toHaveBeenLastCalledWith('mareas', false, undefined);
  });

  it('lists the archived ones with their day, recovers one and takes the recovery back to the same day', () => {
    draw();
    press('which-archived');
    expect(words()).toEqual(expect.arrayContaining([es.library.archivedNote, 'Cartas', 'Archivado el 2 dic']));
    press('recover-cartas');
    expect(mockSpace.archiveTree).toHaveBeenLastCalledWith('cartas', false, undefined);
    press('notice-action');
    expect(mockSpace.archiveTree).toHaveBeenLastCalledWith('cartas', true, '2026-12-02');
  });

  it('says so when nothing is archived', () => {
    draw(TREES.slice(0, 2));
    press('which-archived');
    expect(has('none-archived')).toBe(true);
    expect(words()).toContain(es.library.noneArchived);
  });

  async function remove(): Promise<void> {
    draw();
    press('tree-more-cuentos');
    press('tree-remove');
    expect(words()).toContain('¿Eliminar «Cuentos»?');
    expect(mockTrash).not.toHaveBeenCalled();
    await act(async () => {
      await byId('removal-confirm')[0]?.props.work();
    });
    await settle();
  }

  it('asks the Mac, and says it is in the Trash once it is', async () => {
    mockTrash.mockResolvedValue('done');
    await remove();
    expect(mockTrash).toHaveBeenCalledWith({}, 'cuentos');
    expect(has('removal-dialog')).toBe(false);
    expect(words()).toContain('«Cuentos» está en la Papelera');
    expect(mockReload).toHaveBeenCalled();
  });

  it('without the Mac says why and changes nothing', async () => {
    mockLinks = null;
    await remove();
    expect(mockTrash).not.toHaveBeenCalled();
    expect(words()).toEqual(expect.arrayContaining(['«Cuentos» sigue en su sitio', library.away]));
    expect(mockSpace.archiveTree).not.toHaveBeenCalled();
  });

  it('tries each address, and keeps the Mac’s reason', async () => {
    const unreachable = new Error('Unreachable');
    const space = { trashTreeOnMac: jest.fn().mockRejectedValueOnce(unreachable).mockResolvedValueOnce('open') };
    await expect(askToTrash(space, () => Promise.resolve([{}, {}] as never), 'cuentos')).resolves.toBe('open');
    space.trashTreeOnMac.mockRejectedValue(unreachable);
    await expect(askToTrash(space, () => Promise.resolve([{}] as never), 'cuentos')).resolves.toBe('away');
    expect(stayedBecause('open')).toBe(es.library.removal.held);
    expect(stayedBecause('busy')).toBe(es.library.removal.working);
    expect(stayedBecause('conflict', 2)).toBe('Hay que elegir en 2 textos');
  });
});

describe('E80: «Añadir árbol»', () => {
  async function add(): Promise<void> {
    draw();
    press('bring-tree');
    await settle();
  }

  it('looks first, then says what each folder is; one it cannot import cannot be chosen', async () => {
    let answer: (json: string) => void = () => undefined;
    mockSpace.folderOffers.mockReturnValue(new Promise((done) => (answer = done)));
    draw();
    press('bring-tree');
    expect(has('add-looking')).toBe(true);
    await act(async () => answer(JSON.stringify(offers)));
    expect(words()).toContain(fill(es.library.add.found.many, { n: '2' }));
    expect(byId('folder-recetas-y-notas')[0]?.props.disabled).toBe(true);
    expect(byId('folder-cuaderno-azul')[0]?.props.accessibilityState.checked).toBe(true);
    expect(words()).toContain(es.library.add.note.import);
    press('add-go');
    expect(mockPush).toHaveBeenLastCalledWith({ pathname: '/traer', params: { folder: 'cuaderno-azul' } });
  });

  it('says when there is nothing new, and still offers another folder', async () => {
    mockSpace.folderOffers.mockResolvedValue('[]');
    await add();
    expect(words()).toEqual(expect.arrayContaining([es.library.add.nothing, es.library.add.nothingNote]));
    expect(byId('add-go')[0]?.props.disabled).toBe(true);
    press('add-other');
    expect(mockPush).toHaveBeenLastCalledWith({ pathname: '/traer', params: { pick: '1' } });
  });

  it('says when it could not look', async () => {
    mockSpace.folderOffers.mockRejectedValue(new Error('no'));
    await add();
    expect(words()).toContain(es.library.add.failed);
    expect(has('add-retry')).toBe(true);
  });
});

describe('the iPad’s library (iPadBiblioteca)', () => {
  beforeEach(() => {
    mockWidth = 1180;
  });

  it('draws «Seguir escribiendo» over the cards, with the archived count and the order in words', () => {
    draw();
    expect(has('featured')).toBe(true);
    expect(rows()).toEqual(['mareas', 'cuentos', 'faro']);
    expect(words()).toEqual(expect.arrayContaining(['lia-montero', es.library.continueHeading, 'Archivados · 1', 'Ordenar: último uso']));
    press('library-settings');
    expect(mockPush).toHaveBeenLastCalledWith('/ajustes');
  });

  it('opens the states from a card’s state and the actions from its «…»', () => {
    draw();
    press('tree-state-cuentos');
    press('state-writing');
    expect(mockSpace.setTreeState).toHaveBeenLastCalledWith('cuentos', 'writing');
    press('tree-more-faro');
    expect(has('tree-menu')).toBe(true);
    press('tree-archive');
    expect(mockSpace.archiveTree).toHaveBeenLastCalledWith('faro', true, undefined);
  });
});
