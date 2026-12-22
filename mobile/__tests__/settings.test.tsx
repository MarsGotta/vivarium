import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import type { LinkState, MacFacts } from '../src/model/link';
import { Settings } from '../src/screens/Settings';
import models from './payloads/settings/models.json';
import queued from './payloads/settings/queued.json';
import spelling from './payloads/settings/spelling.json';
import voice from './payloads/voice.json';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

let mockHub: { mac: { name: string } | null; state: LinkState; facts: MacFacts | null; refresh: () => Promise<void> };
jest.mock('../src/lib/hub-context', () => ({ useHub: () => mockHub }));
jest.mock('../src/screens/PairingSheet', () => ({ PairingSheet: () => null }));
// The iPad's Ajustes opens Salud from its list of sections, as its board draws it: the project's health is read through the bridge.
let mockWarnings = 0;
jest.mock('../src/screens/Health', () => ({
  HealthSheet: () => null,
  useHealth: () => ({ rows: Array.from({ length: mockWarnings }, (_unused, at) => ({ key: String(at), text: 'aviso' })), reload: () => undefined, meta: undefined }),
}));
let mockParams: Record<string, string> = {};
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn() }, useLocalSearchParams: () => mockParams }));
// What the bridge reads for the pages: the Mac's models as the phone keeps them, her settings, her voice.
const mockReads = {
  voice: () => JSON.stringify(voice),
  macModels: () => JSON.stringify(models),
  spellingSettings: () => ({ tag: 'Done', inner: { json: JSON.stringify(spelling) } }),
  changeSpelling: jest.fn(() => ({ tag: 'Done', inner: { json: JSON.stringify(spelling) } })),
  appearance: () => '"system"',
  textSettings: () => '{"font":"literata","width":"medium","size":18}',
};
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ space: mockReads, reading: null, current: null, reload: () => undefined }) }));
let mockQueue: unknown[] = [];
const mockSubmit = jest.fn(async () => ({ kind: 'waiting' }));
jest.mock('../src/lib/ai-context', () => ({
  useAi: () => ({ standing: 'away', queue: mockQueue, client: { ask: async () => ({ kind: 'away' }), submit: mockSubmit, discard: jest.fn() }, refresh: jest.fn(), flush: async () => undefined, onSent: () => () => undefined }),
}));
let mockWidth = 393;
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: mockWidth > 700 ? 820 : 852, scale: 3, fontScale: 1 }),
}));

/** The words the screen shows for each row of the Conexiones group, as one line each. */
function rows(): string[] {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <Settings />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  const lines = ['mac-row', 'claude-row', 'codex-row'].map((id) => {
    const row = tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string')[0];
    const words = (row?.findAll((node) => String(node.type) === 'Text') ?? []).map((text) => text.children.join(''));
    return words.join(' · ');
  });
  const connect = tree.root.findAll((node) => node.props.testID === 'connect-mac' && typeof node.type === 'string').length;
  return [...lines, connect > 0 ? 'Conectar' : ''];
}

const mac = { name: 'Mac de prueba' };

describe('Ajustes › Conexiones', () => {
  it('says the Mac is reached by the wifi, and Claude and Codex as the Mac said', () => {
    mockHub = { mac, state: { kind: 'connected', route: 'wifi' }, facts: { name: 'Mac de prueba', claude: true, codex: false }, refresh: async () => undefined };
    const [macRow, claude, codex, connect] = rows();
    expect(macRow).toContain('Tu Mac');
    expect(macRow).toContain('Conectado por la wifi');
    expect(claude).toContain('en el Mac');
    expect(claude).toContain('Conectada');
    expect(codex).toContain('Sin conectar');
    expect(connect).toBe('');
  });

  it('says Tailscale when that is the way', () => {
    mockHub = { mac, state: { kind: 'connected', route: 'tailscale' }, facts: { name: 'Mac de prueba', claude: false, codex: false }, refresh: async () => undefined };
    expect(rows()[0]).toContain('Conectado por Tailscale');
  });

  it('says there is no connection, and shows nothing about Claude and Codex it does not know', () => {
    mockHub = { mac, state: { kind: 'offline' }, facts: null, refresh: async () => undefined };
    const [macRow, claude, codex, connect] = rows();
    expect(macRow).toContain('Sin conexión');
    expect(claude).not.toContain('Conectada');
    expect(codex).not.toContain('Conectada');
    expect(connect).toBe('');
  });

  it('offers to connect when no Mac is paired, or when the Mac has forgotten this phone', () => {
    mockHub = { mac: null, state: { kind: 'none' }, facts: null, refresh: async () => undefined };
    expect(rows()[3]).toBe('Conectar');
    mockHub = { mac, state: { kind: 'forgotten' }, facts: null, refresh: async () => undefined };
    const [macRow, , , connect] = rows();
    expect(macRow).toContain('Sin emparejar');
    expect(connect).toBe('Conectar');
  });

  it('tells a slow Mac and one of another version apart, and offers no new pairing for them', () => {
    mockHub = { mac, state: { kind: 'slow' }, facts: null, refresh: async () => undefined };
    expect(rows()[0]).toContain('Tarda en contestar');
    expect(rows()[3]).toBe('');
    mockHub = { mac, state: { kind: 'version' }, facts: null, refresh: async () => undefined };
    expect(rows()[0]).toContain('Con otra versión');
    expect(rows()[3]).toBe('');
  });

  it('says nothing of Claude and Codex while the Mac has not heard from them', () => {
    mockHub = { mac, state: { kind: 'connected', route: 'wifi' }, facts: { name: 'Mac de prueba', claude: null, codex: null }, refresh: async () => undefined };
    const [, claude, codex] = rows();
    expect(claude).toContain('—');
    expect(codex).toContain('—');
  });
});

describe('Ajustes on the iPad', () => {
  afterEach(() => {
    mockWidth = 393;
    mockWarnings = 0;
  });

  function wide(): renderer.ReactTestRenderer {
    let tree!: renderer.ReactTestRenderer;
    act(() => {
      tree = renderer.create(
        <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 1180, height: 820 }, insets: { top: 10, left: 0, right: 0, bottom: 20 } }}>
          <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
            <Settings />
          </KimenThemeProvider>
        </SafeAreaProvider>,
      );
    });
    return tree;
  }
  const has = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string').length > 0;

  it('lists its sections in a side column beside the page, as the landscape board draws it', () => {
    mockHub = { mac, state: { kind: 'connected', route: 'wifi' }, facts: { name: 'Mac de prueba', claude: true, codex: true }, refresh: async () => undefined };
    mockWidth = 1180;
    const tree = wide();
    expect(['settings-sections', 'section-connections', 'section-files', 'open-health', 'settings', 'mac-row', 'files-row', 'settings-done'].filter((id) => !has(tree, id))).toEqual([]);
    expect(has(tree, 'open-health-warn')).toBe(false);
  });

  it('marks Salud with the quiet dot when something asks to be put right, and only then', () => {
    mockHub = { mac, state: { kind: 'none' }, facts: null, refresh: async () => undefined };
    mockWidth = 820;
    mockWarnings = 1;
    expect(has(wide(), 'open-health-warn')).toBe(true);
  });
});

const rendered: renderer.ReactTestRenderer[] = [];
afterEach(() => {
  for (const tree of rendered.splice(0)) act(() => tree.unmount());
});

function render(width: number): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width, height: 820 }, insets: { top: 10, left: 0, right: 0, bottom: 20 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <Settings />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  rendered.push(tree);
  return tree;
}

/** The words of the row with this test id, as one line. */
function words(tree: renderer.ReactTestRenderer, id: string): string {
  const row = tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string')[0];
  return (row?.findAll((node) => String(node.type) === 'Text') ?? []).map((text) => text.children.join('')).join(' · ');
}

async function press(tree: renderer.ReactTestRenderer, id: string) {
  const target = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0];
  await act(async () => {
    await target?.props.onPress();
  });
}

describe('Ajustes › La IA, Escribir', () => {
  beforeEach(() => {
    mockHub = { mac, state: { kind: 'offline' }, facts: null, refresh: async () => undefined };
    mockParams = {};
    mockQueue = [];
    mockWidth = 393;
  });

  it('draws the board’s rows with what this device and the Mac keep', () => {
    const tree = render(393);
    expect(words(tree, 'row-models')).toBe('Qué modelo hace cada tarea');
    expect(words(tree, 'polish-settings')).toBe('Pulir mi voz');
    expect(words(tree, 'row-dictation')).toBe('Dictado · Del sistema');
    expect(words(tree, 'row-spelling')).toBe('Ortografía y norma · Diccionario propio, reglas de norma');
    expect(words(tree, 'row-appearance')).toBe('Apariencia · Como el sistema');
    expect(words(tree, 'row-text')).toBe('Letra y tamaño · Literata · 18');
  });

  it('opens the models of the tasks as the Mac last said them, and a choice waits for the Mac', async () => {
    const tree = render(393);
    await press(tree, 'row-models');
    expect(words(tree, 'task-close')).toBe('Cierre de ciclo · Opus · Alto');
    expect(tree.root.findAll((node) => node.props.testID === 'models-page').length).toBeGreaterThan(0);
    await press(tree, 'task-chat');
    await press(tree, 'model-sonnet');
    expect(mockSubmit).toHaveBeenCalledWith(JSON.stringify({ type: 'models', id: '', choice: { task: 'chat', model: 'sonnet', effort: null } }), '');
  });

  it('shows her choice that waits under its task', () => {
    mockQueue = queued;
    mockParams = { page: 'models' };
    expect(words(render(393), 'task-chat')).toBe('Chat · Pediste Sonnet · Bajo. Esperando a tu Mac · Predeterminado');
  });

  it('opens her dictionary and the norm rules, and a change is made through the bridge', async () => {
    mockParams = { page: 'spelling' };
    const tree = render(393);
    expect(words(tree, 'words')).toBe('Tidewater · Ciénaga');
    expect(words(tree, 'norm-quotes')).toBe('Comillas angulares');
    await press(tree, 'remove-Ciénaga');
    expect(mockReads.changeSpelling).toHaveBeenCalledWith(JSON.stringify({ kind: 'remove', word: 'Ciénaga' }));
  });

  it('lists the iPad’s sections of the board in its side column', async () => {
    mockWidth = 1180;
    const tree = render(1180);
    expect(['section-connections', 'section-ai', 'section-write', 'section-appearance', 'section-files', 'open-health'].every((id) => tree.root.findAll((node) => node.props.testID === id).length > 0)).toBe(true);
    await press(tree, 'section-appearance');
    expect(words(tree, 'appearance-system')).toContain('Como el sistema');
  });
});
