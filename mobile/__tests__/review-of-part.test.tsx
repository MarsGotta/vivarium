// The review of a part on the iPad, where the text and the sidebar stay beside it: the real Write with its panels and their hooks over a
// fake space, a fake page and a fake Mac. What was opened over a part, or asked about it, is of that part and of no other, and words she
// asks about are the ones she saw.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { CommentCard } from '@engine/bindings';

import Escribir from '../src/app/(shell)/escribir';
import type { Held, Shown } from '../src/editor/EditorView';
import { openPart } from '../src/space/routes';
import { SearchContext } from '../src/features/search/search-context';
import type { Block } from '../src/platform/blocks';
import { SearchSession } from '../src/features/search/search-model';
import { openResult } from '../src/features/search/open';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import mockNorm from './payloads/review/norm.json';

jest.mock('expo-file-system', () => require('../jest/files-fake').files);
jest.mock('../src/features/writing/cover-sources', () => ({}));
jest.mock('../src/features/publishing/outputs-folder', () => ({}));
/** The iPad's window, or the iPhone's. */
let mockWidth = 1366;
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ __esModule: true, default: () => ({ width: mockWidth, height: 1024, scale: 2, fontScale: 1 }) }));

/** The address of the writing screen, which is one and stays mounted: another screen that opens a part changes only this. */
let mockParams: Record<string, string> = {};
jest.mock('expo-router', () => {
  const React = jest.requireActual<typeof import('react')>('react');
  let redraw = () => undefined as void;
  const own = (params: Record<string, string>) => (mockParams = params, redraw());
  return {
    router: { back: jest.fn(), push: (to: { params: Record<string, string> }) => void (mockParams = to.params), navigate: (to: { params: Record<string, string> }) => void (mockParams = to.params) },
    useLocalSearchParams: () => {
      [, redraw] = React.useReducer((n: number) => n + 1, 0);
      return mockParams;
    },
    // As the router does it: the one adds to the address, the other puts another in its place.
    useNavigation: () => ({ setParams: (to: Record<string, string>) => own({ ...mockParams, ...to }), replaceParams: own }),
    useFocusEffect: (effect: () => undefined | (() => void)) => React.useEffect(effect, [effect]),
  };
});

/** The text of each part, which is its revision too, and the comments on it. */
let mockFiles: Record<string, string> = {};
let mockComments: Record<string, CommentCard[]> = {};
let mockReadOnly = false;
/** The changes asked of the comments, each over its revision. */
const mockNotes: [revision: string, action: object][] = [];
const mockBlocks = (text: string): Block[] => [{ kind: 'paragraph', id: 'b0', runs: [{ text, bold: false, italic: false } as never] }];
const mockDone = (value: unknown) => ({ tag: 'Done', inner: { json: JSON.stringify(value) } });
const mockSpace = {
  openPlace: () => undefined,
  openPart: (_w: string, id: string) => ({ id, label: id, reference: id, gender: 'feminine', status: 'draft', locked: false, blocksJson: JSON.stringify(mockBlocks(mockFiles[id]!)), verse: false, words: 2, readingMinutes: 1, revision: mockFiles[id], modifiedAt: 0 }),
  partStamp: (_w: string, id: string) => ({ revision: mockFiles[id], modifiedAt: 0 }),
  savePart: (_w: string, id: string, edits: string, revision: string) => {
    if (mockReadOnly) return { result: 'failed', detail: 'the folder is read only' };
    if (revision !== mockFiles[id]) return { result: 'conflict' };
    mockFiles[id] = (JSON.parse(edits) as [{ runs: [{ text: string }] }])[0].runs[0].text;
    return { result: 'saved', revision: mockFiles[id], readingMinutes: 1 };
  },
  recordVersion: () => undefined,
  keepUnsavedText: () => true,
  stillTyping: () => undefined,
  roots: () => JSON.stringify({ roots: [], groups: [] }),
  /** Each comment where its words are in the text now, or with no place once they are gone. */
  partComments: (_w: string, id: string, revision: string) => {
    if (revision !== mockFiles[id]) return { tag: 'Stale' };
    const placed = ({ comment }: CommentCard) => {
      const start = revision.indexOf(comment.quote);
      return { comment, ranges: start < 0 ? [] : [{ blockId: 'b0', start, end: start + comment.quote.length }] };
    };
    return mockDone((mockComments[id] ?? []).map(placed));
  },
  commentAction: (_w: string, id: string, revision: string, action: string) => {
    mockNotes.push([revision, JSON.parse(action) as object]);
    return mockDone({ revision: mockFiles[id], reading_minutes: 1, blocks: null, cards: [], recorded: true });
  },
  checkNorm: (_w: string, id: string) => mockDone({ ...mockNorm, slips: [], revision: mockFiles[id] }),
  unknownNames: () => mockDone([]),
  storyWarnings: () => mockDone([]),
  readingChoice: () => mockDone(null),
  storedConversation: (_w: string, id: string) => JSON.stringify({ id, title: 'Cartas', updatedAt: 'x', model: null, pinned: false, turns: [] }),
  partCover: () => '{"cover":null,"file":null}',
  partVersions: (_w: string, id: string) => {
    mockListed.push(id);
    return [];
  },
  changeDeliveries: (_w: string, moves: string) => {
    mockApproved.push((JSON.parse(moves) as [{ branchId: string }])[0].branchId);
    return mockDone({ undo: 'u1' });
  },
};
/** The parts whose versions were listed, and the ones that were approved. */
const mockListed: string[] = [];
const mockApproved: string[] = [];
const mockReading = { works: [], views: { w: { nodes: ['a.md', 'b.md'].map((id) => ({ id, label: id, publishable: true, container: false, level: { noun: 'parte', gender: 'feminine' }, summaries: [] })), readings: [], insert: {}, types: [] } } };
const mockReload = jest.fn();
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: mockReading, reload: mockReload }) }));
jest.mock('../src/features/writing/part-bridge', () => ({ savedFrom: (x: unknown) => x }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({ state: { conflicts: [] }, openSheet: () => undefined, now: () => undefined }) }));
jest.mock('../src/features/phone/sync', () => ({ ...jest.requireActual<object>('../src/features/phone/sync'), conflictOf: () => null }));

/** The conversations the Mac holds, what it waits for before it answers, and the requests of the chat it was sent. */
let mockTalks: object[] = [];
let mockThinks: Promise<void> | undefined;
const mockSent: { request: { text: string; branchId: string; selection: unknown } }[] = [];
/** What it was asked of the second reading, and of which part: another model is there to read, and never ends. */
const mockReads: [kind: string, part: string][] = [];
const mockReader = { enabled: true, connected: ['claude', 'codex'], reader: 'codex', writer: 'claude', sameModel: false, record: null };
const mockRun = { reader: 'codex', trigger: 'approve', passage: false, alone: false, writer: null, readings: [], done: 0, at: 'x', ended: null, resetAt: null, comments: 0, changed: 0 };
const mockClient = {
  ask: async (call: string) => {
    const asked = JSON.parse(call) as { type: string; ask: { kind: string; branchId: string } };
    await mockThinks;
    if (asked.type === 'secondReading') {
      mockReads.push([asked.ask.kind, asked.ask.branchId]);
      return { kind: 'reply', reply: { type: 'secondReading', enabled: true, offer: mockReader, run: asked.ask.kind === 'start' ? mockRun : null } };
    }
    return asked.type === 'conversations' ? { kind: 'reply', reply: { type: 'conversations', items: mockTalks } } : { kind: 'away' };
  },
  submit: (call: string) => {
    if (mockFull) throw new Error('the queue is full');
    mockSent.push(JSON.parse(call) as (typeof mockSent)[number]);
    return Promise.resolve({ kind: 'waiting', item: {} });
  },
};
let mockFull = false;
let mockPaired = true;
/** What waits for the Mac, whatever it is about. */
let mockQueue: object[] = [];
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ standing: 'ready', who: 'Claude', queue: mockQueue, client: mockPaired ? mockClient : null, refresh: () => undefined, flush: async () => undefined, onSent: () => () => undefined }) }));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ facts: { claude: true, codex: false } }) }));

/** The page: the text it was given, what it was sent, and what is selected in it. */
let mockShown: Shown | null = null;
let mockText = '';
let mockSelection: { quote: string; ranges: object[] } | null = null;
const mockHeld = (): Held => ({ edits: mockBlocks(mockText) as never, typed: 1, review: null as never, shown: mockShown });
let mockType: (text: string) => void = () => undefined;
jest.mock('../src/editor/EditorView', () => {
  const React = jest.requireActual<typeof import('react')>('react');
  return {
    EditorView: React.forwardRef((props: { shown: Shown | null; onEdit: () => void; onEdits: (held: Held) => void; onLoaded: () => void }, ref) => {
      mockType = (text) => {
        mockText = text;
        props.onEdit();
        props.onEdits(mockHeld());
      };
      React.useEffect(() => {
        mockShown = props.shown;
        if (!props.shown) return;
        mockText = (props.shown.blocks[0] as unknown as { runs: [{ text: string }] }).runs[0].text;
        props.onLoaded();
      }, [props.shown]);
      React.useImperativeHandle(ref, () => ({
        send: () => undefined,
        edits: async () => mockHeld(),
        ask: async ({ kind }: { kind: string }) => (kind === 'selection' ? { kind, selection: mockSelection } : kind === 'normSteps' ? { kind, spelled: [], slips: [] } : { kind, ranges: null, blocks: [], cursor: null }),
      }));
      return null;
    }),
  };
});
jest.mock('../src/features/writing/use-spelling', () => ({ useSpelling: () => ({ words: [], state: { count: 0, words: [] }, menu: null }) }));
jest.mock('../src/features/writing/use-two-versions', () => ({ useTwoVersions: () => ({ versions: null }) }));
jest.mock('../src/features/writing/write-cloud', () => ({ WriteCloud: () => null, VersionsAsked: () => null }));
jest.mock('../src/features/publishing/PublishWork', () => ({ PublishWork: () => null }));
jest.mock('../src/features/story/discoveries/named-early', () => ({ NamedEarly: () => null, useNamedEarly: () => [] }));
jest.mock('../src/features/search/strip', () => ({ SearchStrip: () => null }));

const comment = (id: string, quote: string, author: 'ai' | 'author' = 'ai'): CommentCard =>
  ({ comment: { id, author, label: 'oficio', root: null, quote, prefix: '', suffix: '', rationale: 'Mirar', proposal: null, status: 'open', reason: null, createdAt: '2026-12-15T08:12:00+00:00', thread: [] }, ranges: [] }) as unknown as CommentCard;
const words = (quote: string, start = 0) => ({ quote, ranges: [{ blockId: 'b0', start, end: start + quote.length }] });

let search: SearchSession;
const page = () => (
  <SearchContext.Provider value={search}>
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 1366, height: 1024 }, insets: { top: 0, left: 0, right: 0, bottom: 0 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
      <Escribir />
    </KimenThemeProvider>
  </SafeAreaProvider>
  </SearchContext.Provider>
);
/** What was asked before is answered, and what is drawn waits for its turn. */
const settle = () => act(async () => void (await jest.advanceTimersByTimeAsync(100)));
let tree!: renderer.ReactTestRenderer;
async function draw(go: () => void = () => openPart('w', 'a.md')) {
  go();
  act(() => void (tree = renderer.create(page())));
  await settle();
}
/** She presses something of another screen that opens a part here. */
async function from(go: () => void) {
  go();
  act(() => tree.update(page()));
  await settle();
}
/** She presses another part in the sidebar. */
const open = (part: string) => from(() => openPart('w', part));
const all = (id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string');
const there = (id: string) => all(id).length > 0;
async function press(id: string) {
  act(() => void (tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0]!.props.onPress as () => unknown)());
  await settle();
}
const composer = () => all('chat-input')[0]!.props.value as string;
/** The words drawn in a piece of the screen. */
const said = (id: string) => all(id).flatMap((node) => node.findAll((one) => String(one.type) === 'Text')).map((node) => node.children.filter((child) => typeof child === 'string').join('')).join('\n');
const selections = () => mockSent.map(({ request }) => request.selection);
const write = (text: string, field = 'chat-input') => act(() => void tree.root.findAll((node) => node.props.testID === field && typeof node.props.onChangeText === 'function')[0]!.props.onChangeText(text));

beforeAll(() => { (global as unknown as { window: unknown }).window ??= global; });
beforeEach(() => {
  jest.useFakeTimers();
  search = new SearchSession();
  search.opener = (result) => openResult(result, { work: 'w', view: null, partOfConversation: () => 'a.md' });
  mockFiles = { 'a.md': 'Nora bajó del faro.', 'b.md': 'Theo cerró la puerta.' };
  mockComments = { 'a.md': [comment('c1', 'Nora bajó')], 'b.md': [comment('c2', 'Theo cerró')] };
  mockSelection = null;
  mockReadOnly = false;
  mockFull = false;
  mockPaired = true;
  mockQueue = [];
  mockWidth = 1366;
  mockNotes.length = 0;
  mockTalks = [];
  mockThinks = undefined;
  mockSent.length = 0;
  mockListed.length = 0;
  mockApproved.length = 0;
  mockReads.length = 0;
});

describe('what is open over a part when another one is opened', () => {
  it('closes «Revisar», as on the Mac, and never leaves its place with nothing read', async () => {
    await draw();
    await press('bar-review');
    expect(there('now-craft') || there('now-clear')).toBe(true);
    await open('b.md');
    expect(there('panel-review')).toBe(false);
  });

  it('goes on with the comments of the part she opens', async () => {
    await draw();
    await press('bar-panel');
    await press('seg-comentarios');
    expect(there('comment-c1')).toBe(true);
    await open('b.md');
    expect([there('comment-c1'), there('comment-c2')]).toEqual([false, true]);
  });

  it('asks about the words she selected only in the part they are in', async () => {
    mockSelection = words('Nora bajó');
    await draw();
    await press('bar-panel');
    expect(there('chat-quote')).toBe(true);
    await open('b.md');
    expect(there('chat-quote')).toBe(false);
    write('¿Qué te parece?');
    await press('chat-send');
    expect(mockSent.map(({ request }) => [request.branchId, request.selection])).toEqual([['b.md', null]]);
  });

  it('shows of the questions that wait for the Mac the ones asked there, and one whose part is gone wherever she is in its work', async () => {
    const asked = (id: string, over: object = {}) => ({ id, at: '', workId: 'w', branchId: 'a.md', kind: 'chat', text: '¿Qué te parece?', state: 'waiting', reason: null, ...over });
    mockQueue = [asked('here'), asked('there', { branchId: 'b.md' }), asked('another-work', { workId: 'x' }), asked('of-the-tone', { branchId: 'tone.md' }), asked('gone', { branchId: 'c.md', state: 'refused' }), asked('a-draft', { kind: 'draft' })];
    const waits = () => mockQueue.map((item) => (item as { id: string }).id).filter((id) => there(`queued-${id}`));
    await draw();
    await press('bar-panel');
    expect(waits()).toEqual(['here', 'gone']);
    await open('b.md');
    expect(waits()).toEqual(['there', 'gone']);
  });

  it('leaves the answer to a comment in the part it is of', async () => {
    await draw();
    await press('bar-panel');
    await press('seg-comentarios');
    await press('reply-c1');
    expect(composer()).toContain('Nora bajó');
    await open('b.md');
    expect(composer()).toBe('');
  });

  it('never opens over it the conversation she asked for over the last one', async () => {
    let answered: () => void = () => undefined;
    mockThinks = new Promise((resolve) => (answered = resolve));
    mockTalks = [{ id: 'c1', title: 'Cartas', updatedAt: 'x', model: null, pinned: false, turns: [] }];
    await draw(() => void (mockParams = { work: 'w', part: 'a.md', conversation: 'c1', asked: '1' }));
    await open('b.md');
    act(() => answered());
    await settle();
    expect(there('chat-body')).toBe(false);
  });

  it('never opens over it again the conversation the search found over the last one', async () => {
    const found = { ordinal: 1, text: 'las cartas', matches: [], place: { area: 'conversations', conversationId: 'c1' }, at: { kind: 'message', turnId: 't1' } } as never;
    await draw(() => openPart('w', 'b.md'));
    const pressResult = () => from(() => act(() => search.openResult(found)));
    await pressResult();
    expect([mockParams.part, there('chat-body')]).toEqual(['a.md', true]);
    await press('bar-panel');
    await open('b.md');
    expect(there('chat-body')).toBe(false);
    await pressResult();
    expect([mockParams.part, there('chat-body')]).toEqual(['a.md', true]);
  });

  it('goes on as it was over a part she cannot leave yet, whose two texts she has not chosen between', async () => {
    await draw(() => openPart('w', 'a.md', 'La carta'));
    await press('bar-panel');
    await press('seg-comentarios');
    act(() => mockType('Nora bajó despacio del faro.'));
    mockFiles['a.md'] = 'Nora subió al faro.';
    await open('b.md');
    expect(mockParams).toEqual({ work: 'w', part: 'a.md', title: 'La carta' });
    expect(there('comment-c1')).toBe(true);
  });
});

describe('what another screen asks of a part', () => {
  const versions = (part: string) => from(() => openPart('w', part, part, 'versions'));
  const approve = (part: string) => from(() => openPart('w', part, part, 'approve'));

  it('is done over the part it was asked for, once it is in the page', async () => {
    await draw();
    await versions('b.md');
    expect([there('panel-versions'), mockListed]).toEqual([true, ['b.md']]);
    await approve('a.md');
    expect(mockReads).toEqual([['read', 'a.md'], ['start', 'a.md']]);
  });

  it('is done each time it is asked, and not again by itself', async () => {
    await draw(() => openPart('w', 'a.md', 'a.md', 'versions'));
    await press('panel-close');
    await from(() => undefined);
    expect(there('panel-versions')).toBe(false);
    await versions('a.md');
    expect(there('panel-versions')).toBe(true);
  });

  it('asks for the reading of the part she approves while the one she left is being read', async () => {
    await draw(() => openPart('w', 'a.md', 'a.md', 'approve'));
    await approve('b.md');
    expect(mockReads).toEqual([['read', 'a.md'], ['start', 'a.md'], ['read', 'b.md'], ['start', 'b.md']]);
    expect(mockApproved).toEqual([]);
  });

  it('is not done over the one she cannot leave, which stays in the page', async () => {
    await draw();
    act(() => mockType('Nora bajó despacio del faro.'));
    mockFiles['a.md'] = 'Nora subió al faro.';
    await versions('b.md');
    expect([there('panel-versions'), mockListed]).toEqual([false, []]);
  });
});

describe('the words she asks about', () => {
  it('are the ones of the text she took them from, saved with them', async () => {
    await draw();
    act(() => mockType('Ayer Nora bajó del faro.'));
    mockSelection = words('Nora bajó', 5);
    await press('bar-panel');
    write('¿Qué te parece?');
    await press('chat-send');
    expect(selections()).toEqual([{ revision: 'Ayer Nora bajó del faro.', ranges: [{ blockId: 'b0', start: 5, end: 14 }] }]);
    expect(there('chat-quote')).toBe(false);
  });

  it('are not sent once she has written in the text, where other words have their place: she keeps the question and asks again', async () => {
    await draw();
    mockSelection = words('Nora bajó');
    await press('bar-panel');
    act(() => mockType('Ayer Nora bajó del faro.'));
    write('¿Qué te parece?');
    await press('chat-send');
    expect(mockSent).toEqual([]);
    expect(said('chat-trouble')).toBe('El texto cambió. Vuelve a pedirlo.');
    expect([there('chat-quote'), composer()]).toEqual([true, '¿Qué te parece?']);
    mockSelection = words('Nora bajó', 5);
    await press('bar-panel');
    await press('bar-panel');
    await press('chat-send');
    expect(selections()).toEqual([{ revision: 'Ayer Nora bajó del faro.', ranges: [{ blockId: 'b0', start: 5, end: 14 }] }]);
  });

  it('are the ones of the comment wherever she has moved them since the list was read', async () => {
    mockComments['a.md'] = [comment('c1', 'Nora bajó', 'author')];
    await draw();
    await press('bar-panel');
    await press('seg-comentarios');
    act(() => mockType('Ayer Nora bajó del faro.'));
    await press('send-c1');
    expect(selections()).toEqual([{ revision: 'Ayer Nora bajó del faro.', ranges: [{ blockId: 'b0', start: 5, end: 14 }] }]);
  });

  it('are the ones a proposal is written over, wherever she has moved them since the list was read', async () => {
    const card = comment('c1', 'Nora bajó');
    mockComments['a.md'] = [{ ...card, comment: { ...card.comment, proposal: 'Nora salió' } }];
    await draw();
    await press('bar-panel');
    await press('seg-comentarios');
    act(() => mockType('Ayer Nora bajó del faro.'));
    await press('accept-c1');
    expect(mockNotes).toEqual([['Ayer Nora bajó del faro.', { kind: 'accept', id: 'c1', quote: 'Nora bajó', proposal: 'Nora salió', ranges: [{ blockId: 'b0', start: 5, end: 14 }] }]]);
  });

  it('go with no place when the comment has lost it', async () => {
    mockComments['a.md'] = [comment('c1', 'Theo subió', 'author')];
    await draw();
    await press('bar-panel');
    await press('seg-comentarios');
    await press('comments-loose');
    await press('send-c1');
    expect(selections()).toEqual([null]);
  });

  it('do not start the next question once the answer to a comment has gone', async () => {
    await draw();
    await press('bar-panel');
    await press('seg-comentarios');
    await press('reply-c1');
    await press('chat-send');
    expect(mockSent).toHaveLength(1);
    await press('bar-panel');
    await press('bar-panel');
    expect(composer()).toBe('');
  });

  it('stay hers while there is no Mac to ask', async () => {
    mockPaired = false;
    await draw();
    await press('bar-panel');
    write('¿Qué te parece?');
    await press('chat-send');
    expect(composer()).toBe('¿Qué te parece?');
  });

  it('stay hers when the question cannot be kept for the Mac', async () => {
    mockFull = true;
    await draw();
    await press('bar-panel');
    write('¿Qué te parece?');
    await press('chat-send');
    expect([said('chat-trouble'), composer()]).toEqual(['No se pudo enviar el mensaje.', '¿Qué te parece?']);
  });
});

it('keeps a note over the words she selected, and over no others when she has written in the text since', async () => {
  mockWidth = 393;
  await draw();
  mockSelection = words('Nora bajó');
  await press('tool-message-square-plus');
  write('¿Y Theo?', 'comment-text');
  await press('sheet-close');
  act(() => mockType('Ayer Nora bajó del faro.'));
  await press('nav-comments');
  await press('seg-comentarios');
  await press('comment-keep');
  expect(mockNotes).toEqual([]);
  expect(said('comment-draft')).toContain('El fragmento ha cambiado. Selecciónalo de nuevo para comentar.');
  await press('sheet-close');
  mockSelection = words('Nora bajó', 5);
  await press('tool-message-square-plus');
  expect(all('comment-text')[0]!.props.value).toBe('¿Y Theo?');
  await press('comment-keep');
  expect(mockNotes).toEqual([['Ayer Nora bajó del faro.', expect.objectContaining({ kind: 'note', text: '¿Y Theo?', ranges: [{ blockId: 'b0', start: 5, end: 14 }] })]]);
});

describe('«Marcar como publicada» that cannot begin', () => {
  it('says that what she wrote could not be saved', async () => {
    mockReadOnly = true;
    await draw();
    act(() => mockType('Nora bajó despacio del faro.'));
    await press('bar-publish');
    expect([there('panel-publish'), said('notice')]).toEqual([false, 'No se ha podido guardar la a.md. No se ha marcado como publicada.']);
  });

  it('says that the text changed outside', async () => {
    await draw();
    act(() => mockType('Nora bajó despacio del faro.'));
    mockFiles['a.md'] = 'Nora subió al faro.';
    await press('bar-publish');
    expect([there('panel-publish'), said('notice')]).toEqual([false, 'La a.md ha cambiado fuera de Vivarium. No se ha marcado como publicada.']);
  });
});
