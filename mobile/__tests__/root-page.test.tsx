// The page of a root and the templates on the iPhone and the iPad, by what is shown and pressed (E133–E148).
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import type { PropertyView, RootCatalogue } from '@engine/bindings';
import { rootsList } from '../src/features/roots/roots-list';
import { ActionSheetIOS, AppState, TextInput } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { joinedLines } from '@ui/rules/roots/root-page';
import { openRoot } from '../src/space/routes';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import { markFresh } from '../src/features/roots/page/fresh';
import { fakeSpace, IRIS, NORA } from '../jest/root-fake';
import view from './payloads/work-tidewater.json';

let mockFake = fakeSpace();
let mockWidth = 393;
let mockParams: Record<string, string> = {};
const mockPush = jest.fn();
const PART = 'branches/ep4-the-storm/ch-07-iris/part-1.md';

jest.mock('expo-file-system', () => require('../jest/files-fake').files);
jest.mock('react-native-webview', () => ({ WebView: (props: Record<string, unknown>) => require('react').createElement('WebViewShown', props) }));
jest.mock('expo-router', () => ({
  useFocusEffect: () => undefined,
  router: { navigate: jest.fn(), push: (...args: unknown[]) => mockPush(...args), back: jest.fn(), setParams: (params: Record<string, string>) => (mockParams = { ...mockParams, ...params }), canGoBack: () => true },
  useLocalSearchParams: () => mockParams,
}));
jest.mock('../src/space/space-context', () => ({
  useSpace: () => ({ space: mockFake.space, reading: mockReading, current: { id: 'tidewater', title: 'Tidewater' }, reload: jest.fn() }),
}));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: null }) }));
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ standing: 'ready', queue: [], client: {}, refresh: jest.fn(), flush: jest.fn(), onSent: () => () => undefined }) }));
jest.mock('../src/features/roots/RootChat', () => ({ RootChat: () => null }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: 852, scale: 2, fontScale: 1 }),
}));
const mockReading = { works: [{ id: 'tidewater', title: 'Tidewater' }], views: { tidewater: view }, resumes: {} };

const { NewRoot } = require('../src/features/roots/NewRoot') as typeof import('../src/features/roots/NewRoot');
const { NoteWeb } = require('../src/editor/NoteWeb') as typeof import('../src/editor/NoteWeb');
const { disk, fault } = require('../jest/files-fake') as typeof import('../jest/files-fake');
const { LeavingKeeper } = require('../src/space/leaving') as typeof import('../src/space/leaving');
const { RootPage } = require('../src/features/roots/RootPage') as typeof import('../src/features/roots/RootPage');
const { Templates } = require('../src/features/roots/templates/Templates') as typeof import('../src/features/roots/templates/Templates');

type Tree = renderer.ReactTestRenderer;
const wrap = (child: React.ReactElement) => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>{child}</KimenThemeProvider>
  </SafeAreaProvider>
);
function draw(screen: React.ReactElement): Tree {
  let tree!: Tree;
  act(() => void (tree = renderer.create(wrap(screen))));
  return tree;
}
const settle = () => act(async () => undefined);
const byId = (tree: Tree, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string');
const press = async (tree: Tree, id: string) => {
  const found = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function' && !node.props.disabled)[0];
  expect(found).toBeDefined();
  await act(async () => void found!.props.onPress());
};
const type = async (tree: Tree, id: string, words: string) => {
  const field = tree.root.findAll((node) => node.props.testID === id && node.type === TextInput)[0];
  expect(field).toBeDefined();
  await act(async () => void field!.props.onChangeText(words));
  await act(async () => void field!.props.onBlur?.());
};
type Drawn = renderer.ReactTestRendererJSON | string;
/** Everything written on the screen, each text on its own line. */
const said = (node: Drawn | Drawn[] | null): string => {
  if (node === null) return '';
  if (typeof node === 'string') return node;
  if (Array.isArray(node)) return node.map(said).join('\n');
  const inside = (node.children ?? []).map(said);
  return node.type === 'Text' ? inside.join('') : inside.filter(Boolean).join('\n');
};
const words = (tree: Tree) => said(tree.toJSON());
const lastWrite = (method: string) => mockFake.writes.filter((one) => one.method === method).at(-1)?.args;

const property = (name: string, holds: string, values: Partial<PropertyView['values'][number]>[] = []): PropertyView => ({
  name,
  holds,
  options: [],
  values: values.map((value) => ({ words: [], since: null, source: null, of: null, who: null, ...value })),
});

beforeEach(() => {
  mockFake = fakeSpace();
  mockWidth = 393;
  mockParams = { work: 'tidewater', root: NORA };
  mockPush.mockClear();
});

test('E148 · a tap on a property raises its detail in a sheet, and what she writes is saved on the revision she read', async () => {
  const tree = draw(<RootPage />);
  expect(words(tree)).toContain('19 años');
  await press(tree, 'property-Edad');
  expect(byId(tree, 'property-sheet').length).toBeGreaterThan(0);
  expect(byId(tree, 'since-0').length).toBeGreaterThan(0);
  await type(tree, 'value-text', '20 años');
  expect(lastWrite('changeRootProperty')).toEqual(['r1', { kind: 'put', name: 'Edad', value: expect.objectContaining({ words: ['20 años'] }) }]);
  expect(words(tree)).toContain('20 años');
});

test('a name of the root is taken off with the button of its chip', async () => {
  const tree = draw(<RootPage />);
  expect(byId(tree, 'drop-alias-Nora Vance').length).toBeGreaterThan(0);
  await press(tree, 'drop-alias-Nora Vance');
  expect(lastWrite('removeRootAlias')).toEqual([NORA, 'Nora Vance']);
  expect(byId(tree, 'drop-alias-Nora Vance')).toHaveLength(0);
});

test('E148 · on the iPad the detail stands at the right of the page', async () => {
  mockWidth = 1180;
  const tree = draw(<RootPage />);
  await press(tree, 'property-Edad');
  expect(byId(tree, 'property-sheet').length).toBeGreaterThan(0);
  expect(tree.root.findAll((node) => node.props.accessibilityViewIsModal === true)).toHaveLength(0);
});

test('E135 · a property of the template is added from those the root does not have', async () => {
  const tree = draw(<RootPage />);
  await press(tree, 'add-property-row');
  await press(tree, 'offer-Cómo habla');
  expect(mockFake.writes[0]?.args).toEqual(['r1', { kind: 'add', name: 'Cómo habla', holds: 'text' }]);
  expect(byId(tree, 'property-Cómo habla').length).toBeGreaterThan(0);
});

test('E134 · a root made a moment ago shows empty what its template marks, and the next time it waits to be added', async () => {
  mockParams = { work: 'tidewater', root: NORA };
  markFresh('tidewater', NORA);
  const made = draw(<RootPage />);
  await settle();
  expect(words(made)).toContain('Cómo habla');
  act(() => made.unmount());
  const later = draw(<RootPage />);
  await settle();
  expect(words(later)).not.toContain('Cómo habla');
});

test('E136 · a property of her own is made only here, and a name already used offers to go to it', async () => {
  const tree = draw(<RootPage />);
  await press(tree, 'add-property-row');
  await type(tree, 'property-search', 'edad');
  expect(byId(tree, 'go-to').length).toBeGreaterThan(0);
  await type(tree, 'property-search', 'coartada');
  await press(tree, 'create-property');
  await press(tree, 'holds-list');
  await press(tree, 'new-confirm');
  expect(mockFake.writes.map((one) => one.method)).toEqual(['changeRootProperty']);
  expect(lastWrite('changeRootProperty')?.[1]).toEqual({ kind: 'add', name: 'Coartada', holds: 'list' });
});

test.each([393, 1180])('E162 · «Ponerle fecha» opens the property each time she asks, also over the page that is already open, at %i points', async (width) => {
  mockWidth = width;
  const tree = draw(<RootPage />);
  const ask = () => {
    openRoot('tidewater', NORA, 'Cómo habla');
    mockParams = (mockPush.mock.lastCall as [{ params: Record<string, string> }])[0].params;
    act(() => tree.update(wrap(<RootPage />)));
  };
  for (let times = 0; times < 2; times += 1) {
    ask();
    expect(byId(tree, 'property-sheet').length).toBeGreaterThan(0);
    await press(tree, 'property-sheet-close');
    expect(byId(tree, 'property-sheet')).toHaveLength(0);
  }
});

test('E162 · «Ponerle fecha» opens the property that says nothing yet, and writes nothing until she does', () => {
  mockParams = { work: 'tidewater', root: NORA, property: 'Cómo habla' };
  const tree = draw(<RootPage />);
  expect(byId(tree, 'property-sheet').length).toBeGreaterThan(0);
  expect(mockFake.writes).toEqual([]);
});

test('E138 · a value changes from a part on and says what was before', async () => {
  mockFake = fakeSpace({ properties: [property('Edad', 'text', [{ words: ['19 años'] }])] });
  const tree = draw(<RootPage />);
  await press(tree, 'property-Edad');
  await press(tree, 'change-later');
  await press(tree, 'since-new');
  // Its chapter is not the last one: the rest of the tree is one press further.
  await press(tree, 'since-to-more');
  await press(tree, `since-to-${PART}`);
  await type(tree, 'value-text', '20 años');
  expect(lastWrite('changeRootProperty')?.[1]).toMatchObject({ kind: 'put', value: { words: ['20 años'], since: expect.stringContaining('ch-07-iris') } });
  expect(words(tree)).toContain('antes, 19 años');
  // «Cómo cambia» lists it from that part.
  expect(byId(tree, 'card-changes').length).toBeGreaterThan(0);
});

test('a new value put where another already holds from asks which stays, as on the Mac', async () => {
  mockFake = fakeSpace({ properties: [property('Edad', 'text', [{ words: ['19 años'] }])] });
  const tree = draw(<RootPage />);
  await press(tree, 'property-Edad');
  await press(tree, 'change-later');
  await press(tree, 'since-new');
  await press(tree, 'since-to-always');
  expect(byId(tree, 'since-clash').length).toBeGreaterThan(0);
  // «Cambiar ese»: the new one goes, and the one that holds is there to write on.
  await press(tree, 'clash-change');
  expect(byId(tree, 'since-clash')).toHaveLength(0);
  expect(byId(tree, 'value-new')).toHaveLength(0);
  expect(mockFake.writes).toEqual([]);
});

test('E140 · a value from a part that is gone stays, says so and waits for her to choose', async () => {
  // The first text of this work is of a type of its own, a «víspera»: the word is still the species'.
  expect((view.nodes as { container: boolean; level: { noun: string } }[]).find((node) => !node.container)?.level.noun).toBe('víspera');
  mockFake = fakeSpace({ properties: [property('Edad', 'text', [{ words: ['19 años'], since: '../../branches/gone/part.md' }])] });
  const tree = draw(<RootPage />);
  await press(tree, 'property-Edad');
  expect(words(tree)).toContain('Desde una parte que ya no está');
  // «Desde cuándo» opens as a step of the sheet (iPhoneRaizDesdeElegir).
  expect(byId(tree, 'since-choices')).toHaveLength(0);
  await press(tree, 'since-0');
  expect(byId(tree, 'since-choices').length).toBeGreaterThan(0);
  expect(mockFake.writes).toEqual([]);
});

test('E141 · two roots are connected with a label, and no other root is made', async () => {
  const tree = draw(<RootPage />);
  await press(tree, 'connect');
  await press(tree, `pick-${IRIS}`);
  await type(tree, 'connect-label', 'vecinas');
  await press(tree, 'connect-confirm');
  expect(lastWrite('changeRootProperty')?.[1]).toEqual({ kind: 'connect', with: './iris.md', label: 'vecinas', since: null });
  expect(mockFake.writes.map((one) => one.method)).toEqual(['changeRootProperty']);
  expect(words(tree)).toContain('vecinas');
});

test('E137 · a root a property names is one line of «Conexiones», with the property as its note', () => {
  const roots = [{ id: IRIS, name: 'Iris' }];
  expect(joinedLines({ relations: [], plain: [], linked: [{ from: IRIS, property: 'Quién la canta' }], roots })).toEqual([
    { id: IRIS, name: 'Iris', relationId: null, label: null, plain: [], properties: ['Quién la canta'] },
  ]);
});

test('E142 · «Quién lo sabe» says who and since when, and a change writes that person', async () => {
  mockFake = fakeSpace({ properties: [property('Quién lo sabe', 'who-knows', [{ words: ['suspects'], who: './iris.md' }])] });
  const tree = draw(<RootPage />);
  await press(tree, 'property-Quién lo sabe');
  expect(words(tree)).toContain('lo sospecha');
  await press(tree, 'knower-./iris.md');
  await press(tree, 'state-knows');
  expect(lastWrite('changeRootProperty')?.[1]).toMatchObject({ kind: 'put', value: { who: './iris.md', words: ['knows'] } });
});

test('E143 · another template says first what the root gains and keeps, and can be taken back', async () => {
  const sheet = jest.spyOn(ActionSheetIOS, 'showActionSheetWithOptions').mockImplementation((_, choose) => choose(1));
  const tree = draw(<RootPage />);
  await press(tree, 'root-more');
  await press(tree, 'template-chip-Place');
  expect(words(tree)).toContain('Cambiar a ');
  expect(words(tree)).toContain('Dónde está');
  expect(words(tree)).toContain('Conserva todo lo escrito.');
  expect(mockFake.writes).toEqual([]);
  await press(tree, 'switch-confirm');
  expect(lastWrite('changeRootTemplate')).toEqual(['tidewater', NORA, 'Place']);
  await press(tree, 'toast-undo');
  expect(lastWrite('undoTemplateChange')).toEqual(['tidewater']);
  sheet.mockRestore();
});

test('E147 · a root of a template the work does not know offers one, and what is not understood is shown and not touched', async () => {
  mockFake = fakeSpace({ unknownTemplate: true, properties: [property('Rumbo', 'compass', [{ words: ['norte'] }])] });
  const tree = draw(<RootPage />);
  expect(words(tree)).toContain('No sabemos qué plantilla usa');
  expect(byId(tree, 'choose-template').length).toBeGreaterThan(0);
  expect(words(tree)).toContain('norte');
  await press(tree, 'property-Rumbo');
  const field = tree.root.findAll((node) => node.props.testID === 'value-text' && node.type === TextInput)[0];
  expect(field?.props.editable).toBe(false);
  expect(mockFake.writes).toEqual([]);
});

test('E147 · a change the file refuses because it moved on waits beside what it says: nothing she wrote is lost', async () => {
  mockFake = fakeSpace({ properties: [property('Edad', 'text', [{ words: ['19 años'] }])] });
  const tree = draw(<RootPage />);
  await press(tree, 'property-Edad');
  mockFake.elsewhere([property('Edad', 'text', [{ words: ['treinta'] }])]);
  await type(tree, 'value-text', 'veinte');
  expect(words(tree)).toContain('El archivo ha cambiado fuera de Vivarium');
  expect(words(tree)).toContain('Edad · veinte');
  expect(mockFake.state.properties[0]?.values[0]?.words).toEqual(['treinta']);
  await press(tree, 'discard');
  expect(byId(tree, 'root-issue')).toHaveLength(0);
});

test('P6 · a property is taken out with «Deshacer»', async () => {
  const tree = draw(<RootPage />);
  await press(tree, 'property-Edad');
  await press(tree, 'remove-property');
  expect(lastWrite('removeRootProperty')).toEqual(['r1', 'Edad']);
  expect(words(tree)).toContain('quitada de');
  await press(tree, 'toast-undo');
  expect(lastWrite('undoRootRemoval')).toEqual(['tidewater', 'u1']);
});

describe('Plantillas', () => {
  beforeEach(() => {
    mockParams = { work: 'tidewater', template: 'Character' };
  });

  it('E144 · a property is taken out of the template and she is told where it stays', async () => {
    const tree = draw(<Templates />);
    await press(tree, 'place-Edad');
    await press(tree, 'remove-template-property');
    expect(lastWrite('removeTemplateProperty')).toEqual(['tidewater', 'Character', 'Edad']);
    expect(words(tree)).toContain('Se queda en las 3 raíces que la tienen');
  });

  it('E145 · changing what a property holds says how many link by themselves and changes nothing until she accepts', async () => {
    const tree = draw(<Templates />);
    await press(tree, 'place-Edad');
    await press(tree, 'holds-root');
    expect(words(tree)).toContain('2 se enlazan solas');
    expect(mockFake.writes).toEqual([]);
    await press(tree, 'dialog-confirm');
    expect(lastWrite('changeTemplateHolds')).toEqual(['tidewater', 'Character', 'Edad', 'root']);
  });

  it('E146 · a template is made as a copy, and removing one asks and can be taken back', async () => {
    const sheet = draw(<Templates />);
    await press(sheet, 'duplicate');
    await press(sheet, 'dialog-confirm');
    expect(lastWrite('createTemplate')).toEqual(['tidewater', 'Personaje 2', '', 'Character']);
    await press(sheet, 'template-more');
    await press(sheet, 'menu-delete');
    await press(sheet, 'dialog-confirm');
    expect(lastWrite('deleteTemplate')).toEqual(['tidewater', 'Character']);
    await press(sheet, 'toast-undo');
    expect(lastWrite('undoTemplateChange')).toEqual(['tidewater']);
  });

  it('E148 · she adds a property to a template as on the Mac', async () => {
    const tree = draw(<Templates />);
    await press(tree, 'template-add-property');
    expect(lastWrite('addTemplateProperty')?.[2]).toBe(JSON.stringify({ name: 'Propiedad nueva', holds: 'text', shownAtCreation: false }));
  });
});

/** What the editor's page tells when she writes. */
const written = async (tree: Tree, words: string) => {
  const editor = tree.root.findByType(NoteWeb);
  editor.props.note();
  const block = { kind: 'paragraph' as const, id: 'b0', runs: [{ text: words }] };
  await act(async () => void editor.props.onPlace(0, [block], [block]));
};

test('P6 · the free text of a root is written on the phone and saved by the engine as she leaves it', async () => {
  disk.clear();
  const tree = draw(<RootPage />);
  await press(tree, 'root-prose');
  await written(tree, 'Vuelve al faro.');
  expect([...disk.values()].join()).toContain('Vuelve al faro.');
  expect(lastWrite('saveRootText')).toBeUndefined();
  await press(tree, 'root-writing-close');
  expect(lastWrite('saveRootText')).toEqual([NORA, expect.any(String), [expect.objectContaining({ id: 'b0' })]]);
  expect([...disk.values()].join()).not.toContain('Vuelve al faro.');
});

test('P6 · text she is writing goes to its file as the app leaves the screen', async () => {
  disk.clear();
  const listen = jest.spyOn(AppState, 'addEventListener').mockReturnValue({ remove: jest.fn() } as never);
  const tree = draw(<><LeavingKeeper /><RootPage /></>);
  await press(tree, 'root-prose');
  await written(tree, 'Vuelve al faro.');
  await act(async () => listen.mock.calls.forEach(([, changed]) => (changed as (state: string) => void)('inactive')));
  expect(lastWrite('saveRootText')).toEqual([NORA, expect.any(String), [expect.objectContaining({ id: 'b0' })]]);
  listen.mockRestore();
});

test('P6 · text the device has no room to hold is written all the same, and never taken as written', async () => {
  disk.clear();
  const tree = draw(<RootPage />);
  await press(tree, 'root-prose');
  fault.at = 'write';
  await written(tree, 'Vuelve al faro.');
  await press(tree, 'root-writing-close');
  fault.at = null;
  expect(lastWrite('saveRootText')).toEqual([NORA, expect.any(String), [expect.objectContaining({ id: 'b0' })]]);
});

test('P6 · text whose file moved on waits, is shown, is kept by the device and goes only when she says', async () => {
  disk.clear();
  mockFake.state.textMoved = true;
  let tree = draw(<RootPage />);
  await press(tree, 'root-prose');
  await written(tree, 'Vuelve al faro.');
  await press(tree, 'root-writing-close');
  expect(words(tree)).toContain('El archivo ha cambiado fuera de Vivarium. Tus cambios siguen aquí.');
  expect(words(tree)).toContain('Vuelve al faro.');
  act(() => tree.unmount());
  tree = draw(<RootPage />);
  expect(words(tree)).toContain('Vuelve al faro.');
  await press(tree, 'discard-text');
  expect(words(tree)).not.toContain('Vuelve al faro.');
  expect([...disk.values()].join()).not.toContain('Vuelve al faro.');
});

test('P11 · a connection says every label with since when and the scenes the two share, and changes from a later moment', async () => {
  const [from, to] = ['../../branches/ep1-first-tide/ch-01-nora/part-1.md', PART.replace(/^/, '../../')];
  mockFake.state.connections = [{ with: 'iris.md', labels: [{ value: 'hermanas', since: null, branch: from as never }, { value: 'ya no se hablan', since: to, branch: null as never }] }];
  const tree = draw(<RootPage />);
  await press(tree, `connection-${IRIS}`);
  expect(words(tree)).toContain('hermanas');
  expect(words(tree)).toContain('ya no se hablan');
  expect(words(tree)).toContain('Escenas juntas');
  await press(tree, 'connection-change');
  expect(byId(tree, 'connect-panel').length).toBeGreaterThan(0);
  await type(tree, 'connect-label', 'vuelven a hablarse');
  await press(tree, 'connect-confirm');
  expect(lastWrite('changeRootProperty')?.[1]).toMatchObject({ kind: 'connect', with: expect.stringContaining('iris.md'), label: 'vuelven a hablarse' });
});

test('P6 · properties that cannot be read are counted and shown as text, with nothing that writes them', async () => {
  mockFake = fakeSpace();
  mockFake.state.unread = ['name: Rumbo\n  values: norte', 'holds: nada'];
  const tree = draw(<RootPage />);
  expect(words(tree)).toContain('Dos propiedades no se entienden');
  expect(words(tree)).not.toContain('values: norte');
  await press(tree, 'unread-show');
  expect(words(tree)).toContain('values: norte');
  expect(words(tree)).not.toContain('Abrir el archivo');
  expect(mockFake.writes).toEqual([]);
});

test('iPadRaiz · with room the page stands in two columns, and a detail takes the place of the second', async () => {
  mockWidth = 1180;
  const tree = draw(<RootPage />);
  expect(byId(tree, 'root-side').length).toBeGreaterThan(0);
  await press(tree, 'property-Edad');
  expect(byId(tree, 'root-side')).toHaveLength(0);
  expect(byId(tree, 'card-connections').length).toBeGreaterThan(0);
  mockWidth = 834;
  expect(byId(draw(<RootPage />), 'root-side')).toHaveLength(0);
});

test('P26 · «Nuevo grupo» asks for the type and the name, and the list shows the group as just made', async () => {
  const tree = draw(<NewRoot work="tidewater" visible onClose={jest.fn()} onCreated={jest.fn()} />);
  await press(tree, 'new-group');
  await press(tree, 'group-type-Character');
  await type(tree, 'rename-field', 'Faro');
  await press(tree, 'rename-save');
  expect(lastWrite('createRootGroup')).toEqual(['tidewater', 'Character', 'Faro']);

  const catalogue = JSON.parse(mockFake.space.roots()) as RootCatalogue;
  const row = rootsList({ ...catalogue, groups: [{ id: 'roots/characters/faro', typeId: 'Character', name: 'Faro' }] }).types.find((one) => one.id === 'Character');
  expect(row?.groups).toEqual([{ id: 'roots/characters/faro', name: 'Faro', roots: [] }]);
});
