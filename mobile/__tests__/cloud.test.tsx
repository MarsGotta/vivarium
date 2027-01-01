// «Copia en la nube» on the phone and the tablet: what is shown and pressed, over a space of made-up answers. No server, no key of
// anyone's.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { useState, type ReactElement } from 'react';
import { AppState, Platform } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const PART = 'branches/ep1-first-tide/ch-01-nora/part-1.md';
const NOW = Math.floor(Date.now() / 1000);

let mockWidth = 393;
let mockStatus: Record<string, unknown> = {};
let mockGithub: Record<string, unknown> = { type: 'unavailable' };
let mockCame: string | null = null;
let mockArrivals = 0n;
const mockKept = new Map<string, string>();
const mockSpace = {
  startCloud: jest.fn(),
  catchUpCloud: jest.fn(),
  recordVersion: jest.fn(),
  cloudStatus: jest.fn(async () => JSON.stringify(mockStatus)),
  githubSignIn: jest.fn(() => JSON.stringify(mockGithub)),
  githubPage: jest.fn(() => undefined),
  startGithubSignIn: jest.fn(async () => {
    mockGithub = { type: 'waiting', code: 'ABCD-1234', page: 'https://example.test', expiresAt: NOW + 900 };
    return JSON.stringify(mockGithub);
  }),
  cancelGithubSignIn: jest.fn(),
  createGithubCopy: jest.fn(async () => JSON.stringify({ type: 'done' })),
  githubCopies: jest.fn(async () => JSON.stringify({ type: 'listed', copies: [] })),
  connectCloud: jest.fn(async () => JSON.stringify({ type: 'done' })),
  disconnectCloud: jest.fn(async () => undefined),
  stopBringing: jest.fn(),
  resumeCloudDownload: jest.fn(),
  findCloudCopy: jest.fn(async () => JSON.stringify({ type: 'found', found: { trees: 2, at: NOW - 60, device: 'Mac' } })),
  bringCloudSpace: jest.fn(async () => JSON.stringify({ type: 'done' })),
  cloudArrived: jest.fn(() => {
    const came = mockCame ?? undefined;
    mockCame = null;
    return came;
  }),
  arrivals: () => mockArrivals,
  cloudChanges: jest.fn(async () => JSON.stringify([])),
  cloudChange: jest.fn(async () => JSON.stringify({ before: 'Llovía.\n\nEl *faro* estaba apagado.', after: 'Llovía.\n\nEl *faro* seguía encendido.', data: [], joined: [] })),
  cloudDeletedTrees: jest.fn(async () => JSON.stringify([])),
  cloudWouldLose: jest.fn(async () => JSON.stringify([])),
  recoverTree: jest.fn(async () => undefined),
  answerCloudQuestion: jest.fn(async () => undefined),
  undoCloudAnswer: jest.fn(async () => '{}'),
};
const mockContext = { space: mockSpace, reading: { works: [] as unknown[], views: {} }, current: { id: 'tidewater', title: 'Tidewater' }, reload: jest.fn(), arrivals: 0 };

/** What the screens in front asked to be run each time they come to the front. */
const mockFront = new Set<() => unknown>();
jest.mock('expo-router', () => ({ useFocusEffect: (run: () => (() => void) | undefined) => {
  const { useEffect } = jest.requireActual('react') as typeof import('react');
  // As the router does for the screen in front: at once, again when what it runs changes, and each time the screen is back.
  useEffect(() => {
    mockFront.add(run);
    const left = run();
    return () => {
      mockFront.delete(run);
      left?.();
    };
  }, [run]);
}, router: { push: jest.fn(), back: jest.fn(), replace: jest.fn(), navigate: jest.fn() }, useLocalSearchParams: () => ({}) }));
jest.mock('expo-secure-store', () => ({
  AFTER_FIRST_UNLOCK_THIS_DEVICE_ONLY: 'after-first-unlock',
  getItem: (name: string) => mockKept.get(name) ?? null,
  setItem: (name: string, value: string) => void mockKept.set(name, value),
}));
const mockCopied = jest.fn();
jest.mock('../src/platform/device', () => ({ deviceModule: () => ({ copy: mockCopied }) }));
jest.mock('../src/space/space', () => ({ prepareDeviceFolder: () => '/device' }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => mockContext }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({ state: { conflicts: [] } }) }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: mockWidth > 900 ? 820 : 852, scale: 2, fontScale: 1 }),
}));

const { CloudProvider } = require('../src/features/cloud/cloud-provider') as typeof import('../src/features/cloud/cloud-provider');
const { LeavingKeeper } = require('../src/space/leaving') as typeof import('../src/space/leaving');
const { keyName, phoneKeys } = require('../src/features/cloud/cloud-keys') as typeof import('../src/features/cloud/cloud-keys');
const { noteTyping } = require('../src/platform/typing') as typeof import('../src/platform/typing');
const { useCloud } = require('../src/features/cloud/cloud-context') as typeof import('../src/features/cloud/cloud-context');
const { rowWord, askedBranches, NO_COPY } = require('../src/features/cloud/cloud-model') as typeof import('../src/features/cloud/cloud-model');
const { CloudScreen } = require('../src/features/cloud/Cloud') as typeof import('../src/features/cloud/Cloud');
const { BringSpace } = require('../src/features/library/BringSpace') as typeof import('../src/features/library/BringSpace');
const { WriteCloud, VersionsAsked } = require('../src/features/writing/write-cloud') as typeof import('../src/features/writing/write-cloud');
const { useTwoVersions } = require('../src/features/writing/use-two-versions') as typeof import('../src/features/writing/use-two-versions');
type VersionsControl = import('../src/features/writing/use-two-versions').VersionsControl;
const { wantVersions } = require('../src/features/review/versions-wanted') as typeof import('../src/features/review/versions-wanted');
const { LibraryOverlay } = require('../src/features/library/library-actions') as typeof import('../src/features/library/library-actions');

const connected = (state: Record<string, unknown>, more: Record<string, unknown> = {}) => ({
  state,
  address: 'https://example.test/copy',
  user: null,
  github: false,
  caughtUpAt: NOW - 120,
  pending: 0,
  leftOut: [],
  cut: null,
  questions: [],
  devices: [],
  ...more,
});

const trees: renderer.ReactTestRenderer[] = [];
const flush = async () => {
  for (let i = 0; i < 6; i += 1) await act(async () => undefined);
};

async function draw(screen: ReactElement): Promise<renderer.ReactTestRenderer> {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <CloudProvider>{screen}</CloudProvider>
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  trees.push(tree);
  await flush();
  return tree;
}

const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string');
const said = (tree: renderer.ReactTestRenderer) => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.filter((child) => typeof child === 'string').join('')).join('\n');
async function press(tree: renderer.ReactTestRenderer, id: string) {
  const target = byId(tree, id).find((node) => typeof node.props.onPress === 'function');
  if (!target) throw new Error(`nothing to press at ${id}`);
  await act(async () => target.props.onPress({ nativeEvent: { pageX: 100, pageY: 200 } }));
  await flush();
}
const type = async (tree: renderer.ReactTestRenderer, id: string, text: string) => act(async () => byId(tree, id).find((node) => typeof node.props.onChangeText === 'function')?.props.onChangeText(text));
const cameToFront = async () => {
  await act(async () => mockFront.forEach((run) => void run()));
  await flush();
};
const later = async (ms: number) => {
  await act(async () => void jest.advanceTimersByTime(ms));
  await flush();
};

beforeEach(() => {
  jest.useFakeTimers();
  mockWidth = 393;
  mockStatus = { ...NO_COPY };
  mockGithub = { type: 'unavailable' };
  mockCame = null;
  mockArrivals = 0n;
  mockKept.clear();
  mockContext.reading = { works: [], views: {} };
  jest.clearAllMocks();
  jest.spyOn(AppState, 'addEventListener').mockReturnValue({ remove: jest.fn() } as never);
});
afterEach(() => {
  act(() => trees.splice(0).forEach((tree) => tree.unmount()));
  jest.useRealTimers();
});

describe('connecting', () => {
  it('E132 · what has not been brought is said apart from what does not fit, and the title does not say it is catching up', async () => {
    const file = (path: string, why: string) => ({ path, bytes: 104857601, why });
    mockStatus = connected({ type: 'notBrought' }, { leftOut: [file('tidewater/nora.md', 'unwritten'), file('tidewater/big.mov', 'tooBig')] });
    const tree = await draw(<CloudScreen />);
    expect(said(tree)).toContain('Falta algo por traer');
    expect(said(tree)).toContain('1 archivo no se ha podido traer');
    expect(said(tree)).toContain('1 archivo no cabe en la copia');
    expect(said(tree)).toContain('Volver a intentarlo');
    expect(said(tree)).not.toContain('Poniéndose al día');
  });

  it('E116 · GitHub is chosen, the code is shown and the copy is made once she is in', async () => {
    mockGithub = { type: 'idle' };
    const tree = await draw(<CloudScreen />);
    await press(tree, 'cloud-connect');
    await press(tree, 'cloud-next');
    expect(mockSpace.startGithubSignIn).toHaveBeenCalled();
    expect(said(tree)).toContain('ABCD-1234');
    mockGithub = { type: 'signedIn', login: 'nora' };
    await later(1_100);
    expect(mockSpace.createGithubCopy).toHaveBeenCalledWith(JSON.stringify({ device: 'iPhone', join: false, another: false }));
    expect(byId(tree, 'cloud-keep-writing').length).toBeGreaterThan(0);
  });

  it.each([
    [null, 'instala Vivarium en tu cuenta'],
    ['space', 'Ya tienes un repositorio que se llama «space»'],
  ])('E116 · E118 · she is in and Vivarium is not in her account (%s): it says what is missing and goes on when she comes back', async (taken, missing) => {
    const listen = jest.mocked(AppState.addEventListener);
    mockGithub = { type: 'signedIn', login: 'nora' };
    mockSpace.createGithubCopy.mockResolvedValueOnce(JSON.stringify({ type: 'refused', why: { type: 'noAccess', page: 'https://github.com/apps/x', taken } }));
    const tree = await draw(<CloudScreen />);
    await press(tree, 'cloud-connect');
    listen.mockClear();
    await press(tree, 'cloud-next');
    await later(100);
    expect(said(tree)).toContain('Falta un paso en GitHub');
    expect(said(tree)).toContain(missing);
    const asked = mockSpace.createGithubCopy.mock.calls.length;
    await act(async () => listen.mock.calls.forEach(([, changed]) => (changed as (next: string) => void)('active')));
    await later(100);
    expect(mockSpace.createGithubCopy).toHaveBeenCalledTimes(asked + 1);
    expect(byId(tree, 'cloud-keep-writing').length).toBeGreaterThan(0);
  });

  it('E117 · with no GitHub app only the other address is offered, and another folder of things is left alone', async () => {
    mockSpace.connectCloud.mockResolvedValueOnce(JSON.stringify({ type: 'refused', why: { type: 'notEmpty' } }));
    const tree = await draw(<CloudScreen />);
    await press(tree, 'cloud-connect');
    expect(byId(tree, 'cloud-place-github')).toHaveLength(0);
    await press(tree, 'cloud-next');
    await type(tree, 'cloud-address', ' https://example.test/copy ');
    await type(tree, 'cloud-user', 'nora');
    await type(tree, 'cloud-key', 'made-up-word');
    await press(tree, 'cloud-connect-go');
    expect(mockSpace.connectCloud).toHaveBeenCalledWith(JSON.stringify({ address: 'https://example.test/copy', user: 'nora', key: 'made-up-word', device: 'iPhone', join: false, folder: null }));
    expect(said(tree)).not.toContain('made-up-word');
    expect(byId(tree, 'cloud-again').length).toBeGreaterThan(0);
  });

  it('E117 · the key is kept in the Keychain of this device, under a name it takes, and forgetting it is at once', () => {
    expect(phoneKeys.keep('https://example.test/copy', 'nora', 'made-up-word')).toBe(true);
    expect(keyName('https://example.test/copy', 'nora')).toMatch(/^[A-Za-z0-9._-]+$/);
    expect(phoneKeys.key('https://example.test/copy', 'nora')).toBe('made-up-word');
    expect(phoneKeys.key('https://example.test/copy', 'iris')).toBeUndefined();
    phoneKeys.forget('https://example.test/copy', 'nora');
    expect(phoneKeys.key('https://example.test/copy', 'nora')).toBeUndefined();
  });

  it('E118 · an expired code is said, with another to ask for, and nothing is sent', async () => {
    mockGithub = { type: 'idle' };
    const tree = await draw(<CloudScreen />);
    await press(tree, 'cloud-connect');
    await press(tree, 'cloud-next');
    mockGithub = { type: 'codeExpired' };
    await later(1_100);
    expect(byId(tree, 'github-again').length).toBeGreaterThan(0);
    expect(mockSpace.createGithubCopy).not.toHaveBeenCalled();
  });

  it('E118 · a key that is not taken is said on the form, where she can try again', async () => {
    mockSpace.connectCloud.mockResolvedValueOnce(JSON.stringify({ type: 'refused', why: { type: 'noEntry' } }));
    const tree = await draw(<CloudScreen />);
    await press(tree, 'cloud-connect');
    await press(tree, 'cloud-next');
    await type(tree, 'cloud-address', 'https://example.test/copy');
    await press(tree, 'cloud-connect-go');
    expect(byId(tree, 'cloud-refusal').length).toBeGreaterThan(0);
    expect(byId(tree, 'cloud-address').length).toBeGreaterThan(0);
  });
});

describe('the turns', () => {
  it('E132 · the copy starts when the space opens, and catches up when the app leaves and comes back', async () => {
    const listen = jest.mocked(AppState.addEventListener);
    await draw(<><LeavingKeeper /><CloudScreen /></>);
    expect(mockSpace.startCloud).toHaveBeenCalledWith('/device', phoneKeys);
    const app = async (next: string) => {
      await act(async () => listen.mock.calls.forEach(([, changed]) => (changed as (state: string) => void)(next)));
      await flush();
    };
    await app('inactive');
    expect(mockSpace.recordVersion).toHaveBeenCalledTimes(1);
    expect(mockSpace.catchUpCloud).toHaveBeenCalledTimes(1);
    await app('active');
    expect(mockSpace.catchUpCloud).toHaveBeenCalledTimes(2);
  });

  it('E121 · what arrives is read only once she stops writing', async () => {
    mockStatus = connected({ type: 'upToDate' });
    await draw(<CloudScreen />);
    mockArrivals = 1n;
    await later(4_000);
    noteTyping();
    await later(1_100);
    expect(mockContext.reload).not.toHaveBeenCalled();
    await later(3_000);
    expect(mockContext.reload).toHaveBeenCalled();
  });

  it('E121 · the part another device changed says so for a moment, and offers no way back to the old one', async () => {
    mockStatus = connected({ type: 'upToDate' });
    mockCame = JSON.stringify({ device: 'iPad', paths: [`tidewater/${PART}`] });
    const tree = await draw(<OpenPart />);
    expect(said(tree)).toContain('Esta parte ha cambiado en tu iPad');
    await later(8_100);
    expect(byId(tree, 'write-arrived')).toHaveLength(0);
  });
});

describe('looking at the copy', () => {
  /** How many times a screen that reads the copy has been drawn. */
  let drawn = 0;
  function Reader() {
    useCloud();
    drawn += 1;
    return null;
  }

  it('E120 · a look that finds nothing new draws no screen again, and «Hace …» goes on', async () => {
    jest.setSystemTime(Date.parse('2026-12-14T18:40:00Z'));
    mockStatus = connected({ type: 'upToDate' }, { caughtUpAt: Date.now() / 1000 - 130 });
    mockGithub = { type: 'signedIn', login: 'nora' };
    const tree = await draw(<><Reader /><CloudScreen /></>);
    expect(said(tree)).toContain('Hace 2 minutos');
    drawn = 0;
    for (let at = 0; at < 60; at += 5) await later(5_000);
    expect(said(tree)).toContain('Hace 3 minutos');
    expect(drawn).toBe(0);
    mockStatus = connected({ type: 'waiting' }, { pending: 2 });
    await later(5_000);
    expect(drawn).toBe(1);
  });

  it('E124 · the two versions stay in the text as they were drawn', async () => {
    mockStatus = connected({ type: 'upToDate' }, { questions: [placed()] });
    const tree = await draw(<OpenPart />);
    await press(tree, 'answer-differences');
    const { versions } = asked;
    expect(versions).not.toBeNull();
    await later(5_000);
    await later(5_000);
    expect(asked.versions).toBe(versions);
  });
});

describe('the state of the copy', () => {
  it.each([
    [393, 'en tu Mac o tu iPad'],
    [1180, 'en tu Mac o tu iPhone'],
  ])('E116 · with no copy the page names the other devices from the one she holds, at %i points', async (width, others) => {
    mockWidth = width;
    const platform = Platform as unknown as { isPad: boolean };
    const was = platform.isPad;
    Object.defineProperty(Platform, 'isPad', { configurable: true, get: () => width > 700 });
    const tree = await draw(<CloudScreen />);
    expect(said(tree)).toContain(others);
    Object.defineProperty(Platform, 'isPad', { configurable: true, get: () => was });
  });

  it('E120 · an up to date copy says «Al día», with no dot', () => {
    expect(rowWord(connected({ type: 'upToDate' }) as never)).toEqual({ word: 'Al día', warns: false });
    expect(rowWord(NO_COPY)).toEqual({ word: 'Sin conectar', warns: false });
  });

  it('E122 · changes waiting for the connection are counted, quietly', async () => {
    mockStatus = connected({ type: 'waiting' }, { pending: 2 });
    expect(rowWord(mockStatus as never)).toEqual({ word: '2 cambios por subir', warns: false });
    const tree = await draw(<CloudScreen />);
    expect(said(tree)).toContain('2 cambios por subir');
    await press(tree, 'cloud-catch-up');
    expect(mockSpace.catchUpCloud).toHaveBeenCalled();
  });

  it('E130 · asking to enter again is the one that carries the dot, and the page says what to do', async () => {
    mockStatus = connected({ type: 'signIn' });
    expect(rowWord(mockStatus as never)).toEqual({ word: 'Revisar', warns: true });
    const tree = await draw(<CloudScreen />);
    await press(tree, 'cloud-enter');
    expect(byId(tree, 'cloud-address')[0]?.props.value).toBe('https://example.test/copy');
  });

  it('E130 · a copy that is gone offers another address', async () => {
    mockStatus = connected({ type: 'gone' });
    const tree = await draw(<CloudScreen />);
    expect(byId(tree, 'cloud-another-copy').length).toBeGreaterThan(0);
  });

  it('E131 · disconnecting asks first', async () => {
    mockStatus = connected({ type: 'upToDate' });
    const tree = await draw(<CloudScreen />);
    await press(tree, 'cloud-more');
    await press(tree, 'cloud-disconnect');
    expect(mockSpace.disconnectCloud).not.toHaveBeenCalled();
    await press(tree, 'disconnect-confirm');
    expect(mockSpace.disconnectCloud).toHaveBeenCalled();
  });

  it('E128 · a download that was cut offers to go on with it, and never to change the copy', async () => {
    mockStatus = connected({ type: 'waiting', pending: 0 }, { cut: { done: 3, total: 9 } });
    const tree = await draw(<CloudScreen />);
    expect(said(tree)).toContain('Se ha cortado la conexión');
    expect(said(tree)).toContain('Han llegado 3 de 9 archivos');
    expect(byId(tree, 'cloud-enter')).toHaveLength(0);
    expect(byId(tree, 'cloud-more')).toHaveLength(0);
    await press(tree, 'cloud-catch-up');
  });

  it('E128 · a download she stopped says so, not that it was cut, and offers to go on', async () => {
    mockStatus = connected({ type: 'waiting', pending: 0 }, { cut: { done: 3, total: 9, stopped: true } });
    const tree = await draw(<CloudScreen />);
    expect(said(tree)).toContain('Has parado la descarga');
    expect(said(tree)).toContain('Han llegado 3 de 9 archivos.');
    expect(said(tree)).not.toContain('cortado');
    expect(said(tree)).toContain('Seguir');
    await press(tree, 'cloud-catch-up');
    expect(mockSpace.resumeCloudDownload).toHaveBeenCalled();
  });

  it('E129 · a cut download whose key is no longer taken offers to get in again', async () => {
    mockStatus = connected({ type: 'signIn' }, { cut: { done: 3, total: 9 } });
    const tree = await draw(<CloudScreen />);
    expect(byId(tree, 'cloud-enter').length).toBeGreaterThan(0);
    expect(byId(tree, 'cloud-more')).toHaveLength(0);
  });

  it('E129 · what does not fit in the copy is listed', async () => {
    mockStatus = connected({ type: 'upToDate' }, { leftOut: [{ path: 'tidewater/media/faro.mov', bytes: 188_743_680, why: 'tooBig' }] });
    const tree = await draw(<CloudScreen />);
    expect(byId(tree, 'cloud-left-out').length).toBeGreaterThan(0);
    expect(said(tree)).toContain('faro.mov');
  });
});

const question = (more: Record<string, unknown>) => ({ id: 'q1', path: `tidewater/${PART}`, title: 'Nora', tree: 'Tidewater', workId: 'tidewater', branchId: PART, kind: 'passages', device: 'iPad', at: NOW - 60, passages: [{ here: 'El faro estaba apagado.', there: 'El faro seguía encendido.' }], places: [], fileHoldsSecond: false, hereAt: null, mineDevice: null, both: true, deletedHere: false, ...more });

const passage = (words: string) => [{ type: 'paragraph', content: [{ type: 'text', text: words }] }];
const placed = () => question({ places: [{ from: 0, to: 1, first: passage('El faro estaba apagado.'), second: passage('El faro seguía encendido.'), written: false }] });

/** The part she has open, with what the copy puts over it. */
let asked: VersionsControl;
// As the screen holds it: one ref for as long as it stands.
const SAVER = { current: null };
function OpenPart({ part = PART }: { part?: string }) {
  asked = useTwoVersions({ work: 'tidewater', part, saver: SAVER, reread: () => undefined });
  return (
    <>
      <WriteCloud versions={asked} part={`tidewater/${PART}`} noun="parte" gender="feminine" />
      <VersionsAsked versions={asked} wide={false} />
    </>
  );
}

describe('two versions', () => {
  it('E123 · when both changes went into the part nothing is asked over it', async () => {
    mockStatus = connected({ type: 'upToDate' });
    const tree = await draw(<OpenPart />);
    expect(byId(tree, 'question-q1')).toHaveLength(0);
  });

  it('E124 · «Ver diferencias» hands the text the two versions of each passage', async () => {
    mockStatus = connected({ type: 'upToDate' }, { questions: [placed()] });
    expect([...askedBranches(mockStatus as never, 'tidewater')]).toEqual([PART]);
    const tree = await draw(<OpenPart />);
    expect(byId(tree, 'answer-both')).toHaveLength(0);
    expect(byId(tree, 'answer-later')).toHaveLength(0);
    await press(tree, 'answer-differences');
    expect(byId(tree, 'question-q1')).toHaveLength(0);
    expect(asked.versions?.places[0]?.boxes.map((box) => box.name)).toEqual(['Este iPhone', 'iPad']);
  });

  it('E124 · «Ver diferencias» pressed on the page of the copy opens the two in the part the screen already holds', async () => {
    mockStatus = connected({ type: 'upToDate' }, { questions: [placed()] });
    await draw(<OpenPart />);
    expect(asked.versions).toBeNull();
    wantVersions('q1');
    await cameToFront();
    expect(asked.versions).not.toBeNull();
  });

  it('E124 · what was asked for there is taken once: coming back again after «Decidirlo después» opens nothing', async () => {
    mockStatus = connected({ type: 'upToDate' }, { questions: [placed()] });
    await draw(<OpenPart />);
    wantVersions('q1');
    await cameToFront();
    expect(asked.versions).not.toBeNull();
    await act(async () => asked.choose('later'));
    await cameToFront();
    expect(asked.versions).toBeNull();
  });

  it('E124 · each answer under the two is given once, and «Deshacer» brings the question back', async () => {
    for (const [pressed, sent] of [['first', 'mine'], ['second', 'theirs'], ['both', 'both']] as const) {
      mockStatus = connected({ type: 'upToDate' }, { questions: [placed()] });
      const tree = await draw(<OpenPart />);
      await press(tree, 'answer-differences');
      await act(async () => asked.choose(pressed));
      expect(mockSpace.answerCloudQuestion).toHaveBeenLastCalledWith('q1', `"${sent}"`);
      await press(tree, 'toast-undo');
      expect(mockSpace.undoCloudAnswer).toHaveBeenLastCalledWith('q1');
      expect(asked.versions).not.toBeNull();
    }
  });

  it('E124 · «Decidirlo después» takes the boxes away, and «Dos versiones por decidir» brings them back', async () => {
    mockStatus = connected({ type: 'upToDate' }, { questions: [placed()] });
    const tree = await draw(<OpenPart />);
    await press(tree, 'answer-differences');
    await act(async () => asked.choose('later'));
    expect(asked.versions).toBeNull();
    expect(byId(tree, 'question-q1')).toHaveLength(0);
    expect(mockSpace.answerCloudQuestion).not.toHaveBeenCalled();
    await press(tree, 'write-versions');
    expect(asked.versions).not.toBeNull();
  });

  it('E124 · a text that does not hold what a box says keeps the answers in the card', async () => {
    mockStatus = connected({ type: 'upToDate' }, { questions: [placed()] });
    const tree = await draw(<OpenPart />);
    await press(tree, 'answer-differences');
    await act(async () => asked.choose('refused'));
    await press(tree, 'answer-differences');
    expect(said(tree)).toContain('El faro seguía encendido.');
    await press(tree, 'answer-both');
    expect(mockSpace.answerCloudQuestion).toHaveBeenCalledWith('q1', '"both"');
  });

  it('E124 · the question of the next part says nothing of an answer that failed in the last one, nor stands open as that one did', async () => {
    const other = PART.replace('part-1', 'part-2');
    const mine = question({ id: 'q2', branchId: other, passages: [{ here: 'La marea bajaba.', there: 'La marea subía.' }] });
    mockStatus = connected({ type: 'upToDate' }, { questions: [question({}), mine] });
    mockSpace.answerCloudQuestion.mockRejectedValueOnce(new Error('away'));
    function Moving() {
      const [part, setPart] = useState(PART);
      move = setPart;
      return <OpenPart part={part} />;
    }
    let move: (part: string) => void = () => undefined;
    const tree = await draw(<Moving />);
    await press(tree, 'answer-differences');
    await press(tree, 'answer-both');
    expect(said(tree)).toContain('No se ha podido hacer.');
    expect(said(tree)).toContain('El faro seguía encendido.');
    await act(async () => move(other));
    expect(byId(tree, 'question-q2').length).toBeGreaterThan(0);
    expect(said(tree)).not.toContain('No se ha podido hacer.');
    expect(said(tree)).not.toContain('La marea subía.');
    await act(async () => move(PART));
    expect(said(tree)).toContain('No se ha podido hacer.');
  });

  it('E125 · deleted on one device and changed on another waits for her answer', async () => {
    mockStatus = connected({ type: 'upToDate' }, { questions: [question({ kind: 'deleted', passages: [] })] });
    const tree = await draw(<CloudScreen />);
    await press(tree, 'answer-keep');
    expect(mockSpace.answerCloudQuestion).toHaveBeenCalledWith('q1', '"keep"');
  });

  it('E125 · eliminating says so as any deletion, and «Deshacer» takes it back', async () => {
    mockStatus = connected({ type: 'upToDate' }, { questions: [question({ kind: 'deleted', passages: [] })] });
    const tree = await draw(<CloudScreen />);
    await press(tree, 'answer-remove');
    expect(said(tree)).toContain('Nora eliminado');
    await press(tree, 'toast-undo');
    expect(mockSpace.undoCloudAnswer).toHaveBeenLastCalledWith('q1');
  });

  it('E124 · on a third device both versions go by the name of their device', async () => {
    mockStatus = connected({ type: 'upToDate' }, { questions: [question({ mineDevice: 'Mac' })] });
    const tree = await draw(<CloudScreen />);
    expect(said(tree)).toContain('Se cambió en Mac y también en iPad');
    await press(tree, 'answer-differences');
    expect(said(tree)).toContain('En Mac');
    await press(tree, 'answer-mine');
    expect(mockSpace.answerCloudQuestion).toHaveBeenCalledWith('q1', '"mine"');
  });
});

const file = (path: string, kind: string, title: string) => ({ path, kind, title, tree: 'Tidewater', level: path.includes('/branches/') ? { noun: 'parte', gender: 'feminine' } : null, summary: null, joined: [] });
const change = (more: Record<string, unknown>) => ({ id: 'c1', at: NOW - 60, device: 'iPad', here: false, waiting: false, removedTree: null, files: [file(`tidewater/${PART}`, 'changed', 'Nora')], ...more });
const DAY = [{ day: new Date().toISOString().slice(0, 10), changes: [change({})] }];

describe('the last changes', () => {
  it.each([393, 1180])('E126 · a change shows what was added and taken out, and when each device caught up, at %i points', async (width) => {
    mockWidth = width;
    mockStatus = connected({ type: 'upToDate' }, { devices: [{ id: 'a', name: 'iPad', at: NOW - 600, here: false }] });
    mockSpace.cloudChanges.mockResolvedValue(JSON.stringify(DAY));
    const tree = await draw(<CloudScreen />);
    expect(byId(tree, 'cloud-devices').length).toBeGreaterThan(0);
    const row = tree.root.findAll((node) => String(node.props.testID).startsWith('change-') && typeof node.props.onPress === 'function')[0];
    await act(async () => row?.props.onPress());
    await flush();
    expect(byId(tree, 'cloud-detail').length).toBeGreaterThan(0);
    expect(byId(tree, 'change-sheet').length > 0).toBe(width < 700);
    expect(mockSpace.cloudChange).toHaveBeenCalledWith('c1', `tidewater/${PART}`);
    expect(said(tree)).toContain('encendido');
    expect(said(tree)).toContain('Llovía.');
    expect(said(tree)).not.toContain('*');
    expect(said(tree)).toContain('Abrir la parte');
    expect(byId(tree, 'change-close').length > 0).toBe(width < 700);
    await press(tree, 'cloud-versions');
    expect(jest.requireMock('expo-router').router.push).toHaveBeenCalledWith(expect.objectContaining({ pathname: '/escribir', params: expect.objectContaining({ part: PART, show: 'versions' }) }));
  });

  it('E127 · a tree deleted on any device comes back from its change', async () => {
    mockStatus = connected({ type: 'upToDate' });
    mockSpace.cloudChanges.mockResolvedValue(JSON.stringify([{ ...DAY[0], changes: [change({ removedTree: 'mareas', files: [file('mareas/index.md', 'removed', 'Mareas')] })] }]));
    mockSpace.cloudDeletedTrees.mockResolvedValue(JSON.stringify([{ folder: 'mareas', title: 'Mareas', at: NOW - 60 }]));
    const tree = await draw(<CloudScreen />);
    const row = tree.root.findAll((node) => String(node.props.testID).startsWith('change-') && typeof node.props.onPress === 'function')[0];
    await act(async () => row?.props.onPress());
    await flush();
    await press(tree, 'cloud-recover');
    expect(mockSpace.recoverTree).toHaveBeenCalledWith('mareas');
  });
});

const WORK = { id: 'mareas', title: 'Mareas', archived: false, parts: 2, state: 'growing' };

describe('deleting a tree', () => {
  const actions = { trash: jest.fn(async () => null), archive: jest.fn(), setState: jest.fn(), rename: jest.fn(), order: 'recent', setOrder: jest.fn() };
  const overlay = <LibraryOverlay open={{ kind: 'remove', id: 'mareas' }} show={() => undefined} works={[WORK as never]} actions={actions as never} openTree={() => undefined} />;

  it('E79 · E127 · with a copy it says that it goes from her other devices too, and what would not come back', async () => {
    mockStatus = connected({ type: 'upToDate' });
    mockSpace.cloudWouldLose.mockResolvedValue(JSON.stringify([{ path: 'mareas/media/faro.mov', bytes: 188_743_680, why: 'tooBig' }]));
    const tree = await draw(overlay);
    expect(said(tree)).toContain('también de tus otros dispositivos');
    expect(said(tree)).toContain('faro.mov');
  });

  it('E79 · with no copy nothing is said of other devices', async () => {
    const tree = await draw(overlay);
    expect(said(tree)).not.toContain('otros dispositivos');
    expect(mockSpace.cloudWouldLose).not.toHaveBeenCalled();
  });
});

describe('the code of GitHub', () => {
  it('E116 · it is copied and GitHub opened only when she presses «Abrir GitHub»', async () => {
    mockGithub = { type: 'idle' };
    const tree = await draw(<CloudScreen />);
    await press(tree, 'cloud-connect');
    await press(tree, 'cloud-next');
    await later(1_100);
    expect(mockCopied).not.toHaveBeenCalled();
    expect(mockSpace.githubPage).not.toHaveBeenCalled();
    await press(tree, 'github-open');
    expect(mockCopied).toHaveBeenCalledWith('ABCD-1234');
    expect(mockSpace.githubPage).toHaveBeenCalledWith(JSON.stringify('code'));
  });

  it('E116 · on the iPad «Copiar» copies the code and opens nothing, and pressing «Abrir GitHub» says it waits', async () => {
    mockWidth = 1180;
    mockGithub = { type: 'idle' };
    const tree = await draw(<CloudScreen />);
    await press(tree, 'cloud-connect');
    await press(tree, 'cloud-next');
    await later(1_100);
    await press(tree, 'github-copy');
    expect(mockCopied).toHaveBeenCalledWith('ABCD-1234');
    expect(mockSpace.githubPage).not.toHaveBeenCalled();
    expect(said(tree)).not.toContain('Esperando a GitHub');
    await press(tree, 'github-open');
    expect(said(tree)).toContain('Esperando a GitHub');
    expect(said(tree)).toContain('Abrir GitHub otra vez');
  });

  it('E128 · bringing a space, the code is asked at once and waits for her to open GitHub', async () => {
    mockGithub = { type: 'idle' };
    const tree = await draw(<BringSpace />);
    await later(1_100);
    expect(said(tree)).toContain('ABCD-1234');
    expect(mockCopied).not.toHaveBeenCalled();
    await press(tree, 'github-open');
    expect(mockCopied).toHaveBeenCalledWith('ABCD-1234');
  });
});

describe('«Traer mi espacio», while it comes down', () => {
  const started = async (...answers: unknown[]) => {
    for (const answer of answers) mockSpace.bringCloudSpace.mockResolvedValueOnce(JSON.stringify(answer));
    if (answers.length === 0) mockSpace.bringCloudSpace.mockImplementationOnce(() => new Promise<string>(() => undefined));
    const tree = await draw(<BringSpace />);
    await type(tree, 'cloud-address', 'https://example.test/copy');
    await press(tree, 'bring-look');
    await press(tree, 'bring-go');
    return tree;
  };
  const cut = { type: 'refused', why: { type: 'cut', progress: { done: 3, total: 9 } } };
  const offline = { type: 'refused', why: { type: 'offline' } };

  it('E128 · «Parar» stops it, and «Traer mi espacio» asks again at once', async () => {
    const tree = await started();
    await press(tree, 'bring-stop');
    expect(mockSpace.stopBringing).toHaveBeenCalledTimes(1);
    expect(byId(tree, 'bring-found').length).toBeGreaterThan(0);
    await later(30_100);
    expect(mockSpace.bringCloudSpace).toHaveBeenCalledTimes(1);
    await press(tree, 'bring-go');
    expect(mockSpace.bringCloudSpace).toHaveBeenCalledTimes(2);
    expect(byId(tree, 'bring-enter').length).toBeGreaterThan(0);
  });

  it('E128 · her voice and each tree are listed as they arrive, one without a title as the Mac says it', async () => {
    const trees = [
      { name: 'Tidewater', state: 'here' },
      { name: '', state: 'coming' },
      { name: 'Faro', state: 'waiting' },
      { name: 'Sal', state: 'waiting' },
    ];
    mockStatus = connected({ type: 'catchingUp', progress: { done: 3, total: 9, voice: 'here', trees }, incoming: null });
    const tree = await started();
    await later(1_100);
    expect(byId(tree, 'bring-trees').length).toBeGreaterThan(0);
    expect(said(tree)).toContain('Tu voz y tu guía de práctica');
    expect(said(tree)).toContain('Sin título');
    expect(said(tree)).toContain('Otros 2 árboles');
  });

  it('E128 · a cut with no network keeps its words and goes on trying', async () => {
    const tree = await started(cut, offline);
    expect(byId(tree, 'bring-stop')).toHaveLength(0);
    expect(said(tree)).not.toContain('El resto sigue llegando');
    await later(30_100);
    expect(mockSpace.bringCloudSpace).toHaveBeenCalledTimes(2);
    expect(said(tree)).toContain('Se ha cortado la conexión');
    expect(byId(tree, 'bring-found')).toHaveLength(0);
    await later(30_100);
    expect(mockSpace.bringCloudSpace).toHaveBeenCalledTimes(3);
  });

  it('E128 · «Atrás» after a cut does not bring it back by itself', async () => {
    const tree = await started(cut);
    await press(tree, 'bring-back');
    await later(30_100);
    expect(mockSpace.bringCloudSpace).toHaveBeenCalledTimes(1);
  });

  it('E129 · a key GitHub no longer takes: she gets in again from here and it goes on', async () => {
    mockGithub = { type: 'signedIn', login: 'nora' };
    mockSpace.githubCopies.mockResolvedValue(JSON.stringify({ type: 'listed', copies: [{ name: 'Espacio de Nora', address: 'https://example.test/nora', found: { trees: 1, at: 0, device: null } }] }));
    mockSpace.bringCloudSpace.mockResolvedValueOnce(JSON.stringify({ type: 'refused', why: { type: 'signIn' } }));
    const tree = await draw(<BringSpace />);
    await later(1_100);
    await press(tree, 'bring-go');
    expect(said(tree)).toContain('GitHub pide que entres otra vez');
    expect(byId(tree, 'bring-stop')).toHaveLength(0);
    mockSpace.startGithubSignIn.mockImplementationOnce(async () => {
      mockGithub = { type: 'waiting', code: 'ABCD-1234' } as typeof mockGithub;
      return '';
    });
    await press(tree, 'bring-enter-again');
    await later(1_100);
    expect(said(tree)).toContain('ABCD-1234');
    expect(mockSpace.bringCloudSpace).toHaveBeenCalledTimes(1);
    mockGithub = { type: 'signedIn', login: 'nora' };
    await later(5_100);
    expect(mockSpace.bringCloudSpace).toHaveBeenCalledTimes(2);
  });
});

describe('«Traer mi espacio»', () => {
  it('E128 · the copy is found, said, brought, and the library opens', async () => {
    const tree = await draw(<BringSpace />);
    await type(tree, 'cloud-address', 'https://example.test/copy');
    await press(tree, 'bring-look');
    expect(byId(tree, 'bring-found').length).toBeGreaterThan(0);
    await press(tree, 'bring-go');
    expect(JSON.parse(mockSpace.bringCloudSpace.mock.calls[0]![0 as never] as string)).toMatchObject({ address: 'https://example.test/copy', github: false, device: 'iPhone', join: false });
    await press(tree, 'bring-enter');
    expect(mockContext.reload).toHaveBeenCalled();
  });

  it('E128 · a download that is cut goes on by itself', async () => {
    mockSpace.bringCloudSpace.mockResolvedValueOnce(JSON.stringify({ type: 'refused', why: { type: 'cut', progress: { done: 3, total: 9, size: 0 } } }));
    const tree = await draw(<BringSpace />);
    await type(tree, 'cloud-address', 'https://example.test/copy');
    await press(tree, 'bring-look');
    await press(tree, 'bring-go');
    expect(byId(tree, 'bring-retry').length).toBeGreaterThan(0);
    await later(30_100);
    expect(mockSpace.bringCloudSpace).toHaveBeenCalledTimes(2);
    expect(byId(tree, 'bring-enter').length).toBeGreaterThan(0);
  });
});
