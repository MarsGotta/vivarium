// E82: the chat at the whole screen of the iPad: the work's conversations, and her place kept on the way there and back.
import renderer, { act } from 'react-test-renderer';

import { ChatPlace } from '../src/features/team/chat-place';

jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: null, reload: () => undefined }) }));
jest.mock('../src/features/team/chat', () => ({ ChatBody: (props: { hold: string; chip: string | null }) => {
  mockBody = props;
  return null;
} }));
let mockBody: { hold: string; chip: string | null };
jest.mock('../src/ui/insets', () => ({ useInsets: () => ({ top: 0, bottom: 0 }) }));
jest.mock('../src/ui/Icon', () => ({ Icon: () => null }));
jest.mock('../src/ui/modal', () => ({ AppModal: ({ children }: { children: unknown }) => children }));
jest.mock('../src/ui/kit', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const { Pressable } = require('react-native') as typeof import('react-native');
  return { IconButton: ({ testID, onPress }: { testID: string; onPress: () => void }) => <Pressable testID={testID} onPress={onPress} /> };
});

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { WholeChat } = require('../src/features/team/chat-window') as typeof import('../src/features/team/chat-window');

const now = new Date('2026-12-15T12:00:00Z');
const conversation = (id: string, title: string, updatedAt: string, question: string, pinned = false) => ({
  id, title, updatedAt, pinned, turns: [{ question, quote: null, answer: 'Una respuesta.', branch: null }],
});
const rows = [
  conversation('a', 'La sospecha de Theo', '2026-12-15T10:00:00Z', '¿Y si Iris ve el fajo?'),
  conversation('b', 'Plan del capítulo 8', '2026-12-12T10:00:00Z', 'Falta Vera en la cocina'),
  conversation('c', 'Nombres para el coro', '2026-11-01T10:00:00Z', 'Ninguno convence'),
];
const picked: unknown[] = [];
const chat = { conversations: rows, current: rows[0], running: false, load: async () => undefined, pick: (row: unknown) => void picked.push(row) };
let beside = true;
const space = { conversationsBeside: (next: boolean | undefined) => (next === undefined ? beside : (beside = next)) };
const back = jest.fn();

let tree: renderer.ReactTestRenderer;
const said = () => JSON.stringify(tree.toJSON());
const find = (testID: string) => tree.root.findAll((one) => one.props.testID === testID && typeof one.type === 'string');
const press = (testID: string) => act(() => tree.root.findAll((one) => one.props.testID === testID && typeof one.props.onPress === 'function')[0]!.props.onPress());
const draw = () => act(() => {
  tree = renderer.create(<WholeChat chat={chat as never} space={space} place={new ChatPlace()} hold="w/p" part="8 (III)" quoted={null} onClearQuote={() => undefined} onSent={() => undefined} prefill={null} onBack={back} pages={[]} />);
});

beforeEach(() => {
  jest.useFakeTimers({ now });
  beside = true;
  picked.length = 0;
  back.mockClear();
});
afterEach(() => act(() => tree.unmount()));

it('E82 lists the conversations by day, searches them without minding accents, and picks one', () => {
  draw();
  for (const word of ['Hoy', 'Esta semana', 'Antes', 'La sospecha de Theo']) expect(said()).toContain(word);
  act(() => tree.root.findAll((one) => one.props.testID === 'chat-search' && typeof one.props.onChangeText === 'function')[0]!.props.onChangeText('CAPITULO'));
  expect(find('conversation-b')).not.toHaveLength(0);
  expect(find('conversation-a')).toHaveLength(0);
  press('conversation-b');
  expect(picked).toEqual([rows[1]]);
  press('chat-new');
  expect(picked.at(-1)).toBeNull();
});

it('E82 folds the list and remembers it', () => {
  draw();
  press('chat-fold');
  expect(beside).toBe(false);
  act(() => tree.unmount());
  draw();
  expect(find('chat-list')).toHaveLength(0);
  press('chat-unfold');
  expect(find('chat-list')).not.toHaveLength(0);
});

it('E82 is the panel’s own conversation and place to write, and goes back to it', () => {
  draw();
  expect(mockBody).toMatchObject({ hold: 'w/p', chip: 'En: 8 (III)' });
  press('chat-back');
  expect(back).toHaveBeenCalled();
});

it('E82 keeps the turn she was at between the two lists, of two widths', () => {
  const place = new ChatPlace();
  const panel = place.list(() => undefined, () => undefined);
  panel.laid('one', 0);
  panel.laid('two', 400);
  panel.scrolled(450, 600, 2000);
  const moved: number[] = [];
  const whole = place.list((y) => moved.push(y), () => moved.push(-1));
  whole.laid('one', 0);
  whole.laid('two', 250);
  expect(moved).toEqual([300]);
  // At the end, she stays at the end.
  whole.scrolled(900, 600, 1500);
  const again: number[] = [];
  place.list(() => undefined, () => again.push(-1)).laid('one', 0);
  expect(again).toEqual([-1]);
});
