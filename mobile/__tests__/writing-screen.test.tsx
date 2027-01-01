// The writing screen against a file that changes behind it: the real Write and PartSaver over a fake space whose revision is the
// file's text, and a fake editor page. Her words are never dropped, and never written over what the file holds now.
import { AppState, type AppStateStatus } from 'react-native';
import renderer, { act } from 'react-test-renderer';

import { disk, fault } from '../jest/files-fake';
import type { Held, Shown } from '../src/editor/EditorView';
import type { Block } from '../src/platform/blocks';

jest.mock('expo-file-system', () => require('../jest/files-fake').files);

const mockRouter = { back: jest.fn(), push: jest.fn() };
/** The route of the screen, which it keeps with the part whichever screen is in front. */
const mockRoute = { replaceParams: jest.fn() };
/** What each screen asks to be run while it is in front, with which screen it is: the one drawn last is in front. */
const mockInFront = new Map<() => undefined | (() => void), number>();
let mockScreens = 0;
/** The one in front comes to the front; what is returned takes it away. */
const mockFocus = () => {
  const front = Math.max(...mockInFront.values());
  const left = [...mockInFront].filter(([, screen]) => screen === front).map(([effect]) => effect());
  return () => left.forEach((leave) => leave?.());
};
jest.mock('expo-router', () => {
  const React = require('react') as typeof import('react');
  return {
    router: mockRouter,
    useNavigation: () => mockRoute,
    useFocusEffect: (effect: () => undefined | (() => void)) => {
      const [screen] = React.useState(() => mockScreens);
      React.useEffect(() => {
        mockInFront.set(effect, screen);
        const left = effect();
        return () => {
          mockInFront.delete(effect);
          left?.();
        };
      }, [effect, screen]);
    },
  };
});
// The iPhone's, whose way back is on the screen.
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ default: () => ({ width: 390, height: 844, scale: 3, fontScale: 1 }) }));
const mockLog: string[] = [];
const mockFiles: Record<string, string> = {};
/** The last text of a part that is gone, as the engine keeps it. */
const mockKept: Record<string, string> = {};
/** The texts of hers that are in a version and in no file. */
const mockVersions: string[] = [];
let mockKeepsVersions = true;
/** What the engine answers to a save while it takes none. */
let mockRefusal: { result: 'failed'; detail: string } | { result: 'locked' } | null = null;
let mockLocked = false;
/** The part the engine holds open, and the round in which it named its blocks: another one each time it opens a part it did not hold. */
let mockPlace: string | undefined;
let mockNames = 0;
/** The revision of the practice guide it opened last: the only one its save goes over. */
let mockGuide = '';
let mockEditorText = '';
/** The round of the names the page has. */
let mockPageNames = 0;
/** A text as the only block of its part, named by the round it was opened in. */
const mockBlocks = (text: string, names: number): Block[] => [{ kind: 'paragraph', id: `${names}`, runs: [{ text, bold: false, italic: false } as never] }];
const mockTextOf = ([block]: readonly Block[]) => ({ text: (block as Extract<Block, { kind: 'paragraph' }>).runs[0]!.text, names: Number(block!.id) });
/** The text the page has, and whether it answers what it is asked. */
let mockShown: Shown | null = null;
let mockAnswers = true;
/** What it was asked and has not answered; it never will when iOS ends it. */
const mockAsked: ((ended?: boolean) => void)[] = [];
const mockHeld = (): Held => ({ edits: mockBlocks(mockEditorText, mockPageNames) as never, typed: 1, review: null as never, shown: mockShown });
let mockOnEdits: (held: Held) => void = () => undefined;
/** Whose text the page was given, each time it was given one. */
const mockKeys: string[] = [];
let mockLost: () => void = () => undefined;
let mockReading: object | null = null;
let mockPorts: { reread: () => void | Promise<void> };
let mockOnEdit: () => void = () => undefined;
let mockLoaded: () => void = () => undefined;
const mockSpace = {
  openPlace: () => mockPlace,
  openPart: (work: string, id: string) => {
    const { revision } = mockSpace.partStamp(work, id);
    const place = JSON.stringify({ work, part: id });
    if (id === 'practice-guide') mockGuide = revision;
    else if (mockPlace !== place) {
      mockPlace = place;
      mockNames += 1;
    }
    return { id, label: id, reference: id, gender: 'feminine', status: 'draft', locked: mockLocked, blocksJson: JSON.stringify(mockBlocks(mockFiles[id]!, mockNames)), verse: false, words: 2, readingMinutes: 1, revision, modifiedAt: 0 };
  },
  partStamp: (_w: string, id: string) => {
    if (mockFiles[id] === undefined) throw new Error('not found');
    return { revision: mockFiles[id], modifiedAt: 0 };
  },
  savePart: (work: string, id: string, edits: string, revision: string) => {
    if (mockRefusal) return mockRefusal;
    // As the engine: only the part it holds, never over another text nor where the file is gone, and with the names it gave.
    if (id !== 'practice-guide' && mockPlace !== JSON.stringify({ work, part: id })) throw new Error('the branch is not the open one');
    if (revision !== mockFiles[id] || (id === 'practice-guide' && revision !== mockGuide)) return { result: 'conflict' };
    const hers = mockTextOf(JSON.parse(edits) as Block[]);
    if (hers.names !== mockNames) throw new Error('the edit refers to a block the document does not have');
    mockFiles[id] = hers.text;
    mockLog.push(`save ${id} ${mockFiles[id]}`);
    return { result: 'saved', revision: mockFiles[id], readingMinutes: 1 };
  },
  recoverPart: (_w: string, id: string) => {
    if (mockKept[id] === undefined) return { tag: 'Failed', inner: { detail: 'not found' } };
    mockFiles[id] = mockKept[id];
    return { tag: 'Done', inner: { json: 'null' } };
  },
  keepUnsavedText: (work: string, id: string, edits: string) => {
    if (mockPlace !== JSON.stringify({ work, part: id })) throw new Error('the branch is not the open one');
    if (!mockKeepsVersions) return false;
    mockVersions.push(mockTextOf(JSON.parse(edits) as Block[]).text);
    return true;
  },
  linkedSpace: () => 'el-mac',
  stillTyping: () => undefined,
  storedConversation: (_w: string, id: string) => JSON.stringify({ id, turns: [] }),
  recordVersion: () => void mockLog.push('version'),
  catchUpCloud: () => void mockLog.push('copy'),
};
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: mockReading }) }));
jest.mock('../src/features/writing/part-bridge', () => ({ savedFrom: (x: unknown) => x }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({ state: { conflicts: [] }, openSheet: () => undefined }) }));
jest.mock('../src/features/phone/sync', () => ({ conflictOf: () => null }));
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ standing: 'none' }) }));
jest.mock('../src/ui/insets', () => ({ useInsets: () => ({ top: 0, bottom: 0 }) }));
jest.mock('../src/editor/EditorView', () => {
  const React = require('react') as typeof import('react');
  return {
    EditorView: React.forwardRef((props: { shown: Shown | null; onEdit: () => void; onEdits: (held: Held) => void; onLost: () => void; onLoaded: () => void }, ref) => {
      mockLost = props.onLost;
      mockOnEdit = props.onEdit;
      mockOnEdits = props.onEdits;
      mockLoaded = props.onLoaded;
      React.useEffect(() => {
        mockShown = props.shown;
        if (!props.shown) return;
        mockEditorText = mockTextOf(props.shown.blocks).text;
        mockPageNames = mockTextOf(props.shown.over ?? props.shown.blocks).names;
        mockKeys.push(props.shown.key);
      }, [props.shown]);
      React.useImperativeHandle(ref, () => ({
        send: (message: { type: string; blocks: Block[] }) => { if (message.type === 'renumber') mockPageNames = mockTextOf(message.blocks).names; },
        edits: () => (mockAnswers ? Promise.resolve(mockHeld()) : new Promise((resolve, reject) => void mockAsked.push((ended) => (ended ? reject(new Error('closed by the system')) : resolve(mockHeld()))))),
        ask: async () => ({ cursor: null }),
      }));
      return null;
    }),
  };
});
jest.mock('../src/features/writing/use-draft', () => ({ useDraft: (ports: never) => ((mockPorts = ports), { state: null, load: () => undefined }) }));
const mockTalks: string[] = [];
const mockChat = { openById: async (id: string) => void mockTalks.push(id) };
jest.mock('../src/features/team/use-chat', () => ({ useChat: () => mockChat }));
jest.mock('../src/features/review/use-reading', () => ({ useReading: () => ({}) }));
jest.mock('../src/features/review/use-second-reading', () => ({ useSecondReading: () => ({ open: false, run: null, line: null, notice: null, hush: () => undefined }) }));
jest.mock('../src/features/review/second-reading', () => ({ ReadingLine: () => null, ReadingSheet: () => null }));
jest.mock('../src/ui/board', () => ({ NoticeBar: () => null, useNotice: () => ({ notice: null, say: () => undefined, hush: () => undefined }) }));
jest.mock('../src/features/writing/block-menu', () => ({ BlockMenu: () => null }));
jest.mock('../src/features/publishing/PublishWork', () => ({ PublishWork: () => null }));
jest.mock('../src/features/story/discoveries/named-early', () => ({ NamedEarly: () => null, useNamedEarly: () => [] }));
jest.mock('../src/features/writing/use-spelling', () => ({ useSpelling: () => ({ words: [], state: {} }) }));
jest.mock('../src/editor/part-ports', () => ({ quotedWords: async () => null }));
jest.mock('../src/features/review/use-review', () => ({
  useComments: () => ({ load: async () => undefined }),
  useNow: () => ({ typed: () => undefined, clear: () => undefined, report: null, steps: [] }),
  usePublish: () => ({}),
  useMentions: () => ({ catalogue: null, later: () => undefined, refresh: async () => undefined }),
}));
jest.mock('../src/features/writing/panels', () => ({ ReviewPanel: () => null }));
jest.mock('../src/features/writing/part-menu', () => ({ PartMenu: () => null }));
jest.mock('../src/features/roots/use-addition', () => ({ useAddition: () => ({}) }));
jest.mock('../src/features/roots/addition', () => ({ Addition: () => null, AdditionLine: () => null }));
jest.mock('../src/features/review/close', () => ({ CycleClose: () => null }));
jest.mock('../src/features/writing/spelling-menu', () => ({ SpellingMenu: () => null }));
jest.mock('../src/features/writing/draft', () => ({ DraftAsk: () => null, DraftBlock: () => null }));
// The header image has its own tests: the screen only draws it.
jest.mock('../src/features/writing/use-cover', () => ({ useCover: () => ({ held: { cover: null, file: null }, hush: () => undefined }) }));
jest.mock('../src/features/publishing/use-outputs', () => ({ useOutputs: () => ({}) }));
jest.mock('../src/features/writing/cover', () => ({ HeaderImage: () => null }));
jest.mock('../src/features/writing/cover-popup', () => ({ CoverPopup: () => null }));
jest.mock('../src/features/writing/write-parts', () => {
  const React = require('react') as typeof import('react');
  const drawn = (name: string) => (props: object) => React.createElement(name, props);
  return { LockLine: drawn('LockLine'), NotSavedLine: drawn('NotSavedLine'), MetaLine: () => null, PartTitle: () => null, PrepareLine: () => null, Toolbar: () => null, WriteBar: () => null, useKeyboard: () => ({ shown: false, height: 0 }) };
});
jest.mock('../src/ui/phone', () => {
  const React = require('react') as typeof import('react');
  return { NavBar: ({ back }: { back: object }) => React.createElement('NavBar', back) };
});
jest.mock('../src/ui/kit', () => {
  const React = require('react') as typeof import('react');
  return { Btn: (props: object) => React.createElement('Btn', props), Card: ({ children }: { children: unknown }) => children, IconButton: () => null };
});

jest.mock('../src/features/search/strip', () => ({ SearchStrip: () => null }));

const { Write } = require('../src/features/writing/Write') as typeof import('../src/features/writing/Write');
const { PartSession } = require('../src/features/writing/part-session') as typeof import('../src/features/writing/part-session');
const { LeavingKeeper } = require('../src/space/leaving') as typeof import('../src/space/leaving');
const tick = () => act(async () => { for (let i = 0; i < 20; i += 1) await Promise.resolve(); });
/** What waits on the device for its part, as the app finds it after it was closed. */
const { heldWords } = require('../src/space/held-words') as typeof import('../src/space/held-words');
const waits = (part = 'a.md') => {
  const held = heldWords({ space: 'el-mac', work: 'w', part });
  return held && mockTextOf(held.as.blocks).text;
};
/** The app goes to the background, or comes back. */
let mockApp: ((state: AppStateStatus) => void)[] = [];
const app = (state: AppStateStatus) => act(() => mockApp.forEach((hears) => hears(state)));

beforeAll(() => { (global as unknown as { window: unknown }).window ??= global; });
beforeEach(() => {
  disk.clear();
  fault.at = null;
  mockApp = [];
  jest.spyOn(AppState, 'addEventListener').mockImplementation((_event, hears) => {
    mockApp.push(hears as (state: AppStateStatus) => void);
    return { remove: () => void (mockApp = mockApp.filter((one) => one !== hears)) } as never;
  });
  act(() => void renderer.create(<LeavingKeeper />));
  mockAnswers = true;
  mockAsked.length = 0;
  mockLog.length = 0;
  mockVersions.length = 0;
  mockKeepsVersions = true;
  mockTalks.length = 0;
  mockKeys.length = 0;
  mockReading = null;
  mockRefusal = null;
  mockLocked = false;
  mockPlace = undefined;
  delete mockFiles['arco/a.md'];
  delete mockFiles['practice-guide'];
  delete mockKept['a.md'];
  mockRoute.replaceParams.mockClear();
  mockRouter.back.mockClear();
  mockFiles['a.md'] = 'como estaba';
  mockFiles['b.md'] = 'la otra parte';
  jest.useFakeTimers();
});

async function draw() {
  let tree!: renderer.ReactTestRenderer;
  mockScreens += 1;
  act(() => { tree = renderer.create(<Write work="w" part="a.md" />); });
  await tick();
  return tree;
}
/** She types, and pauses long enough for the page to say her text. */
function type(text: string) {
  mockEditorText = text;
  act(() => {
    mockOnEdit();
    mockOnEdits(mockHeld());
  });
}
/** The app was closed with everything it had in memory, and she opens it again on the part. */
async function relaunch() {
  jest.clearAllTimers();
  mockPlace = undefined;
  mockAnswers = true;
  return draw();
}
async function focus() {
  act(() => void mockFocus());
  await tick();
}
/** Two seconds without typing: what waits is saved. */
async function rest() {
  await act(async () => void jest.advanceTimersByTime(2500));
  await tick();
}
/** Another screen changed the space, or a sync did: the works are read again. */
async function readAgain(tree: renderer.ReactTestRenderer) {
  mockReading = { views: {} };
  act(() => tree.update(<Write work="w" part="a.md" />));
  await tick();
}
const said = (tree: renderer.ReactTestRenderer) => JSON.stringify(tree.toJSON());
const button = (tree: renderer.ReactTestRenderer, testID: string) => tree.root.findAll((node) => node.props.testID === testID && typeof node.type === 'string')[0];
async function press(tree: renderer.ReactTestRenderer, testID: string) {
  act(() => void (button(tree, testID)!.props.onPress as () => unknown)());
  await tick();
}

it('draws the shape of the text until the page has drawn it, and never over a text again', async () => {
  const gaps = (tree: renderer.ReactTestRenderer) => tree.root.findAll((node) => node.props.testID === 'gaps-text' && typeof node.type === 'string').length;
  const tree = await draw();
  expect(gaps(tree)).toBe(1);
  act(() => mockLoaded());
  expect(gaps(tree)).toBe(0);
  act(() => tree.update(<Write work="w" part="b.md" />));
  await tick();
  expect(gaps(tree)).toBe(0);
});

it('saves what waits when she leaves the screen', async () => {
  await draw();
  const blur = mockFocus();
  type('como estaba, y más');
  act(() => (blur as () => void)());
  await tick();
  expect(mockFiles['a.md']).toBe('como estaba, y más');
});

it('keeps the editor as she left it when the file did not change', async () => {
  await draw();
  await focus();
  expect(mockKeys).toHaveLength(1);
});

it('shows a part changed while she was elsewhere when she comes back', async () => {
  await draw();
  mockFiles['a.md'] = 'texto que trajo la sincronización';
  await focus();
  expect(mockEditorText).toBe('texto que trajo la sincronización');
});

it('shows a part a sync changed while it was on screen', async () => {
  const tree = await draw();
  mockFiles['a.md'] = 'texto que trajo la sincronización';
  mockReading = { views: {} };
  act(() => tree.update(<Write work="w" part="a.md" />));
  await tick();
  expect(mockEditorText).toBe('texto que trajo la sincronización');
});

it('keeps her unsaved words on screen, and the file, when both changed', async () => {
  await draw();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await focus();
  expect(mockEditorText).toBe('lo que ella escribe');
  expect(mockFiles['a.md']).toBe('lo del Mac');
});

/** A sync takes the part to another place. */
function move() {
  mockFiles['arco/a.md'] = mockFiles['a.md']!;
  delete mockFiles['a.md'];
  mockPlace = '{"work":"w","part":"arco/a.md"}';
}

it('goes with a part a sync took to another place, and saves there what she had typed', async () => {
  const tree = await draw();
  type('como estaba, y más');
  move();
  await focus();
  expect(mockFiles).toEqual({ 'arco/a.md': 'como estaba, y más', 'b.md': 'la otra parte' });
  expect(mockRoute.replaceParams).toHaveBeenCalledWith({ work: 'w', part: 'arco/a.md' });
  act(() => tree.update(<Write work="w" part="arco/a.md" />));
  await tick();
  expect(mockEditorText).toBe('como estaba, y más');
  type('como estaba, y más todavía');
  await act(async () => void jest.advanceTimersByTime(2500));
  await tick();
  expect(mockFiles['arco/a.md']).toBe('como estaba, y más todavía');
});

it('opens the part she presses while a sync takes the last one to another place, and saves that one there', async () => {
  const tree = await draw();
  type('como estaba, y más');
  move();
  act(() => tree.update(<Write work="w" part="b.md" />));
  await tick();
  expect(mockFiles['arco/a.md']).toBe('como estaba, y más');
  expect(mockRoute.replaceParams).not.toHaveBeenCalled();
  expect(mockEditorText).toBe('la otra parte');
});

/** The tree as the screen reads it: where the part is, and whether its type is verse. */
const reading = (id: string, verse: boolean) => ({ views: { w: { nodes: [{ id, publishable: true, level: { verse } }], types: [] } } });
async function reads(tree: renderer.ReactTestRenderer, id: string, verse: boolean) {
  mockReading = reading(id, verse);
  act(() => tree.update(<Write work="w" part="a.md" />));
  await tick();
}

it('keeps what she is typing when its type starts to be read as verse', async () => {
  const tree = await draw();
  await reads(tree, 'a.md', false);
  type('como estaba, y más');
  await reads(tree, 'a.md', true);
  expect(mockEditorText).toBe('como estaba, y más');
  await act(async () => void jest.advanceTimersByTime(2500));
  await tick();
  expect(mockFiles['a.md']).toBe('como estaba, y más');
});

it('takes the poem she is typing in to where a sync moved it, with her words and not the ones it opened with', async () => {
  mockReading = reading('a.md', true);
  const tree = await draw();
  type('como estaba, y un verso más');
  move();
  await reads(tree, 'arco/a.md', true);
  expect(mockFiles).toEqual({ 'arco/a.md': 'como estaba, y un verso más', 'b.md': 'la otra parte' });
  expect(mockEditorText).toBe('como estaba, y un verso más');
});

it('tells apart the documents of two works that have the same name', async () => {
  const tree = await draw();
  act(() => tree.update(<Write work="otra" part="a.md" />));
  await tick();
  expect(new Set(mockKeys).size).toBe(2);
});

it('keeps her words on screen when the part moved and changed behind them, and asks about it in its new place', async () => {
  const tree = await draw();
  type('lo que ella escribe');
  move();
  mockFiles['arco/a.md'] = 'lo del Mac';
  await focus();
  expect(mockRoute.replaceParams).toHaveBeenCalledWith({ work: 'w', part: 'arco/a.md' });
  act(() => tree.update(<Write work="w" part="arco/a.md" />));
  await tick();
  expect(mockEditorText).toBe('lo que ella escribe');
  expect(mockFiles['arco/a.md']).toBe('lo del Mac');
  expect(said(tree)).toContain('Hay dos versiones de arco/a.md');
});

it('never asks about, nor writes over, the part that takes the place hers had', async () => {
  const tree = await draw();
  type('como estaba, y más');
  move();
  mockFiles['a.md'] = 'la que va ahora ahí';
  // The two seconds are up before the works are read again.
  await rest();
  expect(mockFiles).toEqual({ 'a.md': 'la que va ahora ahí', 'arco/a.md': 'como estaba, y más', 'b.md': 'la otra parte' });
  expect(mockRoute.replaceParams).toHaveBeenCalledWith({ work: 'w', part: 'arco/a.md' });
  expect(said(tree)).not.toContain('Hay dos versiones');
});

it('leaves the page as it is, with what she can undo in it, when the route follows the part', async () => {
  const tree = await draw();
  move();
  await focus();
  act(() => tree.update(<Write work="w" part="arco/a.md" />));
  await tick();
  expect(mockKeys).toHaveLength(1);
  type('como estaba, y más');
  await rest();
  expect(mockFiles['arco/a.md']).toBe('como estaba, y más');
});

it('gives the page another text, with nothing of the last one to undo, for the part that took the place hers had', async () => {
  const tree = await draw();
  move();
  mockFiles['a.md'] = 'la que va ahora ahí';
  await focus();
  act(() => tree.update(<Write work="w" part="arco/a.md" />));
  await tick();
  act(() => tree.update(<Write work="w" part="a.md" />));
  await tick();
  expect(mockEditorText).toBe('la que va ahora ahí');
  expect(new Set(mockKeys).size).toBe(2);
});

it('goes on saving what she types when the engine no longer holds the part, as after an undo in the tree', async () => {
  await draw();
  mockPlace = undefined;
  type('como estaba, y más');
  await rest();
  expect(mockFiles['a.md']).toBe('como estaba, y más');
  expect(mockKeys).toHaveLength(1);
});

it('has the part open again as soon as the works are read again, for what is asked about it', async () => {
  const tree = await draw();
  mockPlace = undefined;
  await readAgain(tree);
  expect(mockPlace).toBe('{"work":"w","part":"a.md"}');
  expect(mockKeys).toHaveLength(1);
});

it('takes the part another writing screen opens for that screen\'s, and never for where hers went', async () => {
  await draw();
  type('como estaba, y más');
  const other = new PartSession(mockSpace as never, { page: () => null, asked: () => ({ work: 'w', part: 'b.md' }), go: () => undefined, changed: () => undefined });
  await other.open();
  await rest();
  expect(mockFiles).toEqual({ 'a.md': 'como estaba, y más', 'b.md': 'la otra parte' });
  expect(mockRoute.replaceParams).not.toHaveBeenCalled();
  expect(mockKeys).toHaveLength(1);
});

it('opens the part she asked for as soon as it is there, when it was not', async () => {
  delete mockFiles['a.md'];
  const tree = await draw();
  expect(button(tree, 'write-missing')).toBeDefined();
  mockFiles['a.md'] = 'recién llegada';
  await readAgain(tree);
  expect(button(tree, 'write-missing')).toBeUndefined();
  expect(mockEditorText).toBe('recién llegada');
});

it('opens again, when it is back, a part that was gone as the system took the page away', async () => {
  const tree = await draw();
  delete mockFiles['a.md'];
  mockPlace = undefined;
  act(() => mockLost());
  await tick();
  expect(button(tree, 'write-missing')).toBeDefined();
  mockFiles['a.md'] = 'como estaba';
  await readAgain(tree);
  expect(button(tree, 'write-missing')).toBeUndefined();
  type('como estaba, y más');
  await rest();
  expect(mockFiles['a.md']).toBe('como estaba, y más');
});

it('asks which text to keep when the engine let the part go and its file says something else', async () => {
  const tree = await draw();
  mockPlace = undefined;
  mockFiles['a.md'] = 'lo del Mac';
  type('lo que ella escribe');
  await rest();
  expect(mockFiles['a.md']).toBe('lo del Mac');
  expect(said(tree)).toContain('Hay dos versiones de a.md');
  await press(tree, 'keep-mine');
  expect(mockFiles['a.md']).toBe('lo que ella escribe');
});

it('saves by itself what it could not once the engine named the blocks anew behind the page', async () => {
  await draw();
  mockNames += 1;
  type('como estaba, y más');
  await rest();
  expect(mockFiles['a.md']).toBe('como estaba');
  await act(async () => void jest.advanceTimersByTime(5000));
  await tick();
  expect(mockFiles['a.md']).toBe('como estaba, y más');
});

it('says that a part she deleted from the tree is gone, and brings it back with her words when she asks', async () => {
  const tree = await draw();
  mockKept['a.md'] = mockFiles['a.md']!;
  delete mockFiles['a.md'];
  mockPlace = undefined;
  await readAgain(tree);
  type('lo que ella escribe');
  await rest();
  expect(said(tree)).toContain('a.md ya no está en su carpeta');
  await press(tree, 'recover-part');
  expect(mockFiles['a.md']).toBe('lo que ella escribe');
});

/** The practice guide, which is a document of the space and no part of a work. */
async function guide() {
  mockFiles['practice-guide'] = 'la guía';
  await draw();
  let tree!: renderer.ReactTestRenderer;
  mockScreens += 1;
  act(() => { tree = renderer.create(<Write work="" part="practice-guide" />); });
  await tick();
  return tree;
}

it('leaves the practice guide on screen whatever part the engine holds', async () => {
  await guide();
  await focus();
  type('la guía, y más');
  await rest();
  expect(mockRoute.replaceParams).not.toHaveBeenCalled();
  expect(mockFiles['practice-guide']).toBe('la guía, y más');
});

it('keeps her practice guide over the one another hand wrote, when she says so', async () => {
  const tree = await guide();
  type('la guía, y más');
  mockFiles['practice-guide'] = 'la guía de otro';
  await rest();
  expect(said(tree)).toContain('Hay dos versiones de practice-guide');
  // It has no versions, and none is promised.
  expect(said(tree)).not.toContain('Las dos se guardan');
  await press(tree, 'keep-mine');
  expect(mockFiles['practice-guide']).toBe('la guía, y más');
  expect(said(tree)).not.toContain('Hay dos versiones');
});

/** The part goes from the work while she writes in it; the engine keeps how it was. */
async function gone() {
  const tree = await draw();
  type('lo que ella escribe');
  mockKept['a.md'] = mockFiles['a.md']!;
  delete mockFiles['a.md'];
  await focus();
  await rest();
  return tree;
}

it('keeps her words on screen when the part is nowhere any more, and says it is gone', async () => {
  const tree = await gone();
  expect(mockEditorText).toBe('lo que ella escribe');
  expect(mockRoute.replaceParams).not.toHaveBeenCalled();
  expect(said(tree)).toContain('a.md ya no está en su carpeta');
  expect(said(tree)).not.toContain('Hay dos versiones');
});

it('brings a part that is gone back, with her words, when she asks for it', async () => {
  const tree = await gone();
  await press(tree, 'recover-part');
  expect(mockFiles['a.md']).toBe('lo que ella escribe');
  expect(said(tree)).not.toContain('ya no está');
});

it('says so when a part that is gone cannot be brought back, with her words still on screen', async () => {
  const tree = await gone();
  delete mockKept['a.md'];
  await press(tree, 'recover-part');
  expect(mockFiles['a.md']).toBeUndefined();
  expect(mockEditorText).toBe('lo que ella escribe');
  expect(said(tree)).toContain('No se ha podido');
});

it('saves her words with no question when the part comes back as it was', async () => {
  const tree = await gone();
  mockFiles['a.md'] = mockKept['a.md']!;
  await readAgain(tree);
  expect(mockFiles['a.md']).toBe('lo que ella escribe');
  expect(said(tree)).not.toContain('ya no está');
});

it('asks which text to keep when the part comes back saying something else', async () => {
  const tree = await gone();
  mockFiles['a.md'] = 'lo del Mac';
  await readAgain(tree);
  expect(mockFiles['a.md']).toBe('lo del Mac');
  expect(mockEditorText).toBe('lo que ella escribe');
  expect(said(tree)).toContain('Hay dos versiones de a.md');
});

it('says that a save did not go through, tries again by itself, and at once when she asks', async () => {
  const tree = await draw();
  mockRefusal = { result: 'failed', detail: 'disk full' };
  type('como estaba, y más');
  await rest();
  expect(said(tree)).toContain('NotSavedLine');
  mockRefusal = null;
  await act(async () => void jest.advanceTimersByTime(5000));
  await tick();
  expect(mockFiles['a.md']).toBe('como estaba, y más');
  expect(said(tree)).not.toContain('NotSavedLine');
  mockRefusal = { result: 'failed', detail: 'disk full' };
  type('como estaba, y más todavía');
  await rest();
  mockRefusal = null;
  act(() => (tree.root.findByType('NotSavedLine' as never).props.retry as () => void)());
  await tick();
  expect(mockFiles['a.md']).toBe('como estaba, y más todavía');
});

it('offers to open again a part the engine holds locked, with her words still on screen', async () => {
  const tree = await draw();
  mockRefusal = { result: 'locked' };
  mockLocked = true;
  type('como estaba, y más');
  await rest();
  expect(said(tree)).toContain('LockLine');
  expect(said(tree)).not.toContain('NotSavedLine');
  expect(mockEditorText).toBe('como estaba, y más');
});

it('saves what she typed while the Mac worked before the screen reads the part again', async () => {
  await draw();
  type('como estaba, y esto mientras el Mac aceptaba');
  await act(async () => void (await mockPorts.reread()));
  await tick();
  expect(mockFiles['a.md']).toBe('como estaba, y esto mientras el Mac aceptaba');
  expect(mockEditorText).toBe(mockFiles['a.md']);
});

it('does not load the part she left when the Mac answers late about it', async () => {
  const tree = await draw();
  const asked = mockPorts;
  act(() => tree.update(<Write work="w" part="b.md" />));
  await tick();
  await act(async () => void (await asked.reread()));
  await tick();
  expect(mockEditorText).toBe('la otra parte');
});

it('loads the file as it is now, not as it was opened, when the system takes the page away', async () => {
  await draw();
  type('como estaba, y un párrafo que se guardó');
  await act(async () => void jest.advanceTimersByTime(2500));
  await tick();
  act(() => mockLost());
  await tick();
  expect(mockEditorText).toBe('como estaba, y un párrafo que se guardó');
});

it('gives her back what no file has when the system takes the page away, and saves it', async () => {
  const tree = await draw();
  type('como estaba, y más');
  act(() => mockLost());
  await tick();
  expect(mockEditorText).toBe('como estaba, y más');
  expect(mockFiles['a.md']).toBe('como estaba');
  await rest();
  expect(mockFiles['a.md']).toBe('como estaba, y más');
  expect(said(tree)).not.toContain('Hay dos versiones');
});

it('goes on asking which text to keep, with hers on screen, when the system takes the page away meanwhile', async () => {
  const tree = await draw();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await rest();
  act(() => mockLost());
  await tick();
  expect(mockEditorText).toBe('lo que ella escribe');
  expect(said(tree)).toContain('Hay dos versiones de a.md');
  await press(tree, 'keep-mine');
  expect(mockFiles['a.md']).toBe('lo que ella escribe');
});

it('gives her back what no save took when she opens the part again after the app was closed, and saves it', async () => {
  await draw();
  mockRefusal = { result: 'failed', detail: 'disk full' };
  type('como estaba, y más');
  await rest();
  expect(waits()).toBe('como estaba, y más');
  await relaunch();
  expect(mockEditorText).toBe('como estaba, y más');
  mockRefusal = null;
  await rest();
  expect(mockFiles['a.md']).toBe('como estaba, y más');
  expect(waits()).toBeNull();
});

it('puts her last words in one version as the app leaves, and only then sends it to the copy', async () => {
  await draw();
  type('como estaba, y más');
  app('inactive');
  await tick();
  app('background');
  await tick();
  expect(mockLog).toEqual(['save a.md como estaba, y más', 'version', 'copy']);
  app('active');
  app('background');
  await tick();
  expect(mockLog.slice(3)).toEqual(['version', 'copy']);
});

it('puts her words on the device before the page answers, as the app may be closed on its way out', async () => {
  await draw();
  type('como estaba, y más');
  mockAnswers = false;
  app('inactive');
  expect(waits()).toBe('como estaba, y más');
  await relaunch();
  expect(mockEditorText).toBe('como estaba, y más');
});

it('asks which text to keep when the file changed while hers waited on the device', async () => {
  await draw();
  type('lo que ella escribe');
  mockAnswers = false;
  app('inactive');
  mockFiles['a.md'] = 'lo del Mac';
  const tree = await relaunch();
  await rest();
  expect(mockEditorText).toBe('lo que ella escribe');
  expect(mockFiles['a.md']).toBe('lo del Mac');
  expect(said(tree)).toContain('Hay dos versiones de a.md');
  await press(tree, 'follow-outside');
  expect(mockEditorText).toBe('lo del Mac');
  expect(waits()).toBeNull();
});

it('has what she typed in a version from the moment she is asked which text to go on with, and in one only', async () => {
  const tree = await draw();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await focus();
  expect(mockVersions).toEqual(['lo que ella escribe']);
  expect(said(tree)).toContain('Las dos se guardan: elige con cuál sigues.');
  await press(tree, 'follow-outside');
  expect(mockVersions).toEqual(['lo que ella escribe']);
  expect(mockEditorText).toBe('lo del Mac');
});

it('has also what she wrote after she was asked in a version before she goes on with the other text', async () => {
  const tree = await draw();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await focus();
  type('lo que ella escribe, y más');
  await press(tree, 'follow-outside');
  expect(mockVersions).toEqual(['lo que ella escribe', 'lo que ella escribe, y más']);
  expect([mockEditorText, mockFiles['a.md']]).toEqual(['lo del Mac', 'lo del Mac']);
});

it('stays on her text when what she wrote after she was asked can be in no version, and says no more that both are kept', async () => {
  const tree = await draw();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await focus();
  type('lo que ella escribe, y más');
  mockKeepsVersions = false;
  await press(tree, 'follow-outside');
  expect(mockEditorText).toBe('lo que ella escribe, y más');
  expect(said(tree)).toContain('Hay dos versiones de a.md');
  expect(said(tree)).not.toContain('Las dos se guardan');
  await press(tree, 'follow-outside');
  expect(mockEditorText).toBe('lo del Mac');
});

it('has the other text put in a version before hers goes over it', async () => {
  const tree = await draw();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await focus();
  mockLog.length = 0;
  await press(tree, 'keep-mine');
  expect(mockLog).toEqual(['version', 'save a.md lo que ella escribe']);
});

it('keeps hers when that is the last she chooses, although the page answers later for the choice before', async () => {
  const tree = await draw();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await focus();
  mockAnswers = false;
  await press(tree, 'follow-outside');
  await press(tree, 'keep-mine');
  mockAnswers = true;
  // Each answer is a message of its own.
  for (const answer of mockAsked.splice(0)) {
    answer();
    await tick();
  }
  expect([mockEditorText, mockFiles['a.md']]).toEqual(['lo que ella escribe', 'lo que ella escribe']);
});

it.each([
  ['iOS takes the page away', () => (act(() => mockLost()), true)],
  ['the engine lets the part go', () => ((mockPlace = undefined), false)],
])('asks her again when %s as she goes on with the other text, and puts hers in a version then', async (_, happens) => {
  const tree = await draw();
  mockKeepsVersions = false;
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await focus();
  mockKeepsVersions = true;
  mockAnswers = false;
  await press(tree, 'follow-outside');
  const ended = happens();
  mockAnswers = true;
  mockAsked.splice(0).forEach((answer) => answer(ended));
  await tick();
  expect(mockEditorText).toBe('lo que ella escribe');
  await press(tree, 'follow-outside');
  expect(mockVersions).toEqual(['lo que ella escribe']);
  expect(mockEditorText).toBe('lo del Mac');
});

it('makes no other version of the same words when she is asked again after the app was closed', async () => {
  const tree = await draw();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await focus();
  act(() => tree.unmount());
  const again = await relaunch();
  await rest();
  expect(said(again)).toContain('Las dos se guardan');
  expect(mockVersions).toEqual(['lo que ella escribe']);
});

it('does not say that both are kept when no version can be made of hers, and goes on with the other when she chooses it', async () => {
  const tree = await draw();
  mockKeepsVersions = false;
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await focus();
  expect(said(tree)).toContain('Hay dos versiones de a.md');
  expect(said(tree)).not.toContain('Las dos se guardan');
  await press(tree, 'follow-outside');
  expect(mockVersions).toEqual([]);
  expect(mockEditorText).toBe('lo del Mac');
});

it('asks nothing when the save had gone through as the app was closed', async () => {
  await draw();
  type('como estaba, y más');
  mockAnswers = false;
  app('inactive');
  mockFiles['a.md'] = 'como estaba, y más';
  const tree = await relaunch();
  expect(waits()).toBeNull();
  mockFiles['a.md'] = 'lo del Mac';
  await focus();
  expect(mockEditorText).toBe('lo del Mac');
  expect(said(tree)).not.toContain('Hay dos versiones');
});

it('shows her words for a part that is gone by the time she opens it again, and never puts them in the one the engine holds', async () => {
  let tree = await draw();
  type('lo que ella escribe');
  mockAnswers = false;
  app('inactive');
  mockKept['a.md'] = mockFiles['a.md']!;
  delete mockFiles['a.md'];
  jest.clearAllTimers();
  mockAnswers = true;
  mockScreens += 1;
  act(() => { tree = renderer.create(<Write work="w" part="b.md" />); });
  await tick();
  act(() => tree.update(<Write work="w" part="a.md" />));
  await tick();
  expect(mockEditorText).toBe('lo que ella escribe');
  await rest();
  expect(said(tree)).toContain('a.md ya no está en su carpeta');
  expect(mockRoute.replaceParams).not.toHaveBeenCalled();
  expect(mockFiles).toEqual({ 'b.md': 'la otra parte' });
  await press(tree, 'recover-part');
  expect(mockFiles['a.md']).toBe('lo que ella escribe');
});

it('keeps on the device what she types on without a rest, and nothing while the saves go through', async () => {
  await draw();
  for (let second = 0; second < 6; second += 1) {
    type(`como estaba, y ${second} más`);
    await act(async () => void jest.advanceTimersByTime(1000));
  }
  expect(waits()).toBe('como estaba, y 5 más');
  await rest();
  expect(waits()).toBeNull();
  disk.clear();
  type('como estaba');
  await rest();
  expect(disk.size).toBe(0);
});

it('takes what waits on the device to where a sync moved the part', async () => {
  await draw();
  mockRefusal = { result: 'failed', detail: 'disk full' };
  type('como estaba, y más');
  await rest();
  move();
  await focus();
  expect([waits(), waits('arco/a.md')]).toEqual([null, 'como estaba, y más']);
});

it('keeps what waits for each of two parts that a sync makes change places', async () => {
  const tree = await draw();
  mockRefusal = { result: 'failed', detail: 'disk full' };
  act(() => tree.update(<Write work="w" part="b.md" />));
  await tick();
  type('la otra parte, y más');
  await rest();
  act(() => tree.update(<Write work="w" part="a.md" />));
  await tick();
  type('como estaba, y más');
  await rest();
  [mockFiles['a.md'], mockFiles['b.md']] = [mockFiles['b.md']!, mockFiles['a.md']!];
  mockPlace = '{"work":"w","part":"b.md"}';
  await focus();
  expect([waits('a.md'), waits('b.md')]).toEqual(['la otra parte, y más', 'como estaba, y más']);
});

it('never saves in a part what the page still has of the last one', async () => {
  await draw();
  const last = mockHeld();
  type('como estaba, y más');
  mockAnswers = false;
  app('inactive');
  const again = await relaunch();
  // The page answers with the text it had before this one, and says so.
  const now = [mockShown, mockEditorText] as const;
  [mockShown, mockEditorText] = [last.shown, 'la otra parte'];
  act(() => mockOnEdits(mockHeld()));
  await rest();
  expect(mockFiles['a.md']).toBe('como estaba');
  [mockShown, mockEditorText] = now;
  await act(async () => void jest.advanceTimersByTime(5000));
  await tick();
  expect(mockFiles['a.md']).toBe('como estaba, y más');
  expect(said(again)).not.toContain('Hay dos versiones');
});

/** She presses «Atrás». */
async function goBack(tree: renderer.ReactTestRenderer) {
  act(() => (tree.root.findByType('NavBar' as never).props.onPress as () => void)());
  await tick();
}
/** She types a word more, and the page has not said it yet. */
function typeOn(text: string) {
  mockEditorText = text;
  act(() => mockOnEdit());
}

it('stays on her text when «Atrás» finds that the file says something else, until she has chosen', async () => {
  const tree = await draw();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await goBack(tree);
  expect(mockRouter.back).not.toHaveBeenCalled();
  expect(said(tree)).toContain('Hay dos versiones de a.md');
  await press(tree, 'keep-mine');
  await goBack(tree);
  expect(mockRouter.back).toHaveBeenCalledTimes(1);
  expect(mockFiles['a.md']).toBe('lo que ella escribe');
});

it('leaves with «Atrás» a text its folder does not take only once every word of it is on the device', async () => {
  const tree = await draw();
  mockRefusal = { result: 'failed', detail: 'disk full' };
  type('como estaba, y más');
  await rest();
  typeOn('como estaba, y más todavía');
  fault.at = 'write';
  await goBack(tree);
  expect(mockRouter.back).not.toHaveBeenCalled();
  expect(said(tree)).toContain('NotSavedLine');
  fault.at = null;
  await goBack(tree);
  expect(mockRouter.back).toHaveBeenCalledTimes(1);
  expect(waits()).toBe('como estaba, y más todavía');
});

it('leaves with «Atrás» a part that is gone, with her words on the device', async () => {
  const tree = await gone();
  await goBack(tree);
  expect(mockRouter.back).toHaveBeenCalledTimes(1);
  expect(waits()).toBe('lo que ella escribe');
});

it('opens the part she presses while the folder takes nothing, with the words of the last one on the device', async () => {
  const tree = await draw();
  mockRefusal = { result: 'failed', detail: 'disk full' };
  type('como estaba, y más');
  act(() => tree.update(<Write work="w" part="b.md" />));
  await tick();
  expect(mockEditorText).toBe('la otra parte');
  expect(mockRoute.replaceParams).not.toHaveBeenCalled();
  expect(waits()).toBe('como estaba, y más');
});

it('comes back to the part whose two texts she has not chosen between when she presses another', async () => {
  const tree = await draw();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  act(() => tree.update(<Write work="w" part="b.md" />));
  await tick();
  expect(mockRoute.replaceParams).toHaveBeenCalledWith({ work: 'w', part: 'a.md' });
  expect(mockEditorText).toBe('lo que ella escribe');
});

it('puts on the device what she typed while she was asked, when she leaves the screen any other way', async () => {
  await draw();
  const blur = mockFocus();
  type('lo que ella escribe');
  mockFiles['a.md'] = 'lo del Mac';
  await rest();
  typeOn('lo que ella escribe, y más');
  act(() => (blur as () => void)());
  await tick();
  expect(waits()).toBe('lo que ella escribe, y más');
});

it('holds nothing once the screen goes away with the space she was in, whose words she was told would go', async () => {
  const tree = await draw();
  type('como estaba, y más');
  act(() => tree.unmount());
  await tick();
  expect(waits()).toBeNull();
});

it('opens the conversation of a note each time she asks for it, once the part it is about is in the editor', async () => {
  const tree = await draw();
  const ask = async (part: string, asked: string) => {
    act(() => tree.update(<Write work="w" part={part} request={{ conversation: 'c1', asked }} />));
    await tick();
  };
  await ask('b.md', '1');
  expect(mockTalks).toEqual(['c1']);
  await ask('b.md', '1');
  expect(mockTalks).toEqual(['c1']);
  await ask('b.md', '2');
  expect(mockTalks).toEqual(['c1', 'c1']);
});
