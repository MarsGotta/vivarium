// «Abrir la conversación» of a note: the chat opens on it as the Mac tells it, and away from the Mac as this device holds it.
import renderer, { act } from 'react-test-renderer';
import type { Conversation } from '@engine/bindings';

const talk = (title: string) => ({ version: 1, id: 'c1', title, updatedAt: '2026-12-14T20:00:00+01:00', turns: [] }) as unknown as Conversation;
let mockAnswer: unknown;
const mockClient = { ask: async () => mockAnswer };
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ client: mockClient, queue: [], standing: 'ready', refresh: () => undefined, onSent: () => () => undefined }) }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ reload: () => undefined }) }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { useChat } = require('../src/features/team/use-chat') as typeof import('../src/features/team/use-chat');

let held: Conversation | null;
const space = { storedConversation: () => JSON.stringify(held) };
let chat: ReturnType<typeof useChat>;
function Screen() {
  chat = useChat({ space, work: 'mareas', part: 'p1', saver: { current: null } } as never);
  return null;
}
const open = async () => {
  act(() => void renderer.create(<Screen />));
  await act(async () => chat.openById('c1'));
  return chat.current?.title;
};

it('opens it as the Mac tells it, or as the device holds it with no Mac', async () => {
  held = talk('En el móvil');
  mockAnswer = { kind: 'reply', reply: { type: 'conversations', items: [talk('En el Mac')] } };
  expect(await open()).toBe('En el Mac');
  mockAnswer = { kind: 'away' };
  expect(await open()).toBe('En el móvil');
  held = null;
  expect(await open()).toBeUndefined();
});

it('opens nothing the Mac no longer has', async () => {
  held = talk('En el móvil');
  mockAnswer = { kind: 'reply', reply: { type: 'conversations', items: [] } };
  expect(await open()).toBeUndefined();
});
