// «Cerrar ciclo» on the phone: the close is the Mac's. Its proposals show the exact text they would write, a decision and «Terminar»
// go back to the Mac once each, and when the Mac cannot be asked the screen says why.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { CycleClose as Close } from '@engine/bindings';

import type { Standing } from '../src/model/ai';
import { close as words } from '../src/model/copy';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import closeJson from './payloads/review/close.json';

type Call = { readonly id: string; readonly workId: string; readonly step: { readonly kind: string; readonly proposalId?: string } };
type Asked = { kind: 'away' } | { kind: 'reply'; reply: unknown };

const prepared = JSON.parse(JSON.stringify(closeJson)) as Close;
let mockClose: Close = prepared;
let mockStanding: Standing = 'ready';
let mockAnswer: (call: Call) => Asked = () => ({ kind: 'away' });
const mockCalls: { readonly call: Call; readonly syncFirst: boolean }[] = [];
const mockClient = {
  ask: async (text: string, syncFirst: boolean) => {
    const call = JSON.parse(text) as Call;
    mockCalls.push({ call, syncFirst });
    return mockAnswer(call);
  },
};
const mockSync = { now: jest.fn() };
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn() } }));
jest.mock('../src/lib/ai-context', () => ({ useAi: () => ({ client: mockClient, standing: mockStanding }) }));
jest.mock('../src/lib/use-sync', () => ({ useSync: () => mockSync }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }),
}));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { CycleClose } = require('../src/review/close') as typeof import('../src/review/close');

const held = (close: Close, over: object = {}): Asked => ({ kind: 'reply', reply: { type: 'close', running: false, stage: null, close, ...over } });
const onClose = jest.fn();

async function draw(): Promise<renderer.ReactTestRenderer> {
  let tree!: renderer.ReactTestRenderer;
  await act(async () => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <CycleClose visible work="tidewater" part="b.md" label="Parte (III)" gender="feminine" published onClose={onClose} />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  return tree;
}
const find = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string')[0];
const pressable = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0];
const press = (tree: renderer.ReactTestRenderer, id: string) => act(async () => void (pressable(tree, id)!.props.onPress as () => void)());
const text = (tree: renderer.ReactTestRenderer) => JSON.stringify(tree.toJSON());

beforeEach(() => {
  mockCalls.length = 0;
  mockClose = prepared;
  mockStanding = 'ready';
  mockAnswer = () => held(mockClose);
  jest.clearAllMocks();
});

it('shows what the Mac prepared, over her latest text and with the exact words each proposal would write', async () => {
  const tree = await draw();
  expect(mockCalls).toEqual([{ call: { type: 'close', id: '', workId: 'tidewater', branchId: 'b.md', step: { kind: 'read' } }, syncFirst: true }]);
  for (const proposal of prepared.proposals) {
    const raw = find(tree, `raw-${proposal.id}`)!.props.children as string;
    expect(raw).toContain(JSON.stringify(proposal.quote));
    expect(raw).toContain(JSON.stringify(proposal.replacement));
  }
});

it('sends each decision to the Mac with an id of its own, and asks for the sync that brings what it wrote', async () => {
  const tree = await draw();
  const [first, second] = prepared.proposals;
  await press(tree, `accept-${first!.id}`);
  await press(tree, `accept-${second!.id}`);
  const steps = mockCalls.slice(1).map(({ call }) => call);
  expect(steps.map(({ step }) => step)).toEqual([first, second].map((item) => ({ kind: 'decide', proposalId: item!.id, choice: { kind: 'accept', edited: null } })));
  expect(new Set(steps.map(({ id }) => id)).size).toBe(2);
  expect(mockSync.now).toHaveBeenCalledTimes(2);
});

it('asks again with the same id when the answer of a decision did not come', async () => {
  const tree = await draw();
  const { id } = prepared.proposals[0]!;
  mockAnswer = ({ step }) => (step.kind === 'decide' ? { kind: 'away' } : held(mockClose));
  await press(tree, `accept-${id}`);
  expect(text(tree)).toContain(words.standing.away);
  mockAnswer = () => held(mockClose);
  await press(tree, `accept-${id}`);
  const ids = mockCalls.filter(({ call }) => call.step.kind === 'decide').map(({ call }) => call.id);
  expect(ids).toHaveLength(2);
  expect(ids[0]).toBe(ids[1]);
  expect(text(tree)).not.toContain(words.standing.away);
});

it('finishes on the Mac and closes only when the Mac did it', async () => {
  mockClose = { ...prepared, proposals: prepared.proposals.map((item) => ({ ...item, status: 'accepted' })) };
  const tree = await draw();
  mockAnswer = ({ step }) => (step.kind === 'finish' ? { kind: 'reply', reply: { type: 'refused', reason: 'bad', detail: '' } } : held(mockClose));
  await press(tree, 'close-finish');
  expect(onClose).not.toHaveBeenCalled();
  mockAnswer = () => held(mockClose);
  await press(tree, 'close-finish');
  expect(onClose).toHaveBeenCalledTimes(1);
});

it('has the Mac prepare the close, and shows it when it is there', async () => {
  jest.useFakeTimers();
  try {
    mockAnswer = () => held({ ...prepared, prepared: false, proposals: [] });
    const tree = await draw();
    mockAnswer = () => held({ ...prepared, prepared: false, proposals: [] }, { running: true });
    await press(tree, 'close-prepare');
    expect(mockCalls.at(-1)!.call.step).toEqual({ kind: 'prepare' });
    expect(find(tree, 'close-prepare')).toBeUndefined();
    mockAnswer = () => held(prepared, { stage: 'done' });
    await act(async () => void jest.advanceTimersByTime(3_000));
    expect(find(tree, `raw-${prepared.proposals[0]!.id}`)).toBeDefined();
  } finally {
    jest.useRealTimers();
  }
});

it.each(['none', 'away', 'slow', 'version', 'otherSpace'] as const)('says why the close cannot be opened when the Mac is %s', async (standing) => {
  mockStanding = standing;
  const tree = await draw();
  expect(mockCalls).toEqual([]);
  expect(text(tree)).toContain(words.standing[standing]);
});
