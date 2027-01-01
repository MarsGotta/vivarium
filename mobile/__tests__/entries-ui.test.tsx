import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import type { ReactElement } from 'react';
import { ActionSheetIOS } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import type { Queued, Standing } from '../src/features/team/ai';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import canonDocs from './payloads/roots/canon-documents.json';
import canonViews from './payloads/roots/canon-documents-view.json';
import mapAll from './payloads/roots/map-all.json';
import mentions from './payloads/roots/root-mentions.json';
import relations from './payloads/roots/root-relations.json';
import views from './payloads/roots/root-views.json';
import rootsJson from './payloads/roots/roots.json';
import pages from './payloads/roots/pages.json';
import voice from './payloads/voice.json';

const PART = 'branches/ep4-the-storm/ch-07-iris/part-1.md';
const NORA = 'roots/characters/nora.md';

// The world the screens see: how the Mac stands, what waits, the client that asks it, and the phone's own reads.
let mockStanding: Standing = 'ready';
let mockQueue: Queued[] = [];
let mockParams: Record<string, string> = {};
let mockWidth = 393;
const mockClient = { ask: jest.fn(), submit: jest.fn(), discard: jest.fn(), askAgain: jest.fn(), queue: () => mockQueue };
const mockSyncNow = jest.fn();
const mockReads = {
  voice: () => JSON.stringify(voice),
  roots: () => JSON.stringify(rootsJson),
  root: (_: string, id: string) => JSON.stringify((views as Record<string, unknown>)[id]),
  rootRelations: (_: string, id: string) => JSON.stringify((relations as Record<string, unknown>)[id] ?? []),
  relationScenes: () => JSON.stringify({ members: [], scenes: 0, groups: [] }),
  rootMentions: (_: string, id: string) => JSON.stringify((mentions as Record<string, unknown>)[id]),
  rootProperties: () => JSON.stringify(pages.properties),
  rootPage: () => JSON.stringify(pages.page),
  usedProperties: () => JSON.stringify(pages.used),
  templates: () => JSON.stringify(pages.templates),
  workMap: () => JSON.stringify(mapAll),
  canonDocuments: () => JSON.stringify(canonDocs),
  canonDocument: (_: string, id: string) => JSON.stringify((canonViews as Record<string, unknown>)[id]),
  canonSearch: () => JSON.stringify({ hits: [], total: 0 }),
  workViews: () => JSON.stringify({ shown: ['material'], materialName: 'Canon', materialCount: null, open: false, news: null }),
};
const mockSpace = {
  space: mockReads,
  reading: { views: { tidewater: { nodes: [] } }, resumes: { tidewater: { whereWeAre: null, follow: { branchId: PART } } } },
  current: { id: 'tidewater', title: 'Tidewater' },
  reload: jest.fn(),
};

jest.mock('expo-file-system', () => require('../jest/files-fake').files);
jest.mock('react-native-webview', () => ({ WebView: (props: Record<string, unknown>) => require('react').createElement('WebViewShown', props) }));
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn(), back: jest.fn(), canGoBack: () => true }, useLocalSearchParams: () => mockParams }));
jest.mock('../src/features/team/ai-context', () => ({
  useAi: () => ({ standing: mockStanding, queue: mockQueue, client: mockClient, refresh: jest.fn(), flush: jest.fn(), onSent: () => () => undefined }),
}));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: null }) }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => mockSpace }));
jest.mock('../src/space/use-work', () => ({ useWork: () => ({ space: mockReads, work: { id: 'tidewater', title: 'Tidewater' } }) }));
jest.mock('../src/space/held-notes', () => ({ readHeldNotes: () => [], writeHeldNotes: () => undefined }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({ now: mockSyncNow }) }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: mockWidth > 900 ? 820 : 852, scale: 2, fontScale: 1 }),
}));
jest.mock('../src/features/roots/RootChat', () => ({ RootChat: (props: Record<string, unknown>) => require('react').createElement('RootChatShown', props) }));

// Ajustes also holds the pairing sheet, whose camera these tests never open.
jest.mock('../src/features/phone/PairingSheet', () => ({ PairingSheet: () => null }));

// The screens are required after the mocks.
const { TheAi } = require('../src/features/settings/Settings') as typeof import('../src/features/settings/Settings');
const { CanonScreen } = require('../src/features/material/Canon') as typeof import('../src/features/material/Canon');
const { RootPage } = require('../src/features/roots/RootPage') as typeof import('../src/features/roots/RootPage');

function draw(screen: ReactElement): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          {screen}
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  act(() => jest.runOnlyPendingTimers());
  return tree;
}
const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string');
const texts = (tree: renderer.ReactTestRenderer) => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''));
/** A row is pressed only when it is not dimmed; a button only when it is not disabled. */
const disabled = (node: renderer.ReactTestInstance | undefined): boolean => Boolean(node?.props.dimmed ?? node?.props.disabled ?? node?.props.accessibilityState?.disabled);
const flush = () => act(async () => undefined);

const waitingPolish: Queued = { id: 'q1', at: 'x', workId: '', branchId: '', kind: 'polish', text: '', state: 'waiting', reason: null, call: { type: 'polish', id: '', polish: true } };

beforeEach(() => {
  jest.useFakeTimers();
  mockStanding = 'ready';
  mockQueue = [];
  mockParams = {};
  mockWidth = 393;
  for (const fn of [mockClient.ask, mockClient.submit, mockClient.discard, mockSyncNow]) fn.mockReset();
  mockClient.ask.mockResolvedValue({ kind: 'away' });
  mockClient.submit.mockResolvedValue({ kind: 'waiting', item: waitingPolish });
});
afterEach(() => jest.useRealTimers());

// P14: «Pulir mi voz» is only in Ajustes now, not in Tu voz (board iPhoneVoz; PropEstados cell 8).
describe('Ajustes · «Pulir mi voz»', () => {
  it('reads how the Mac keeps it, and asks the Mac to change it when she presses the switch', async () => {
    const tree = draw(<TheAi onOpen={() => undefined} />);
    await flush();
    expect(JSON.parse(mockClient.ask.mock.calls[0]?.[0] as string)).toEqual({ type: 'polish', id: '', polish: null });
    const row = byId(tree, 'polish-settings')[0];
    expect(disabled(row)).toBe(false);
    await act(async () => row?.props.onPress());
    expect(JSON.parse(mockClient.submit.mock.calls[0]?.[0] as string)).toEqual({ type: 'polish', id: '', polish: true });
  });

  it('keeps the switch as the Mac said and says what waits for the Mac; pressing again takes it back', async () => {
    mockStanding = 'away';
    mockQueue = [waitingPolish];
    const tree = draw(<TheAi onOpen={() => undefined} />);
    expect(texts(tree)).toContain('Pediste activarlo. Esperando a tu Mac');
    expect(tree.root.findAll((node) => node.props.accessibilityRole === 'switch')[0]?.props.accessibilityState.checked).toBe(false);
    await act(async () => byId(tree, 'polish-settings')[0]?.props.onPress());
    expect(mockClient.discard).toHaveBeenCalledWith('q1');
    expect(mockClient.submit).not.toHaveBeenCalled();
  });

  it('is drawn disabled when no Mac is paired', () => {
    mockStanding = 'none';
    const tree = draw(<TheAi onOpen={() => undefined} />);
    expect(disabled(byId(tree, 'polish-settings')[0])).toBe(true);
    expect(texts(tree)).toContain('Necesita tu Mac: Claude y Codex trabajan en él.');
  });
});

describe('Canon · «Atribuir con la IA»', () => {
  const proposed = {
    type: 'attribution',
    version: 2,
    running: false,
    stage: 'done',
    view: { ...(canonViews as Record<string, { lines: Record<string, unknown>[] }>)['t1e6.md'] },
  };
  proposed.view.lines = proposed.view.lines.map((line) => (line.speaker === null ? { ...line, proposal: { speaker: 'Marta', addressee: null, reason: 'Es su voz.' } } : line));

  it('a result of the search opens the transcript with its line marked, and another transcript has none', () => {
    mockParams = { work: 'tidewater', doc: 't1e5.md', line: 'l0003' };
    const tree = draw(<CanonScreen />);
    const marked = tree.root.findAll((node) => node.props.testID === 'canon-found' && typeof node.type === 'string');
    expect(marked).toHaveLength(1);
    expect(marked[0]!.findAll((node) => node.props.children === 'La de la barca, la que cuelga del farol.').length).toBeGreaterThan(0);
    mockParams = { work: 'tidewater', doc: 't1e5.md', line: '' };
    expect(byId(draw(<CanonScreen />), 'canon-found')).toHaveLength(0);
  });

  it('asks the Mac for the open document while a Mac is paired, through the queue when it is away', async () => {
    mockStanding = 'away';
    const tree = draw(<CanonScreen />);
    const press = byId(tree, 'canon-attribute')[0];
    expect(disabled(press)).toBe(false);
    mockClient.submit.mockResolvedValue({ kind: 'waiting', item: { ...waitingPolish, kind: 'canon' } });
    await act(async () => press?.props.onPress());
    expect(JSON.parse(mockClient.submit.mock.calls[0]?.[0] as string)).toEqual({ type: 'attribute', id: '', workId: 'tidewater', document: 't1e6.md' });
  });

  it('says that the attribution could not be asked', async () => {
    mockStanding = 'away';
    const tree = draw(<CanonScreen />);
    mockClient.submit.mockImplementationOnce(() => { throw new Error('full'); });
    await act(async () => byId(tree, 'canon-attribute')[0]?.props.onPress());
    expect(texts(tree)).toContain('No se pudo enviar el mensaje.');
  });

  it('says what waits for the Mac, with the way to take it back, and is not asked twice', async () => {
    mockStanding = 'away';
    mockQueue = [{ ...waitingPolish, id: 'c1', kind: 'canon', workId: 'tidewater', call: { type: 'attribute', id: '', workId: 'tidewater', document: 't1e6.md' } }];
    const tree = draw(<CanonScreen />);
    expect(texts(tree)).toContain('Esperando a tu Mac');
    expect(disabled(byId(tree, 'canon-attribute')[0])).toBe(true);
    act(() => byId(tree, 'canon-attribution-discard')[0]?.props.onPress());
    expect(mockClient.discard).toHaveBeenCalledWith('c1');
  });

  it('is drawn disabled with no Mac paired', () => {
    mockStanding = 'none';
    expect(disabled(byId(draw(<CanonScreen />), 'canon-attribute')[0])).toBe(true);
  });

  it('draws what the Mac proposed beside its line, and her confirmation goes to the Mac with the exact names, then a sync', async () => {
    mockClient.ask.mockResolvedValue({ kind: 'reply', reply: proposed });
    const tree = draw(<CanonScreen />);
    await flush();
    expect(texts(tree)).toContain('La IA propone: Marta');
    expect(texts(tree)).toContain('Motivo: Es su voz.');
    expect(texts(tree)).toContain('La IA ha terminado. Revisa sus propuestas.');
    const confirm = tree.root.findAll((node) => typeof node.props.testID === 'string' && node.props.testID.startsWith('canon-confirm-') && typeof node.props.onPress === 'function')[0];
    mockClient.ask.mockResolvedValue({ kind: 'reply', reply: { ...proposed, view: canonViews['t1e6.md'] } });
    await act(async () => confirm?.props.onPress());
    const sent = mockClient.ask.mock.calls.at(-1);
    expect(JSON.parse(sent?.[0] as string)).toMatchObject({ type: 'decideLine', document: 't1e6.md', action: { kind: 'confirm', speaker: 'Marta', addressee: null } });
    expect(sent?.[1]).toBe(true);
    expect(mockSyncNow).toHaveBeenCalled();
  });
});

describe('A root’s page · «Preguntar sobre esta raíz»', () => {
  it('opens the chat from the iPhone’s «Más», hung on the part she last wrote', () => {
    mockParams = { work: 'tidewater', root: NORA };
    const sheet = jest.spyOn(ActionSheetIOS, 'showActionSheetWithOptions').mockImplementation((options, choose) => {
      // The order of the ⋯ of the board MovilRaices (P6): the AI is its fourth action.
      expect(options.options[3]).toBe('Preguntar a la IA sobre Nora');
      expect(options.disabledButtonIndices).toEqual([]);
      choose(3);
    });
    const tree = draw(<RootPage />);
    expect(tree.root.findAll((node) => String(node.type) === 'RootChatShown')).toHaveLength(0);
    act(() => byId(tree, 'root-more')[0]?.props.onPress());
    const chat = tree.root.findAll((node) => String(node.type) === 'RootChatShown')[0];
    expect(chat?.props).toMatchObject({ work: 'tidewater', part: PART, name: 'Nora', wide: false });
    sheet.mockRestore();
  });

  it('opens the chat as the iPad’s column from the ⋯, the only action after Métricas (iPadRaiz)', () => {
    mockWidth = 1180;
    mockParams = { work: 'tidewater', root: NORA };
    const sheet = jest.spyOn(ActionSheetIOS, 'showActionSheetWithOptions').mockImplementation((_, choose) => choose(3));
    const tree = draw(<RootPage />);
    expect(byId(tree, 'bar-ask')).toHaveLength(0);
    act(() => byId(tree, 'root-more')[0]?.props.onPress());
    expect(tree.root.findAll((node) => String(node.type) === 'RootChatShown')[0]?.props).toMatchObject({ part: PART, wide: true });
    sheet.mockRestore();
  });
});
