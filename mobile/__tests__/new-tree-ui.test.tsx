// «Nuevo árbol» as the author sees it, drawn from the engine's payloads with the bridge replaced at its edge: the conversation with
// the reply, its line and its roots; the iPhone's card and the iPad's «Lo que va saliendo»; a turn waiting for the Mac; the turn
// sent to the Mac through the queue, after the conversation was kept; and «Cancelar», which keeps an empty conversation nowhere.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { KitChoice, NewTreeOptions, TreeDraft } from '@engine/bindings';

import type { Queued, Standing } from '../src/features/team/ai';
import { useNewTree, type NewTreeController } from '../src/features/library/new-tree/use-new-tree';
import { NewTree } from '../src/features/library/new-tree/NewTree';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import answeredPayload from './payloads/new-tree/answered.json';
import optionsPayload from './payloads/new-tree/options.json';
import { FreeTree } from '../src/features/library/new-tree/free-tree';
import queuedPayload from './payloads/new-tree/queued.json';

const answered = answeredPayload as unknown as TreeDraft;
let mockOptions: NewTreeOptions = optionsPayload as unknown as NewTreeOptions;
let mockParams: Record<string, string> = {};
let mockQueue: Queued[] = [];
let mockStanding: Standing = 'ready';
let mockWidth = 393;
const mockSaved: string[] = [];
const mockSubmit = jest.fn(async () => ({ kind: 'waiting' as const }));
const mockBack = jest.fn();

jest.mock('expo-router', () => ({
  useFocusEffect: () => undefined,
  router: { back: (...args: unknown[]) => mockBack(...args), canGoBack: () => true, replace: jest.fn(), push: jest.fn(), navigate: jest.fn() },
  useLocalSearchParams: () => mockParams,
}));
// The bridge's space is one object for the app's life, as the provider keeps it.
const mockSpace = {
  newTreeOptions: () => JSON.stringify(mockOptions),
  newTreeOutline: (kit: string) => kit === 'long-form-narrative',
  saveTreeDraft: (json: string) => mockSaved.push(json),
  discardTreeDraft: jest.fn(),
  createTree: jest.fn(() => '{}'),
};
const mockSpaceState = { space: mockSpace, reading: null, reload: jest.fn() };
const mockClient = { submit: mockSubmit, discard: jest.fn(), askAgain: jest.fn() };
jest.mock('../src/space/space-context', () => ({ useSpace: () => mockSpaceState }));
jest.mock('../src/features/team/ai-context', () => ({
  useAi: () => ({ queue: mockQueue, standing: mockStanding, client: mockClient, refresh: jest.fn(), flush: jest.fn(), onSent: () => () => undefined }),
}));
jest.mock('../src/features/phone/PairingSheet', () => ({ PairingSheet: () => null }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: mockWidth > 1000 ? 820 : 852, scale: 2, fontScale: 1 }),
}));

let drawn: renderer.ReactTestRenderer | null = null;

function draw(): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <NewTree />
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
const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string');
const texts = (tree: renderer.ReactTestRenderer) => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''));

beforeEach(() => {
  mockOptions = { ...(optionsPayload as unknown as NewTreeOptions), drafts: [answered] };
  mockParams = { draft: answered.id };
  mockQueue = [];
  mockStanding = 'ready';
  mockWidth = 393;
  mockSaved.length = 0;
  mockSubmit.mockClear();
  mockBack.mockClear();
});

describe('the iPhone', () => {
  it('takes up the conversation: the kinds, the opening question, the reply with its line and the roots with their words', () => {
    const tree = draw();
    const shown = texts(tree);
    expect(shown).toContain('¿Qué especie es? Decide cómo se nombra la obra, qué te propongo y qué sale al publicar.');
    expect(shown).toContain('Cuéntame de qué va. No hace falta que esté claro: con una imagen, un personaje o una pregunta me vale.');
    expect(shown).toContain('Una farera se queda en el faro.');
    expect(shown).toContain('Semilla actualizada · 2 raíces propuestas');
    expect(shown).toContain('¿Qué está dispuesta a dejar la nieta?');
    expect(shown).toContain('Viene a llevársela y acaba quedándose.');
    expect(byId(tree, 'tree-name')[0]?.props.value).toBe('Las noches largas');
    expect(byId(tree, 'tree-kind-long-form-narrative:serial')[0]?.props.accessibilityState.checked).toBe(true);
  });

  it('ends with the card that says how the tree would start', () => {
    const shown = texts(draw());
    expect(shown).toContain('Así empezaría «Las noches largas»');
    expect(shown).toContain('Serie por entregas · Semilla y Escaleta');
    expect(shown).toContain('Crear el árbol');
    expect(shown).toContain('Seguir hablando');
  });

  it('keeps the root she accepts, as the desktop does', () => {
    const tree = draw();
    act(() => byId(tree, 'tree-root-accept-0')[0]?.props.onPress());
    const saved = JSON.parse(mockSaved[mockSaved.length - 1] ?? '{}') as TreeDraft;
    expect(saved.roots.map((root) => root.decision)).toEqual(['accepted', 'pending']);
    expect(texts(tree)).toContain('Serie por entregas · Semilla, Escaleta y 1 raíz');
  });

  it('shows a turn that waits for the Mac, and the way on without AI when the Mac is away', () => {
    mockQueue = [queuedPayload as unknown as Queued];
    mockStanding = 'away';
    const shown = texts(draw());
    expect(shown).toContain('¿Y si la nieta no quiere quedarse?');
    expect(shown).toContain('Esperando a tu Mac');
    expect(shown).toContain('Tu Mac no responde ahora. Lo que escribas esperará aquí y se enviará cuando se encuentren.');
    expect(shown).toContain('Seguir sin IA');
  });

  it('keeps the conversation and sends her turn to the Mac through the queue', async () => {
    const tree = draw();
    act(() => byId(tree, 'tree-input')[0]?.props.onChangeText('¿Y el faro?'));
    await act(async () => byId(tree, 'tree-send')[0]?.props.onPress());
    const [[call, branch]] = mockSubmit.mock.calls as unknown as [[string, string]];
    expect(JSON.parse(call)).toMatchObject({ type: 'discussTree', id: '', question: '¿Y el faro?', draft: { id: answered.id } });
    expect(branch).toBe('');
    expect(mockSaved.length).toBeGreaterThan(0);
  });

  it('leaves her words in the field when her turn cannot be kept for the Mac', async () => {
    mockSubmit.mockImplementationOnce(() => {
      throw new Error('the queue is full');
    });
    const tree = draw();
    act(() => byId(tree, 'tree-input')[0]?.props.onChangeText('¿Y el faro?'));
    await act(async () => byId(tree, 'tree-send')[0]?.props.onPress());
    expect(byId(tree, 'tree-input')[0]?.props.value).toBe('¿Y el faro?');
    expect(texts(tree)).toContain('La respuesta se cortó. Puedes volver a enviarla.');
  });

  it('asks nothing and keeps nothing when «Cancelar» leaves an empty conversation', () => {
    mockParams = {};
    const tree = draw();
    act(() => byId(tree, 'tree-cancel')[0]?.props.onPress());
    expect(mockSaved).toEqual([]);
    expect(mockBack).toHaveBeenCalled();
  });

  it('keeps the conversation when «Cancelar» leaves one that holds something', () => {
    const tree = draw();
    act(() => byId(tree, 'tree-cancel')[0]?.props.onPress());
    expect(JSON.parse(mockSaved[mockSaved.length - 1] ?? '{}').id).toBe(answered.id);
  });
});

describe('the iPad', () => {
  it('keeps «Lo que va saliendo» beside the conversation', () => {
    mockWidth = 1180;
    const tree = draw();
    const shown = texts(tree);
    for (const line of ['Lo que va saliendo', 'Título provisional', 'Especie', 'Serie por entregas', 'Una farera se niega a dejar el faro…', 'La abuela y La nieta', '2 raíces']) {
      expect(shown).toContain(line);
    }
    expect(byId(tree, 'tree-start')).toHaveLength(0);
    expect(byId(tree, 'tree-create-side')[0]?.props.disabled).toBe(false);
  });
});

describe('the conversation’s state', () => {
  it('keeps a name and a kind chosen in the same moment, and sends the turn with both', async () => {
    mockParams = {};
    let ctl!: NewTreeController;
    function Probe() {
      ctl = useNewTree(null);
      return null;
    }
    act(() => {
      drawn = renderer.create(<Probe />);
    });
    act(() => {
      ctl.setName('El faro apagado');
      ctl.chooseForm('long-form-narrative', 'novel');
    });
    expect(ctl.draft?.details).toEqual({ name: 'El faro apagado', kitId: 'long-form-narrative', form: 'novel' });
    await act(async () => {
      await ctl.send('Una isla sin faro.');
    });
    const [[call]] = mockSubmit.mock.calls as unknown as [[string]];
    expect(JSON.parse(call).draft.details).toEqual({ name: 'El faro apagado', kitId: 'long-form-narrative', form: 'novel' });
  });
});

describe('a free work', () => {
  it('E149 · is asked how it divides and how it comes out as turns of the conversation', () => {
    const kit = { id: 'free', forms: [{ id: 'together', label: 'Todo junto, cuando esté' }, { id: 'installments', label: 'Por entregas' }] } as unknown as KitChoice;
    const chooseForm = jest.fn();
    const ctl = { draft: { details: { form: 'together', levels: [] } }, divide: jest.fn(), chooseForm } as unknown as NewTreeController;
    let tree!: renderer.ReactTestRenderer;
    act(() => {
      tree = renderer.create(
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <FreeTree ctl={ctl} kit={kit} />
        </KimenThemeProvider>,
      );
    });
    expect(texts(tree)).toEqual(expect.arrayContaining(['¿Cómo la vas a dividir?', '¿Sale todo junto o por entregas?', 'Todo junto, cuando esté']));
    act(() => byId(tree, 'tree-released-installments')[0]?.props.onPress());
    expect(chooseForm).toHaveBeenCalledWith('free', 'installments');
  });
});
