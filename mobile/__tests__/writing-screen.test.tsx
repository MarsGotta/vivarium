// The writing screen against a file that changes behind it: the real Write and PartSaver over a fake space whose revision is the
// file's text, and a fake editor page. Her words are never dropped, and never written over what the file holds now.
import renderer, { act } from 'react-test-renderer';

import { SearchContext } from '../src/lib/search-context';
import { SearchSession } from '../src/model/search';

const mockRouter = { setParams: jest.fn(), back: jest.fn(), push: jest.fn() };
let mockFocus: () => undefined | (() => void) = () => undefined;
jest.mock('expo-router', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const React = require('react') as typeof import('react');
  return {
    router: mockRouter,
    useFocusEffect: (effect: () => undefined | (() => void)) => {
      mockFocus = effect;
      React.useEffect(effect, [effect]);
    },
  };
});
const mockLog: string[] = [];
const mockFiles: Record<string, string> = {};
let mockPlace: string | undefined;
let mockEditorText = '';
let mockLoads = 0;
let mockLost: () => void = () => undefined;
let mockReading: object | null = null;
let mockPorts: { reread: () => void | Promise<void> };
let mockOnEdit: () => void = () => undefined;
let mockLoaded: () => void = () => undefined;
const mockSpace = {
  openPlace: () => mockPlace,
  openPart: (_w: string, id: string) => ({ id, label: id, reference: id, gender: 'feminine', status: 'draft', locked: false, blocksJson: JSON.stringify([mockFiles[id]]), words: 2, readingMinutes: 1, revision: mockFiles[id], modifiedAt: 0 }),
  partStamp: (_w: string, id: string) => {
    if (mockFiles[id] === undefined) throw new Error('not found');
    return { revision: mockFiles[id], modifiedAt: 0 };
  },
  savePart: (_w: string, id: string, edits: string, revision: string) => {
    if (mockFiles[id] === undefined) return { result: 'failed', detail: 'not found' };
    if (revision !== mockFiles[id]) return { result: 'conflict' };
    mockFiles[id] = (JSON.parse(edits) as string[])[0] as string;
    mockLog.push(`save ${id} ${mockFiles[id]}`);
    return { result: 'saved', revision: mockFiles[id], words: 1, readingMinutes: 1, modifiedAt: 0 };
  },
  stillTyping: () => undefined,
  storedConversation: (_w: string, id: string) => JSON.stringify({ id, turns: [] }),
  recordVersion: () => undefined,
};
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: mockReading }) }));
jest.mock('../src/lib/part-bridge', () => ({ savedFrom: (x: unknown) => x }));
jest.mock('../src/lib/use-sync', () => ({ useSync: () => ({ state: { conflicts: [] }, openSheet: () => undefined }) }));
jest.mock('../src/model/sync', () => ({ conflictOf: () => null }));
jest.mock('../src/lib/ai-context', () => ({ useAi: () => ({ standing: 'none' }) }));
jest.mock('../src/ui/insets', () => ({ useInsets: () => ({ top: 0, bottom: 0 }) }));
jest.mock('../src/editor/EditorView', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const React = require('react') as typeof import('react');
  return {
    EditorView: React.forwardRef((props: { blocks: string[] | null; onEdit: () => void; onLost: () => void; onLoaded: () => void }, ref) => {
      mockLost = props.onLost;
      mockOnEdit = props.onEdit;
      mockLoaded = props.onLoaded;
      React.useEffect(() => {
        if (!props.blocks) return;
        mockEditorText = props.blocks[0] ?? '';
        mockLoads += 1;
      }, [props.blocks]);
      React.useImperativeHandle(ref, () => ({ send: () => undefined, edits: async () => ({ edits: [mockEditorText], review: null }), ask: async () => ({ cursor: null }) }));
      return null;
    }),
  };
});
jest.mock('../src/review/use-draft', () => ({ useDraft: (ports: never) => ((mockPorts = ports), { state: null, load: () => undefined }) }));
const mockTalks: string[] = [];
const mockChat = { openById: async (id: string) => void mockTalks.push(id), pick: (talk: { id: string }) => void mockTalks.push(talk.id) };
jest.mock('../src/review/use-chat', () => ({ useChat: () => mockChat }));
jest.mock('../src/review/use-reading', () => ({ useReading: () => ({}) }));
jest.mock('../src/review/use-second-reading', () => ({ useSecondReading: () => ({ open: false, run: null, line: null, notice: null, hush: () => undefined }) }));
jest.mock('../src/review/second-reading', () => ({ ReadingLine: () => null, ReadingSheet: () => null }));
jest.mock('../src/ui/board', () => ({ NoticeBar: () => null, useNotice: () => ({ notice: null, say: () => undefined, hush: () => undefined }) }));
jest.mock('../src/review/block-menu', () => ({ BlockMenu: () => null }));
jest.mock('../src/screens/publish/PublishWork', () => ({ PublishWork: () => null }));
jest.mock('../src/discoveries/named-early', () => ({ NamedEarly: () => null, useNamedEarly: () => [] }));
jest.mock('../src/review/use-spelling', () => ({ useSpelling: () => ({ words: [], state: {} }) }));
jest.mock('../src/review/use-review', () => ({
  useComments: () => ({ load: async () => undefined }),
  useNow: () => ({ typed: () => undefined, clear: () => undefined, report: null, steps: [] }),
  usePublish: () => ({}),
  useMentions: () => ({ catalogue: null, later: () => undefined, refresh: async () => undefined }),
}));
jest.mock('../src/review/panels', () => ({ ReviewPanel: () => null }));
jest.mock('../src/review/part-menu', () => ({ PartMenu: () => null }));
jest.mock('../src/review/use-addition', () => ({ useAddition: () => ({}) }));
jest.mock('../src/review/addition', () => ({ Addition: () => null, AdditionLine: () => null }));
jest.mock('../src/review/close', () => ({ CycleClose: () => null }));
jest.mock('../src/review/spelling-menu', () => ({ SpellingMenu: () => null }));
jest.mock('../src/review/draft', () => ({ DraftAsk: () => null, DraftBlock: () => null }));
// The header image has its own tests: the screen only draws it.
jest.mock('../src/review/use-cover', () => ({ useCover: () => ({ held: { cover: null, file: null }, hush: () => undefined }) }));
jest.mock('../src/review/use-outputs', () => ({ useOutputs: () => ({}) }));
jest.mock('../src/screens/cover', () => ({ HeaderImage: () => null }));
jest.mock('../src/screens/cover-popup', () => ({ CoverPopup: () => null }));
jest.mock('../src/screens/Roots', () => ({ openRoot: () => undefined }));
jest.mock('../src/screens/write-parts', () => ({ MetaLine: () => null, PartTitle: () => null, PrepareLine: () => null, Toolbar: () => null, WriteBar: () => null, useKeyboard: () => ({ shown: false, height: 0 }) }));
jest.mock('../src/shell/phone', () => ({ NavBar: () => null }));
jest.mock('../src/ui/kit', () => ({ Btn: () => null, Card: () => null, IconButton: () => null }));

jest.mock('../src/search/strip', () => ({ SearchStrip: () => null }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { Write } = require('../src/screens/Write') as typeof import('../src/screens/Write');
const tick = () => act(async () => { for (let i = 0; i < 20; i += 1) await Promise.resolve(); });

beforeAll(() => { (global as unknown as { window: unknown }).window ??= global; });
beforeEach(() => {
  mockLog.length = 0;
  mockTalks.length = 0;
  mockLoads = 0;
  mockReading = null;
  mockPlace = undefined;
  delete mockFiles['arco/a.md'];
  mockRouter.setParams.mockClear();
  mockFiles['a.md'] = 'como estaba';
  mockFiles['b.md'] = 'la otra parte';
  jest.useFakeTimers();
});

async function draw() {
  let tree!: renderer.ReactTestRenderer;
  act(() => { tree = renderer.create(<Write work="w" part="a.md" />); });
  await tick();
  return tree;
}
function type(text: string) {
  mockEditorText = text;
  act(() => mockOnEdit());
}
async function focus() {
  act(() => void mockFocus());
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
  expect(mockLoads).toBe(1);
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
  expect(mockRouter.setParams).toHaveBeenCalledWith({ work: 'w', part: 'arco/a.md' });
  act(() => tree.update(<Write work="w" part="arco/a.md" />));
  await tick();
  expect(mockEditorText).toBe('como estaba, y más');
  type('como estaba, y más todavía');
  await act(async () => void jest.advanceTimersByTime(2500));
  await tick();
  expect(mockFiles['arco/a.md']).toBe('como estaba, y más todavía');
});

it('keeps her words on screen when the part moved and changed behind them', async () => {
  await draw();
  type('lo que ella escribe');
  move();
  mockFiles['arco/a.md'] = 'lo del Mac';
  await focus();
  expect(mockEditorText).toBe('lo que ella escribe');
  expect(mockFiles['arco/a.md']).toBe('lo del Mac');
  expect(mockRouter.setParams).not.toHaveBeenCalled();
});

it('keeps her words on screen when the part is nowhere any more', async () => {
  await draw();
  type('lo que ella escribe');
  delete mockFiles['a.md'];
  await focus();
  expect(mockEditorText).toBe('lo que ella escribe');
  expect(mockRouter.setParams).not.toHaveBeenCalled();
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

it('opens the conversation of a note each time she asks for it, once the part it is about is in the editor', async () => {
  const tree = await draw();
  const ask = async (part: string, talkAt: string) => {
    act(() => tree.update(<Write work="w" part={part} asks={{ talk: 'c1', talkAt }} />));
    await tick();
  };
  await ask('b.md', '1');
  expect(mockTalks).toEqual(['c1']);
  await ask('b.md', '1');
  expect(mockTalks).toEqual(['c1']);
  await ask('b.md', '2');
  expect(mockTalks).toEqual(['c1', 'c1']);
});

it('opens the conversation of a result each time she opens the result', async () => {
  const session = new SearchSession();
  const result = { ordinal: 3, text: 'el faro', matches: [], place: { area: 'conversations', conversationId: 'c1' }, at: { kind: 'message', turnId: 't1' } } as never;
  act(() => void renderer.create(<SearchContext.Provider value={session}><Write work="w" part="a.md" /></SearchContext.Provider>));
  await tick();
  for (const times of [1, 2]) {
    act(() => session.travel(result));
    await tick();
    expect(mockTalks).toHaveLength(times);
  }
});
