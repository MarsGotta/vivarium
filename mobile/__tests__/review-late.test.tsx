// What the Mac answers late, about the part she has left, changes nothing of the screen; and it writes only after her words are saved.
import renderer, { act } from 'react-test-renderer';

import { ai as words } from '../src/copy/copy';
import { useChat } from '../src/features/team/use-chat';
import { type DraftController, useDraft } from '../src/features/writing/use-draft';
import { useReading } from '../src/features/review/use-reading';
import { useComments, useNow, usePublish } from '../src/features/review/use-review';
import mockNorm from './payloads/review/norm.json';

const mockCalls: string[] = [];
let mockAnswer: (value: unknown) => void = () => undefined;
const mockClient = {
  ask: (call: string, syncFirst: boolean) => {
    const { type } = JSON.parse(call) as { type: string };
    mockCalls.push(syncFirst ? `${type} after a sync` : type);
    return new Promise((resolve) => (mockAnswer = resolve));
  },
  submit: (call: string) => {
    mockCalls.push((JSON.parse(call) as { request: { conversationId: string } }).request.conversationId);
    return Promise.resolve({ kind: 'waiting' });
  },
};
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ client: mockClient, queue: [], refresh: () => undefined, onSent: () => () => undefined }) }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ reload: () => undefined }) }));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ facts: null }) }));

const saver = { current: { flush: async () => void mockCalls.push('flush') } };
let draft!: DraftController;
function Probe({ part }: { part: string }) {
  draft = useDraft({ work: 'w', part, saver, reread: () => undefined } as never);
  return null;
}

beforeEach(() => void (mockCalls.length = 0));

it('saves before asking the Mac to write, and drops an answer about the part she left', async () => {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(<Probe part="a.md" />);
  });
  await act(async () => void draft.discard('d1'));
  expect(mockCalls).toEqual(['flush', 'draft after a sync']);
  act(() => tree.update(<Probe part="b.md" />));
  await act(async () => mockAnswer({ kind: 'reply', reply: { type: 'draft', state: { stage: 'ready' } } }));
  expect(draft.state).toBeNull();
});

let chat!: ReturnType<typeof useChat>;
function ChatProbe({ part }: { part: string }) {
  chat = useChat({ work: 'w', part, saver, reread: () => undefined } as never);
  return null;
}

it('still brings here what the Mac wrote for a chat proposal when she has moved to another part', async () => {
  const conversation = { id: 'c1', turns: [] };
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(<ChatProbe part="a.md" />);
  });
  act(() => chat.pick(conversation as never));
  await act(async () => void chat.decide({ id: 'p1', proposal: { id: 'p1', target: 'w/a.md' } } as never, 'apply'));
  act(() => tree.update(<ChatProbe part="b.md" />));
  mockCalls.length = 0;
  await act(async () => mockAnswer({ kind: 'reply', reply: { type: 'conversation', conversation } }));
  expect(mockCalls).toEqual(['conversation after a sync']);
  expect(chat.current).toBeNull();
});

it('asks in the conversation she wrote the question in, though she opens another one while her text is saved', async () => {
  let saved: () => void = () => undefined;
  const slow = { current: { flush: () => new Promise<void>((resolve) => (saved = resolve)) } };
  function Slow() {
    chat = useChat({ work: 'w', part: 'a.md', saver: slow, reread: () => undefined } as never);
    return null;
  }
  act(() => void renderer.create(<Slow />));
  act(() => chat.pick({ id: 'c1', turns: [] } as never));
  act(() => void chat.send('¿Qué te parece?', null));
  act(() => chat.pick({ id: 'c2', turns: [] } as never));
  await act(async () => saved());
  expect(mockCalls).toEqual(['c1']);
});

it('tells the button that asked why the Mac did not do it, and leaves the place as it was', async () => {
  act(() => void renderer.create(<Probe part="a.md" />));
  let ended: unknown;
  await act(async () => void draft.accept('d1').then((outcome) => (ended = outcome)));
  expect(draft.busy).toBe(true);
  await act(async () => mockAnswer({ kind: 'away' }));
  expect(ended).toEqual({ failed: words.decisionNeedsMac });
  expect([draft.busy, draft.trouble]).toEqual([false, null]);

  act(() => void renderer.create(<ChatProbe part="a.md" />));
  act(() => chat.pick({ id: 'c1', turns: [] } as never));
  await act(async () => void chat.decide({ id: 'p1', proposal: { id: 'p1', target: 'w/a.md' } } as never, 'apply').then((outcome) => (ended = outcome)));
  expect(chat.deciding).toBe('p1');
  await act(async () => mockAnswer({ kind: 'reply', reply: { type: 'refused', reason: 'stale' } }));
  expect(ended).toEqual({ failed: words.refusals.stale });
  expect([chat.deciding, chat.trouble]).toEqual([null, null]);
});

it('knows whether there is a conversation only once the Mac has said it, or could not be asked', async () => {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(<ChatProbe part="a.md" />)));
  expect(chat.asking).toBe(true);
  await act(async () => void chat.load());
  expect(chat.asking).toBe(true);
  await act(async () => mockAnswer({ kind: 'away' }));
  expect([chat.asking, chat.lost]).toEqual([false, true]);
  act(() => tree.update(<ChatProbe part="b.md" />));
  expect(chat.asking).toBe(true);
});

/** A review over one part and then another, whose page and saves answer when the test says. */
describe('what the page or a save answers late', () => {
  const done = (value: unknown) => ({ tag: 'Done', inner: { json: JSON.stringify(value) } });
  const card = (part: string) => ({ comment: { id: part }, ranges: [] });
  const wrote: string[] = [];
  const space = {
    partComments: (_w: string, part: string) => done([card(part)]),
    checkNorm: (_w: string, part: string) => done({ ...mockNorm, revision: part }),
    unknownNames: () => done([]),
    storyWarnings: () => done([]),
    readingChoice: () => done(null),
    fixNorm: (_w: string, part: string) => (wrote.push(`fixed ${part}`), done({ revision: 'r', readingMinutes: 1 })),
    publishPart: (_w: string, part: string) => (wrote.push(`published ${part}`), done({ revision: 'r', readingMinutes: 1 })),
  };
  /** What the page was sent, and the answer it owes. */
  const sent: string[] = [];
  let answer: (value: object) => void = () => undefined;
  const editor = { current: { send: ({ type }: { type: string }) => void sent.push(type), ask: () => new Promise<object>((resolve) => (answer = resolve)) } };
  let saves: (() => void)[] = [];
  /** Each part has its own saver, as in the app: what is written over one is told to that one. */
  const saverOf = (part: string) => ({ revision: part, state: 'saved', changedOutside: false, flush: () => new Promise<void>((resolve) => saves.push(resolve)), written: () => void wrote.push(`told ${part}`) });
  const open = { current: saverOf('a.md') };
  const saved = () => act(async () => void saves.splice(0).forEach((resolve) => resolve()));

  let held!: { comments: ReturnType<typeof useComments>; now: ReturnType<typeof useNow>; publish: ReturnType<typeof usePublish>; reading: ReturnType<typeof useReading> };
  const readings = [{ id: 'craft', chosen: true }];
  function ReviewProbe({ part }: { part: string }) {
    const ports = { space, work: 'w', part, editor, saver: open, readings, reread: () => undefined } as never;
    held = { comments: useComments(ports), now: useNow(ports), publish: usePublish(ports), reading: useReading(ports, false, async () => undefined) };
    return null;
  }
  let tree!: renderer.ReactTestRenderer;
  const move = () => {
    open.current = saverOf('b.md');
    act(() => tree.update(<ReviewProbe part="b.md" />));
    sent.length = 0;
  };
  beforeEach(() => {
    wrote.length = 0;
    saves = [];
    open.current = saverOf('a.md');
    act(() => void (tree = renderer.create(<ReviewProbe part="a.md" />)));
  });

  it('puts no comments of the part she left over the next one', async () => {
    act(() => void held.comments.load());
    move();
    await saved();
    expect([held.comments.cards, sent]).toEqual([null, []]);
  });

  it('draws nothing of its check over the next one', async () => {
    act(() => void held.now.run());
    move();
    await saved();
    expect([held.now.report, sent]).toEqual([null, []]);
  });

  it('corrects nothing in the text she has gone to', async () => {
    act(() => void held.now.run());
    await saved();
    await act(async () => answer({ spelled: [], slips: mockNorm.slips.map((slip) => ({ slip, passage: [{ text: slip.kind }] })) }));
    act(() => void held.now.fixAll());
    await saved();
    move();
    await act(async () => answer({ placements: [] }));
    expect([wrote, sent]).toEqual([[], []]);
  });

  it('marks nothing published once she has gone to another part', async () => {
    act(() => void held.publish.mark());
    await saved();
    move();
    await act(async () => answer({ review: null }));
    expect(wrote).toEqual([]);
  });

  it('does not say that the next part is being read', async () => {
    act(() => void held.reading.start());
    await saved();
    await act(async () => answer({ ranges: null }));
    move();
    await act(async () => mockAnswer({ kind: 'reply', reply: { type: 'stopped' } }));
    expect(held.reading.running).toBe(false);
  });
});
