import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import { cloneElement } from 'react';
import renderer, { act } from 'react-test-renderer';
import type { ChatProposal, Conversation } from '@engine/bindings';

import type { Queued } from '../src/features/team/ai';
import { ChatBody } from '../src/features/team/chat';
import type { ChatController } from '../src/features/team/use-chat';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: null, reload: () => undefined }) }));
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn() } }));
let mockQueue: Queued[] = [];
const mockDiscard = jest.fn();
jest.mock('../src/features/team/ai-context', () => ({
  useAi: () => ({ queue: mockQueue, client: { discard: mockDiscard, askAgain: jest.fn() }, refresh: jest.fn(), standing: 'ready' }),
}));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }),
}));

const proposal: ChatProposal = {
  id: 'p1',
  target: 'roots/characters/madre.md',
  label: 'la madre de Nora',
  quote: 'las cartas',
  replacement: 'solo que existe un fajo,\n  desde 5 (II)',
  rationale: 'Está en lo publicado.',
  status: 'open',
  revision: 'r',
  field: null,
  pending: null,
  kind: 'document',
};
const conversation = (stage: 'thinking' | 'done' = 'done', status: ChatProposal['status'] = 'open'): Conversation => ({
  id: 'c1',
  title: 'Cartas',
  updatedAt: 'x',
  model: null,
  turns: [{ id: 't1', branch: { id: 'b', label: 'Parte (III)' }, quote: null, question: '¿La madre sabe ya lo de las cartas?', model: null, reading: ['la madre de Nora'], answer: 'No está decidido.', stage, resetAt: null, proposals: [{ ...proposal, status }], branchProposals: [], sent: null }],
}) as Conversation;

function controller(over: Partial<ChatController> = {}): ChatController {
  return { standing: 'ready', conversations: [], queued: mockQueue, current: conversation(), trouble: null, deciding: null, lost: false, load: jest.fn(async () => undefined), send: jest.fn(async () => true), decide: jest.fn(async () => undefined), stop: jest.fn(async () => undefined), pick: jest.fn(), running: false, conversationId: 'c1', ...over } as ChatController;
}

const page = (chat: ChatController) => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
      <ChatBody chat={chat} quoted={null} onClearQuote={() => undefined} onDraft={() => undefined} />
    </KimenThemeProvider>
  </SafeAreaProvider>
);
function draw(chat: ChatController): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(page(chat))));
  return tree;
}
const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string');
const press = (tree: renderer.ReactTestRenderer, id: string) => act(() => tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0]!.props.onPress());
const texts = (tree: renderer.ReactTestRenderer) => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''));

describe('the chat sheet', () => {
  beforeEach(() => {
    mockQueue = [];
  });
  it('E82 · the whole screen writes in a box that holds what it is about, who answers, the microphone and the arrow', () => {
    const chat = controller();
    let tree!: renderer.ReactTestRenderer;
    act(() => void (tree = renderer.create(cloneElement(page(chat), {}, <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}><ChatBody chat={chat} quoted={null} onClearQuote={() => undefined} wide chip="En: Parte (III)" /></KimenThemeProvider>))));
    const box = byId(tree, 'chat-box')[0]!;
    for (const id of ['chat-chip', 'chat-input', 'chat-who', 'chat-dictate', 'chat-send']) expect(box.findAll((node) => node.props.testID === id).length).toBeGreaterThan(0);
    expect(byId(tree, 'chat-send')[0]!.props.accessibilityState).toEqual({ disabled: true });
    act(() => byId(tree, 'chat-input')[0]!.props.onChangeText('Otra cosa'));
    press(tree, 'chat-send');
    expect(chat.send).toHaveBeenCalledWith('Otra cosa', null);
  });

  it('asks for the conversations again once an answer is in, so that a new one is among the others', () => {
    const load = jest.fn(async () => undefined);
    const tree = draw(controller({ load, running: true }));
    expect(load).toHaveBeenCalledTimes(1);
    act(() => tree.update(page(controller({ load, running: true }))));
    expect(load).toHaveBeenCalledTimes(1);
    act(() => tree.update(page(controller({ load, running: false }))));
    expect(load).toHaveBeenCalledTimes(2);
  });

  it('shows her question, the answer and the proposal with the exact text the Mac will write', () => {
    const tree = draw(controller());
    const all = texts(tree);
    expect(all).toContain('¿La madre sabe ya lo de las cartas?');
    expect(all).toContain('No está decidido.');
    expect(byId(tree, 'proposal-text-p1')[0].props.accessibilityLabel).toBe('Texto exacto: solo que existe un fajo,\n  desde 5 (II)');
    expect(all).toContain('solo que existe un fajo,\n  desde 5 (II)');
  });
  it('applies by asking the Mac with the proposal, and sets aside with the reason she wrote', () => {
    const chat = controller();
    const tree = draw(chat);
    press(tree, 'proposal-apply-p1');
    expect(chat.decide).toHaveBeenCalledWith(expect.objectContaining({ id: 'p1', replacement: proposal.replacement }), 'apply');
    press(tree, 'proposal-aside-p1');
    act(() => byId(tree, 'proposal-reason-p1')[0].props.onChangeText('Prefiero otra cosa'));
    press(tree, 'proposal-confirm-p1');
    expect(chat.decide).toHaveBeenLastCalledWith(expect.objectContaining({ id: 'p1' }), { reject: 'Prefiero otra cosa' });
  });
  it('says what a decided proposal did and offers nothing more', () => {
    const tree = draw(controller({ current: conversation('done', 'accepted') }));
    expect(byId(tree, 'proposal-apply-p1')).toHaveLength(0);
    expect(texts(tree).some((line) => line.includes('Aceptada'))).toBe(true);
  });
  it('says in one line there is no Mac, and keeps what she wrote with its state', () => {
    mockQueue = [{ id: 'r1', at: 'x', workId: 'w', branchId: 'b', kind: 'chat', text: 'Pregunta mientras no estás', state: 'waiting', reason: null, call: { type: 'stop', workId: 'w', conversationId: 'c' } }];
    const chat = controller({ standing: 'none', current: null, conversationId: null });
    const tree = draw(chat);
    expect(byId(tree, 'chat-standing')).toHaveLength(1);
    expect(texts(tree)).toContain('Pregunta mientras no estás');
    expect(texts(tree)).toContain('Esperando a tu Mac');
    act(() => byId(tree, 'chat-input')[0].props.onChangeText('Otra cosa'));
    press(tree, 'chat-send');
    expect(chat.send).toHaveBeenCalledWith('Otra cosa', null);
  });
  it('shows the run while the Mac writes it, with a way to stop it', () => {
    const chat = controller({ current: conversation('thinking'), running: true });
    const tree = draw(chat);
    expect(texts(tree).some((line) => line.startsWith('Leyendo:'))).toBe(true);
    press(tree, 'chat-stop');
    expect(chat.stop).toHaveBeenCalled();
  });
});
