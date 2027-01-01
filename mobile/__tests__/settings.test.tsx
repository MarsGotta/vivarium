import { KimenThemeProvider } from '@kimen/react-native/theme';
import { noteStore } from '../src/features/notebook/note-store';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { dropText, heldText, holdText, type HeldText } from '../src/space/held-root-text';
import { dropWords, heldWords, holdWords } from '../src/space/held-words';
import { dropField, heldField, holdField } from '../src/space/held-voice';
import type { LinkState, MacFacts } from '../src/features/phone/link';
import type { Part } from '../src/space/part';
import { NO_SYNC, type LeftOut, type SyncLine, type SyncStateView } from '../src/features/phone/sync';
import { Settings } from '../src/features/settings/Settings';
import models from './payloads/settings/models.json';
import queued from './payloads/settings/queued.json';
import spelling from './payloads/settings/spelling.json';
import voice from './payloads/voice.json';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

let mockHub: { mac: { name: string } | null; state: LinkState; facts: MacFacts | null; refresh: () => Promise<void> };
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => mockHub }));
let mockSync: { state: SyncStateView; line: SyncLine } | null = null;
jest.mock('../src/features/phone/use-sync', () => {
  const real = jest.requireActual('../src/features/phone/use-sync') as typeof import('../src/features/phone/use-sync');
  return { ...real, useSync: () => ({ ...real.useSync(), ...mockSync }) };
});
jest.mock('../src/features/phone/PairingSheet', () => ({ PairingSheet: () => null }));
// The iPad's Ajustes opens Salud from its list of sections, as its board draws it: the project's health is read through the bridge.
let mockWarnings = 0;
jest.mock('../src/features/story/Health', () => ({
  HealthSheet: () => null,
  useHealth: () => ({ rows: Array.from({ length: mockWarnings }, (_unused, at) => ({ key: String(at), text: 'aviso' })), reload: () => undefined, meta: undefined }),
}));
let mockParams: Record<string, string> = {};
const mockReplace = jest.fn();
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn(), replace: (to: string) => mockReplace(to) }, useLocalSearchParams: () => mockParams }));
// What the bridge reads for the pages: the Mac's models as the phone keeps them, her settings, her voice.
const mockReads = {
  voice: () => JSON.stringify(voice),
  macModels: () => JSON.stringify(models),
  macModelList: () => mockList,
  spellingSettings: () => ({ tag: 'Done', inner: { json: JSON.stringify(spelling) } }),
  changeSpelling: jest.fn(() => ({ tag: 'Done', inner: { json: JSON.stringify(spelling) } })),
  appearance: () => '"system"',
  textSettings: () => '{"font":"literata","width":"medium","size":18}',
  linkedSpace: () => mockLinked,
  leaving: () => JSON.stringify(mockLeaving),
  startOver: jest.fn((_stamp: string) => mockEnded),
};
// The Mac's lists of models, as the phone keeps them; none until a Mac says them.
let mockList: string | undefined;
// What this device holds of the Mac's space, and what is only here.
let mockLinked: string | undefined;
const nothing = { files: [] as string[], versions: 0, requests: 0, drafts: 0, records: 0, stamp: 's0' };
let mockLeaving = nothing;
let mockEnded = 'done';
const mockRenew = jest.fn((spend: () => string) => spend());
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockReads, reading: null, current: null, reload: () => undefined, renew: mockRenew }) }));
let mockQueue: unknown[] = [];
const mockSubmit = jest.fn(async () => ({ kind: 'waiting' }));
const mockDiscard = jest.fn();
/** The queue of the device takes nothing: its disk is full. */
const refuseOnce = () => mockSubmit.mockImplementationOnce(() => { throw new Error('full'); });
jest.mock('../src/features/team/ai-context', () => ({
  useAi: () => ({ standing: 'away', queue: mockQueue, client: { ask: async () => ({ kind: 'away' }), submit: mockSubmit, discard: mockDiscard }, refresh: jest.fn(), flush: async () => undefined, onSent: () => () => undefined }),
}));
let mockWidth = 393;
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: mockWidth > 700 ? 820 : 852, scale: 3, fontScale: 1 }),
}));

/** The words a row shows, as one line. */
function words(tree: renderer.ReactTestRenderer, id: string): string {
  const row = tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string')[0];
  return (row?.findAll((node) => String(node.type) === 'Text') ?? []).map((text) => text.children.join('')).join(' · ');
}

const said = (tree: renderer.ReactTestRenderer) => JSON.stringify(tree.toJSON());

// What each test drew leaves with it: a page that reads the Mac a moment later finds no test to log in.
const drawn: renderer.ReactTestRenderer[] = [];
afterEach(() => act(() => drawn.splice(0).forEach((tree) => tree.unmount())));

function screen(): renderer.ReactTestRenderer {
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
  drawn.push(tree);
  return tree;
}

/** The words the screen shows for each row of the Conexiones group, as one line each. */
function rows(): string[] {
  const tree = screen();
  const lines = ['mac-row', 'claude-row', 'codex-row'].map((id) => words(tree, id));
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

  it('while the Mac is asked, only what it has not said yet waits: what it said before stays', () => {
    const gaps = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string')[0]!.findAll((node) => node.props.testID === 'gap-datum' && typeof node.type === 'string').length;
    mockHub = { mac, state: { kind: 'checking' }, facts: { name: 'Mac de prueba', claude: true, codex: null } as unknown as MacFacts, refresh: async () => undefined };
    const tree = screen();
    expect([gaps(tree, 'mac-row'), gaps(tree, 'claude-row'), gaps(tree, 'codex-row')]).toEqual([1, 0, 1]);
    expect(words(tree, 'claude-row')).toContain('Conectada');
    expect(words(tree, 'mac-row')).not.toContain('Comprobando');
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

describe('what did not travel', () => {
  const drawn = (left: readonly LeftOut[]) => {
    mockHub = { mac, state: { kind: 'connected', route: 'wifi' }, facts: null, refresh: async () => undefined };
    mockSync = { state: { ...NO_SYNC, left }, line: { kind: 'upToDate', text: 'Al día' } };
    const tree = screen();
    mockSync = null;
    return tree;
  };

  it('is listed under the connections, with its reason and where it is so', () => {
    const tree = drawn([{ path: 'tidewater/media/faro.mov', reason: 'big', onTheMac: true }]);
    expect(words(tree, 'left-tidewater/media/faro.mov')).toBe('faro.mov · Pesa más de 64 MB. · En el Mac');
  });

  it('takes no room when everything did', () => {
    const tree = drawn([]);
    expect(tree.root.findAll((node) => node.props.testID === 'sync-left')).toHaveLength(0);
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

  it('offers the models the Mac lists, under each tool, by the tool’s own names', async () => {
    mockList = JSON.stringify({ claude: [{ id: 'claude-opus-5-5', name: 'Opus 5.5', earlier: true }], codex: [] });
    const tree = render(393);
    await press(tree, 'row-models');
    await press(tree, 'task-chat');
    expect(words(tree, 'model-claude-opus-5-5')).toBe('Opus 5.5');
    // The list is long: the sheet of the task scrolls to its end.
    expect(tree.root.findAll((node) => node.props.testID === 'task-sheet-scroll').length).toBeGreaterThan(0);
    await press(tree, 'model-claude-opus-5-5');
    expect(mockSubmit).toHaveBeenLastCalledWith(JSON.stringify({ type: 'models', id: '', choice: { task: 'chat', model: 'claude-opus-5-5', effort: null } }), '');
    mockList = undefined;
  });

  it('says that a choice could not be kept, and leaves the one that waits', async () => {
    mockQueue = queued;
    mockParams = { page: 'models' };
    const tree = render(393);
    await press(tree, 'task-chat');
    refuseOnce();
    mockDiscard.mockClear();
    await press(tree, 'model-sonnet');
    expect(said(tree)).toContain('No se pudo enviar el mensaje.');
    expect(mockDiscard).not.toHaveBeenCalled();
  });

  it('says that «Pulir mi voz» could not be asked', async () => {
    const tree = render(393);
    refuseOnce();
    await press(tree, 'polish-settings');
    expect(said(tree)).toContain('No se pudo enviar el mensaje.');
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

  it('tells each choice of one as a group of radio buttons, with the chosen one checked', () => {
    mockParams = { page: 'appearance' };
    const tree = render(393);
    const group = tree.root.findAll((node) => String(node.type) === 'View' && node.props.accessibilityRole === 'radiogroup');
    expect(group.map((node) => node.props.accessibilityLabel)).toEqual(['Tema']);
    const radios = tree.root.findAll((node) => String(node.type) === 'View' && node.props.accessibilityRole === 'radio');
    expect(radios.map((node) => [node.props.testID, node.props.accessibilityState.checked])).toEqual([
      ['appearance-light', false],
      ['appearance-dark', false],
      ['appearance-system', true],
    ]);
  });

  it('lists the iPad’s sections of the board in its side column', async () => {
    mockWidth = 1180;
    const tree = render(1180);
    expect(['section-connections', 'section-ai', 'section-write', 'section-appearance', 'section-files', 'open-health'].every((id) => tree.root.findAll((node) => node.props.testID === id).length > 0)).toBe(true);
    await press(tree, 'section-appearance');
    expect(words(tree, 'appearance-system')).toContain('Como el sistema');
  });
});

jest.mock('../src/space/held-notes', () => ({ readHeldNotes: () => [], writeHeldNotes: () => undefined }));
jest.mock('expo-file-system', () => require('../jest/files-fake').files);

describe('Ajustes › «Empezar con otro espacio»', () => {
  const pressed = (tree: renderer.ReactTestRenderer, id: string) => {
    const found = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0];
    if (!found) throw new Error(`nothing to press: ${id}`);
    act(() => (found.props.onPress as () => void)());
  };
  const there = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id).length > 0;

  beforeEach(() => {
    mockHub = { mac, state: { kind: 'otherSpace' }, facts: { name: 'Mac de prueba', claude: true, codex: false, space: 'otro' } as MacFacts, refresh: async () => undefined };
    mockSync = null;
    mockLinked = 'este';
    mockLeaving = nothing;
    mockEnded = 'done';
    mockReads.startOver.mockClear();
    mockReplace.mockClear();
  });
  afterEach(() => {
    mockLinked = undefined;
  });

  it('is there only when this device holds the copy of a space of a Mac', () => {
    expect(there(screen(), 'start-over')).toBe(true);
    mockLinked = undefined;
    expect(there(screen(), 'start-over')).toBe(false);
    mockLinked = 'este';
    mockHub = { mac: null, state: { kind: 'none' }, facts: null, refresh: async () => undefined };
    expect(there(screen(), 'start-over')).toBe(false);
  });

  it('says the Mac has it all, asks once more, and takes off what it showed', () => {
    const tree = screen();
    pressed(tree, 'start-over');
    expect(words(tree, 'start-over-safe') + JSON.stringify(tree.toJSON())).toContain('Todo lo que has escrito aquí ya está en tu Mac.');
    expect(mockReads.startOver).not.toHaveBeenCalled();
    pressed(tree, 'start-over-next');
    expect(mockReads.startOver).not.toHaveBeenCalled();
    pressed(tree, 'start-over-go');
    expect(mockReads.startOver).toHaveBeenCalledWith('s0');
    expect(mockReplace).toHaveBeenCalledWith('/biblioteca');
  });

  describe('with a note that could not be written', () => {
    let written = false;
    const refused = () => {
      if (!written) throw new Error('disk');
      return 'null';
    };

    beforeEach(() => {
      written = false;
      noteStore.bind({ linkedSpace: () => 'este', readNote: refused, createNotePage: refused, saveNote: refused, keepBothNotes: () => undefined, removeNote: () => undefined });
      const key = noteStore.begin('mareas');
      noteStore.titled('mareas', key, 'La cocina');
    });
    afterEach(() => noteStore.reset());

    const asked = () => {
      const tree = screen();
      pressed(tree, 'start-over');
      expect(words(tree, 'start-over-lost')).toContain('«La cocina»');
      pressed(tree, 'start-over-next');
      return tree;
    };

    it('names it, and takes it off with the space when she says so', () => {
      pressed(asked(), 'start-over-go');
      expect(mockReads.startOver).toHaveBeenCalledWith('s0');
      expect(noteStore.unwritten()).toEqual([]);
    });

    it('keeps it when she cancels or when nothing could be taken off', () => {
      pressed(asked(), 'start-over-close');
      mockEnded = 'busy';
      pressed(asked(), 'start-over-go');
      expect(noteStore.unwritten()).toHaveLength(1);
    });

    it('asks again when the note changed after the sheet was read', () => {
      const tree = asked();
      act(() => noteStore.titled('mareas', noteStore.unwritten()[0]!.key, 'La cocina, de noche'));
      pressed(tree, 'start-over-go');
      expect(mockReads.startOver).not.toHaveBeenCalled();
      expect(words(tree, 'start-over-lost')).toContain('«La cocina, de noche»');
    });
  });

  describe('with texts their files do not have', () => {
    const faro = { space: 'este', work: 'mareas', part: 'faro.md' };
    const elsewhere = { ...faro, space: 'otro' };
    const nora = { space: 'este', work: 'mareas', root: 'roots/characters/nora.md' };

    beforeEach(() => {
      holdWords({ ...faro, as: { label: 'El faro' } as Part, kept: false });
      holdWords({ ...elsewhere, as: { label: 'El puerto' } as Part, kept: false });
      holdText({ ...nora, revision: '', base: [], blocks: [], edits: [] } satisfies HeldText);
      holdField({ space: 'este', field: 'narrative/declared', text: 'Seca.', over: '' });
    });
    afterEach(() => {
      dropWords(faro);
      dropWords(elsewhere);
      dropText(nora);
      dropField({ space: 'este', field: 'narrative/declared' });
    });

    it('names them, and takes them off with the space when she says so', () => {
      const tree = screen();
      pressed(tree, 'start-over');
      const lost = words(tree, 'start-over-lost');
      expect(lost).toContain('«El faro»');
      expect(lost).toContain('«nora»');
      expect(lost).toContain('«Tu voz»');
      expect(lost).not.toContain('«El puerto»');
      pressed(tree, 'start-over-next');
      pressed(tree, 'start-over-go');
      expect(mockReads.startOver).toHaveBeenCalledWith('s0');
      expect([heldWords(faro), heldText(nora), heldField({ space: 'este', field: 'narrative/declared' })]).toEqual([null, null, null]);
      expect(heldWords(elsewhere)).not.toBeNull();
    });

    it('keeps them when nothing could be taken off', () => {
      mockEnded = 'busy';
      const tree = screen();
      pressed(tree, 'start-over');
      pressed(tree, 'start-over-next');
      pressed(tree, 'start-over-go');
      expect(heldWords(faro)).not.toBeNull();
      expect(heldText(nora)).not.toBeNull();
    });
  });

  it('names what is only here before she decides and while it asks', () => {
    mockLeaving = { files: ['mareas/branches/faro.md', 'mareas/branches/puerto.md'], versions: 1, requests: 2, drafts: 0, records: 0, stamp: 's1' };
    const tree = screen();
    pressed(tree, 'start-over');
    const lost = words(tree, 'start-over-lost');
    for (const line of ['se perdería', '«faro»', '«puerto»', '1 versión sin pasar', '2 peticiones a la IA sin enviar', 'Para conservarlo']) expect(lost).toContain(line);
    pressed(tree, 'start-over-next');
    expect(words(tree, 'start-over-lost')).toContain('«faro»');
    expect(words(tree, 'start-over-go')).toBe('Quitar y perder lo que solo está aquí');
  });

  it('takes nothing off when what is only here changed: it shows it again and asks again', () => {
    mockEnded = 'changed';
    const tree = screen();
    pressed(tree, 'start-over');
    pressed(tree, 'start-over-next');
    mockLeaving = { ...nothing, files: ['mareas/branches/faro.md'], stamp: 's2' };
    pressed(tree, 'start-over-go');
    expect(mockReplace).not.toHaveBeenCalled();
    expect(there(tree, 'start-over-go')).toBe(false);
    expect(words(tree, 'start-over-lost')).toContain('«faro»');
    expect(words(tree, 'start-over-ended') || JSON.stringify(tree.toJSON())).toContain('Lo que solo está aquí ha cambiado');
  });

  it('says when the Mac has this very space open, and when it is away', () => {
    mockHub = { mac, state: { kind: 'connected', route: 'wifi' }, facts: { name: 'Mac de prueba', claude: true, codex: false, space: 'este' } as MacFacts, refresh: async () => undefined };
    let tree = screen();
    pressed(tree, 'start-over');
    expect(JSON.stringify(tree.toJSON())).toContain('Tu Mac tiene abierto este mismo espacio');
    mockHub = { mac, state: { kind: 'offline' }, facts: null, refresh: async () => undefined };
    tree = screen();
    pressed(tree, 'start-over');
    expect(JSON.stringify(tree.toJSON())).toContain('Ahora no hay conexión con tu Mac');
  });
});
