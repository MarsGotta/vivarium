// What the menu of a conversation does on the phone (E99, E105): each action is asked of the Mac, in the Mac's words, and nothing
// is said to be done until it answers.
import renderer, { act } from 'react-test-renderer';
import { Pressable, Text, View } from 'react-native';
import type { Conversation } from '@engine/bindings';

import { useTalkActions } from '../src/features/team/talk-actions';
import type { ChatController } from '../src/features/team/use-chat';

jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: null, reload: () => undefined }) }));
jest.mock('../src/ui/sheet', () => ({ Dialog: ({ children }: { children: React.ReactNode }) => children }));
jest.mock('../src/ui/kit', () => {
  const { Pressable: Press, Text: Words } = require('react-native') as typeof import('react-native');
  return { prose: () => ({}), Btn: ({ label, onPress, testID }: { label: string; onPress: () => void; testID: string }) => (<Press testID={testID} onPress={onPress}><Words>{label}</Words></Press>) };
});

const talk = (more: Partial<Conversation> = {}): Conversation => ({ version: 1, id: 'c1', title: 'El faro', updatedAt: '2026-12-14T20:00:00+01:00', turns: [], ...more }) as Conversation;

let asked: Record<string, unknown>[];
let answer: string | null;
let seen: ReturnType<typeof useTalkActions>;
const chat = { work: 'tidewater', standing: 'ready', manage: async (change: Record<string, unknown>) => (asked.push(change), answer) } as unknown as ChatController;

function Menu({ of }: { of: Conversation }) {
  seen = useTalkActions(chat);
  return (
    <View>
      {seen.actions(of).map((one) => (
        <Pressable key={one.label} testID={one.testID} onPress={one.onPress}>
          <Text>{one.label}</Text>
        </Pressable>
      ))}
      {seen.dialogs}
    </View>
  );
}

const make = (of: Conversation) => {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(<Menu of={of} />)));
  return tree;
};
const press = async (tree: renderer.ReactTestRenderer, id: string) => {
  const found = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0];
  if (!found) throw new Error(`nothing to press: ${id}`);
  await act(async () => void (found.props.onPress as () => void)());
};

beforeEach(() => {
  asked = [];
  answer = null;
});

it('offers the name, the top of the list, the note and deleting it, and unpins one that stands on top', () => {
  make(talk());
  expect(seen.actions(talk()).map((one) => one.label)).toEqual(['Cambiar el nombre', 'Fijar arriba', 'Guardar como nota en el Cuaderno', 'Eliminar…']);
  expect(seen.actions(talk({ pinned: true }))[1]!.label).toBe('Dejar de fijar');
});

it('asks the Mac to pin it and to rename it', async () => {
  const tree = make(talk());
  await press(tree, 'talk-pin');
  await press(tree, 'talk-rename');
  act(() => tree.root.findByProps({ testID: 'rename-field' }).props.onChangeText('La noche'));
  await press(tree, 'rename-save');
  expect(asked).toEqual([
    { type: 'changeConversation', conversationId: 'c1', change: { kind: 'pin', pinned: true } },
    { type: 'changeConversation', conversationId: 'c1', change: { kind: 'rename', title: 'La noche' } },
  ]);
});

it('deletes only after asking, and offers to take it back', async () => {
  const tree = make(talk());
  await press(tree, 'talk-remove');
  expect(asked).toEqual([]);
  await press(tree, 'talk-delete');
  expect(seen.notice).toMatchObject({ text: 'Conversación eliminada', action: 'Deshacer' });
  await act(async () => void seen.notice!.act!());
  expect(asked.map((one) => one.type)).toEqual(['deleteConversation', 'restoreConversation']);
});

it('says at once that one being answered stays', async () => {
  const tree = make(talk({ turns: [{ stage: 'thinking', answer: '' }] as Conversation['turns'] }));
  await press(tree, 'talk-remove');
  expect(asked).toEqual([]);
  expect(seen.notice?.text).toBe('Esta conversación aún está respondiendo. Podrás eliminarla cuando termine.');
});

it('shows nothing as done when the Mac does not answer', async () => {
  answer = 'away';
  const tree = make(talk());
  await press(tree, 'talk-remove');
  await press(tree, 'talk-delete');
  expect(seen.notice?.text).toBe('Tu Mac no responde ahora. Lo que escribas esperará aquí y se enviará cuando se encuentren.');
  expect(seen.notice?.done).toBeUndefined();
});
