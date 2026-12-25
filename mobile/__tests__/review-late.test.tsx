// What the Mac answers late, about the part she has left, changes nothing of the screen; and it writes only after her words are saved.
import renderer, { act } from 'react-test-renderer';

import { ai as words } from '../src/model/copy';

const mockCalls: string[] = [];
let mockAnswer: (value: unknown) => void = () => undefined;
const mockClient = {
  ask: (call: string, syncFirst: boolean) => {
    const { type } = JSON.parse(call) as { type: string };
    mockCalls.push(syncFirst ? `${type} after a sync` : type);
    return new Promise((resolve) => (mockAnswer = resolve));
  },
};
jest.mock('../src/lib/ai-context', () => ({ useAi: () => ({ client: mockClient, refresh: () => undefined, onSent: () => () => undefined }) }));
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ reload: () => undefined }) }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { useDraft } = require('../src/review/use-draft') as typeof import('../src/review/use-draft');
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { useChat } = require('../src/review/use-chat') as typeof import('../src/review/use-chat');

const saver = { current: { flush: async () => void mockCalls.push('flush') } };
let draft!: import('../src/review/use-draft').DraftController;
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
