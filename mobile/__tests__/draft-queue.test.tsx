// A draft she asked for that waits for the Mac, or that the Mac could not write: it is said over its own part alone, with a way out of
// it. The one the Mac writes is followed until it is done, however it was learned that the Mac is at it.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import { useEffect } from 'react';
import renderer, { act } from 'react-test-renderer';

import type { Queued } from '../src/features/team/ai';
import { ai as words } from '../src/copy/copy';
import { SHOW_AFTER } from '../src/platform/waits';
import { DraftAsk, DraftBlock } from '../src/features/writing/draft';
import { useDraft, type DraftController } from '../src/features/writing/use-draft';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

type Sent = { id: string; conversationId: string; workId: string; branchId: string };
let mockQueue: Queued[] = [];
let mockTaken: (sent: Sent) => void = () => undefined;
let mockAnswer: object;
const mockSubmit = jest.fn((): Promise<object> => Promise.resolve({ kind: 'waiting' }));
const mockClient = { discard: jest.fn(), askAgain: jest.fn(), ask: jest.fn(async () => mockAnswer), submit: mockSubmit };
const mockAi = { client: mockClient, refresh: jest.fn(), onSent: (heard: (sent: Sent) => void) => ((mockTaken = heard), () => undefined) };
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ ...mockAi, queue: mockQueue }) }));
const mockReading = { views: { w: { nodes: ['a.md', 'b.md', 'c.md'].map((id) => ({ id })) } } };
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ reading: mockReading }) }));

const asked = (id: string, over: Partial<Queued> = {}): Queued => ({
  id, at: '', workId: 'w', branchId: 'a.md', kind: 'draft', text: 'Iris sube al faro.', state: 'waiting', reason: null,
  call: { type: 'draft', id, workId: 'w', branchId: 'a.md', action: { kind: 'stop' } }, ...over,
});

const ports = { work: 'w', saver: { current: null }, reread: () => undefined };
let draft: DraftController;
/** The box over the part, which reads how its draft stands as the screen does when the Mac is there. */
function Over({ part }: { part: string }) {
  draft = useDraft({ ...ports, part } as never);
  useEffect(() => void draft.load(), [draft.load]);
  return (
    <>
      <DraftBlock draft={draft} />
      <DraftAsk visible onClose={() => undefined} onAsk={draft.ask} />
    </>
  );
}
const shown = (part: string) => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}><Over part={part} /></KimenThemeProvider>
  </SafeAreaProvider>
);

let tree: renderer.ReactTestRenderer;
const open = (part: string) => act(() => void (tree = renderer.create(shown(part))));
const said = () =>
  tree.root
    .findAll((node) => typeof node.type === 'string' && String(node.props.testID).startsWith('draft-queued-'))
    .map((node) => String(node.props.testID).replace('draft-queued-', ''));
/** The buttons over the text that say this, in order. */
const buttons = (label: string) => tree.root.findAll((node) => node.props.accessibilityLabel === label && typeof node.props.onPress === 'function');
const press = (label: string, at = 0) => act(() => void buttons(label)[at]!.props.onPress());

/** What the Mac says of the draft of the part it is asked about. */
const stands = (state: object) => ({ kind: 'reply', reply: { type: 'draft', state: { stage: 'thinking', active: null, versions: [], ...state } } });
const written = {
  id: 'v1', createdAt: '', note: { advances: '', invented: '', decided: '' }, discarded: false, model: null,
  paragraphs: [[{ text: 'El farol seguía encendido.', bold: false, italic: false }]],
};
const WRITTEN = stands({ stage: 'done', active: 'v1', versions: [written] });
const wait = (time: number) => act(async () => void (await jest.advanceTimersByTimeAsync(time)));
const has = (id: string) => tree.root.findAll((node) => node.props.testID === id).length > 0;
const writing = () => has('draft-writing');

beforeEach(() => {
  jest.useFakeTimers();
  jest.clearAllMocks();
  mockQueue = [];
  mockAnswer = { kind: 'away' };
});
afterEach(() => {
  act(() => tree.unmount());
  jest.useRealTimers();
});

it('says over a part only the drafts asked for there', () => {
  mockQueue = [asked('here'), asked('in another part', { branchId: 'b.md' }), asked('in another work', { workId: 'x' }), asked('a question', { kind: 'chat' })];
  open('a.md');
  expect(said()).toEqual(['here']);
  act(() => tree.update(shown('c.md')));
  expect(said()).toEqual([]);
});

it('says over any part of the work the one asked for a part that is gone', () => {
  mockQueue = [asked('gone', { branchId: 'd.md', state: 'refused', reason: 'missing' })];
  open('a.md');
  expect(said()).toEqual(['gone']);
});

it('lets her take back any of them, and ask again for one the Mac could not write', () => {
  mockQueue = [asked('waits'), asked('refused', { state: 'refused', reason: 'stale' })];
  open('a.md');
  press(words.discard);
  expect(mockClient.discard).toHaveBeenLastCalledWith('waits');
  press(words.discard, 1);
  expect(mockClient.discard).toHaveBeenLastCalledWith('refused');
  expect(buttons(words.retry)).toHaveLength(1);
  press(words.retry);
  expect(mockClient.askAgain).toHaveBeenLastCalledWith('refused');
  expect(mockAi.refresh).toHaveBeenCalledTimes(3);
});

it('shows the Mac writing the one that waited once it takes it, over its own part', async () => {
  open('a.md');
  await wait(0);
  mockAnswer = stands({});
  await act(async () => mockTaken({ id: 'q1', conversationId: 'draft', workId: 'w', branchId: 'b.md' }));
  await wait(SHOW_AFTER);
  expect(writing()).toBe(false);
  await act(async () => mockTaken({ id: 'q2', conversationId: 'draft', workId: 'w', branchId: 'a.md' }));
  await wait(SHOW_AFTER);
  expect(writing()).toBe(true);
});

it('shows the draft when the Mac has written it, also over a part she comes back to meanwhile', async () => {
  mockAnswer = stands({});
  open('a.md');
  await wait(SHOW_AFTER);
  expect(writing()).toBe(true);
  mockAnswer = WRITTEN;
  await wait(2_000);
  expect([writing(), has('draft-paragraph-0')]).toEqual([false, true]);
});

it('shows it too when the Mac did not answer for a moment while it wrote', async () => {
  mockAnswer = stands({});
  open('a.md');
  await wait(0);
  mockAnswer = { kind: 'away' };
  await wait(2_000);
  mockAnswer = stands({});
  await act(async () => void draft.load());
  mockAnswer = WRITTEN;
  await wait(2_000);
  expect([writing(), has('draft-paragraph-0')]).toEqual([false, true]);
});

it('keeps the direction she wrote when it cannot be kept for the Mac, and says so', async () => {
  mockSubmit.mockImplementationOnce(() => {
    throw new Error('the queue is full');
  });
  open('a.md');
  const field = () => tree.root.findAll((node) => node.props.testID === 'draft-direction' && typeof node.props.onChangeText === 'function')[0]!;
  act(() => field().props.onChangeText('Iris sube al faro.'));
  await act(async () => tree.root.findAll((node) => node.props.testID === 'draft-ask' && typeof node.props.onPress === 'function')[0]!.props.onPress());
  expect(field().props.value).toBe('Iris sube al faro.');
  expect(tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''))).toContain('No se pudo enviar el mensaje.');
});
