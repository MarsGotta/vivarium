// Approving a part and its second reading on the phone (E83, E84): the real hook over a fake space and a fake Mac.
import renderer, { act } from 'react-test-renderer';

const mockLog: string[] = [];
const mockAsked: { kind: string; sync: boolean }[] = [];
let mockStanding = 'ready';
let mockAnswers: ((kind: string) => object | null)[] = [];
let mockAnswer: (kind: string) => object | null = () => null;
const mockClient = {
  ask: async (json: string, sync: boolean) => {
    const call = JSON.parse(json) as { ask: { kind: string } };
    mockAsked.push({ kind: call.ask.kind, sync });
    const reply = (mockAnswers.shift() ?? mockAnswer)(call.ask.kind);
    return reply ? { kind: 'reply', reply } : { kind: 'away' };
  },
};
const mockSpace = {
  phoneUnread: (_w: string, _p: string, reason: string) => void mockLog.push(`unread ${reason}`),
  changeDeliveries: (_w: string, moves: string) => {
    mockLog.push(`approve ${moves}`);
    return { tag: 'Done', inner: { json: JSON.stringify({ undo: 'u1' }) } };
  },
  takeBack: (_w: string, token: string) => {
    mockLog.push(`undo ${token}`);
    return { tag: 'Done', inner: { json: '{}' } };
  },
  keepDraft: () => {
    mockLog.push('draft');
    return { tag: 'Done', inner: { json: '{}' } };
  },
  approvedChanges: () => ({ tag: 'Done', inner: { json: 'null' } }),
};
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ client: mockClient, standing: mockStanding }) }));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ facts: { claude: true, codex: true } }) }));
jest.mock('../src/space/reviewed', () => ({
  outcomeOfCall: (call: () => { tag: string; inner: { json: string } }) => ({ kind: 'done', value: JSON.parse(call().inner.json) as unknown }),
}));
jest.mock('../src/ui/board', () => {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  const React = require('react') as typeof import('react');
  return {
    useNotice: () => {
      const [notice, set] = React.useState<object | null>(null);
      const hush = React.useCallback(() => set(null), []);
      return { notice, say: set, hush };
    },
  };
});
jest.mock('../src/features/review/use-reading', () => ({ READING_POLL_MS: 3_000 }));
/** Her words are saved when the test says, or at once. */
let mockSaves: (() => void)[] | null = null;
jest.mock('../src/features/review/use-review', () => ({ newId: () => 'id' }));
jest.mock('../src/editor/part-ports', () => ({
  settled: async () => {
    if (mockSaves) await new Promise<void>((resolve) => void mockSaves!.push(resolve));
    return 'rev';
  },
}));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { useSecondReading, forgetReadings } = require('../src/features/review/use-second-reading') as typeof import('../src/features/review/use-second-reading');

const PART = { named: { label: 'Parte (III)', level: { noun: 'parte', gender: 'feminine' as const } }, draft: true, reopened: false };
const run = (over: object = {}) => ({
  reader: 'codex', trigger: 'approve', passage: false, alone: false, writer: null, readings: ['story', 'prose'], done: 1, at: '2026-12-25T10:00:00Z',
  ended: null, resetAt: null, comments: 0, changed: 0, ...over,
});
const told = (offer: object | null, reading: object | null = null) => ({ type: 'secondReading', enabled: true, offer, run: reading });
const OFFER = { enabled: true, connected: ['claude', 'codex'], reader: 'codex', writer: 'claude', sameModel: false, record: null };

type Controller = ReturnType<typeof useSecondReading>;
let ctl: Controller;
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { foundRows, underHeadings } = require('../src/features/review/second-reading-model') as typeof import('../src/features/review/second-reading-model');
const reread = jest.fn();
const approved = jest.fn();
function Probe({ part, id = 'p.md' }: { part: typeof PART; id?: string }) {
  const ports = { space: mockSpace, work: 'w', part: id, saver: { current: null }, reread, readings: [{ id: 'story', label: 'Historia' }, { id: 'prose', label: 'Escritura' }] };
  ctl = useSecondReading(ports as never, part, async () => void mockLog.push('comments'), approved);
  return null;
}
const tick = () => act(async () => { for (let i = 0; i < 40; i += 1) await Promise.resolve(); });
let tree: renderer.ReactTestRenderer;
async function draw(part = PART) {
  act(() => { tree = renderer.create(<Probe part={part} />); });
  await tick();
}
const approve = async () => {
  await act(async () => void ctl.approve());
  await tick();
};
const approvals = () => mockLog.filter((line) => line.startsWith('approve '));

beforeEach(() => {
  jest.useFakeTimers();
  forgetReadings();
  mockLog.length = 0;
  mockAsked.length = 0;
  mockAnswers = [];
  mockAnswer = () => null;
  mockStanding = 'ready';
  mockSaves = null;
  approved.mockClear();
});
afterEach(() => act(() => tree.unmount()));

it('E84 without the Mac she approves at once, the history learns why, and «Deshacer» takes it back', async () => {
  mockStanding = 'away';
  await draw();
  await approve();
  expect(mockAsked).toEqual([]);
  expect(mockLog).toEqual(['unread "noModel"', 'approve [{"branchId":"p.md","change":{"kind":"approve"}}]']);
  expect(ctl.notice).toMatchObject({ text: 'Parte (III) aprobada', action: 'Deshacer' });
  act(() => ctl.notice?.act?.());
  expect(mockLog.at(-1)).toBe('undo u1');
});

it('E84 a Mac that stops answering as she asks does not stop her either', async () => {
  await draw();
  await approve();
  expect(approvals()).toHaveLength(1);
});

it('E84 with the reading turned off she approves and it says so', async () => {
  mockAnswer = () => told({ ...OFFER, enabled: false });
  await draw();
  await approve();
  expect(mockLog[0]).toBe('unread "off"');
  expect(mockAsked).toEqual([{ kind: 'read', sync: true }]);
});

it('E83 the other model reads, the sheet says who and each of its readings, and nothing is approved yet', async () => {
  mockAnswer = (kind) => told(OFFER, kind === 'start' ? run() : null);
  await draw();
  await approve();
  expect(ctl.open).toBe(true);
  expect(ctl.card).toMatchObject({ kind: 'reading', title: 'Codex la está leyendo', lenses: [{ label: 'Historia', state: 'leída' }, { label: 'Escritura', state: 'leyendo…' }] });
  expect(approvals()).toEqual([]);
  // «Seguir escribiendo» closes the sheet and the reading goes on under the part's name.
  await act(async () => void ctl.act('goOnWriting'));
  expect(ctl.open).toBe(false);
  expect(ctl.line).toBe('Codex la está leyendo');
});

it('E83 «Aprobar sin esperar» stops the reading and approves', async () => {
  mockAnswer = (kind) => told(OFFER, kind === 'start' ? run() : null);
  await draw();
  await approve();
  await act(async () => void ctl.act('approve'));
  await tick();
  expect(mockAsked.at(-1)?.kind).toBe('stop');
  expect(mockLog).toContain('unread "declined"');
  expect(approvals()).toHaveLength(1);
});

it('E83 comments are listed with «Aprobar» and «Seguir en borrador», and nothing is approved until she says', async () => {
  mockAnswers = [() => told(OFFER), () => told(OFFER, run())];
  mockAnswer = () => told(OFFER, run({ ended: 'done', done: 2, comments: 2 }));
  await draw();
  await approve();
  await act(async () => void jest.advanceTimersByTime(3_000));
  await tick();
  expect(mockLog).toContain('comments');
  expect(ctl.card).toMatchObject({ kind: 'read', title: 'Codex deja 2 comentarios', actions: [{ label: 'Aprobar' }, { label: 'Seguir en borrador' }] });
  expect(approvals()).toEqual([]);
  await act(async () => void ctl.act('draft'));
  expect(ctl.card).toBeNull();
  expect(approvals()).toEqual([]);
});

it('E83 a reading with nothing to say approves by itself and can be undone', async () => {
  mockAnswers = [() => told(OFFER), () => told(OFFER, run())];
  mockAnswer = () => told(OFFER, run({ ended: 'done', done: 2 }));
  await draw();
  await approve();
  await act(async () => void jest.advanceTimersByTime(3_000));
  await tick();
  expect(approvals()).toHaveLength(1);
  expect(ctl.notice).toMatchObject({ text: 'Parte (III) aprobada, sin comentarios', action: 'Deshacer' });
});

it('E83 a reading that was cut offers to try again, the other model or approving without it', async () => {
  mockAnswers = [() => told(OFFER), () => told(OFFER, run())];
  mockAnswer = () => told(OFFER, run({ ended: 'unreadable' }));
  await draw();
  await approve();
  await act(async () => void jest.advanceTimersByTime(3_000));
  await tick();
  expect(ctl.card?.actions.map((action) => action.act)).toEqual(['again', 'other', 'approve']);
});

it('E83 with the AI busy on the Mac the card says so and approving stays one press away', async () => {
  mockAnswers = [() => ({ type: 'refused', reason: 'busy', detail: '' })];
  await draw();
  await approve();
  expect(ctl.card).toMatchObject({ kind: 'failed' });
  expect(ctl.card?.body).toContain('La IA está con otra cosa');
  await act(async () => void ctl.act('approve'));
  await tick();
  expect(approvals()).toHaveLength(1);
});

it('E83 an accepted draft is read without approving anything', async () => {
  mockAnswer = (kind) => told(OFFER, kind === 'start' ? run({ trigger: 'draftAccepted' }) : null);
  await draw();
  await act(async () => void ctl.afterDraft());
  await tick();
  expect(mockAsked.map((one) => one.kind)).toEqual(['read', 'start']);
  expect(approvals()).toEqual([]);
});

it('a part changed after it was approved says so and can stay a draft', async () => {
  await draw({ ...PART, reopened: true });
  expect(ctl.line).toBe('Has cambiado la parte después de aprobarla');
  await act(async () => void ctl.act('draft'));
  await tick();
  expect(mockLog).toEqual(['draft']);
});

it('E83 the comments it left are listed by the text they are about, and head their own group in the panel', () => {
  const card = (id: string, blockId: string, secondReading: boolean, rationale: string) => ({
    comment: { id, status: 'open', secondReading, model: 'codex', createdAt: '2026-12-25T10:00:00Z', rationale },
    ranges: [{ blockId, start: 0, end: 1 }],
  });
  const cards = [card('b', 'p7', true, 'Tres veces.'), card('a', 'p4', true, 'Lo calla.'), card('c', 'p4', false, 'Suya.')] as never;
  expect(foundRows(cards, { reader: 'codex' }, ['p1', 'p2', 'p3', 'p4', 'p5', 'p6', 'p7'], [], () => 'Historia')).toEqual([
    { id: 'a', where: 'Historia · párrafo 4', text: 'Lo calla.' },
    { id: 'b', where: 'Historia · párrafo 7', text: 'Tres veces.' },
  ]);
  const groups = underHeadings([{ id: 'c' }, { id: 'a' }, { id: 'b' }], cards, Date.parse('2026-12-25T10:00:10Z') / 1000);
  expect(groups.map((group) => [group.heading, group.rows.map((row) => row.id)])).toEqual([
    ['Segunda lectura · Codex · ahora', ['a', 'b']],
    [null, ['c']],
  ]);
});

describe('another part pressed while her words were being saved', () => {
  const saved = async () => {
    await act(async () => mockSaves!.splice(0).forEach((resolve) => resolve()));
    await tick();
  };
  const move = () => act(() => tree.update(<Probe part={PART} id="q.md" />));

  it('asks nobody to read the one she left, and opens no sheet over the next', async () => {
    mockAnswer = (kind) => told(OFFER, kind === 'start' ? run() : null);
    await draw();
    mockSaves = [];
    await approve();
    move();
    await saved();
    expect([ctl.open, mockAsked, approvals()]).toEqual([false, [], []]);
  });

  it('E83 has no reading of the draft she accepted in the last one drawn over the next, as on the Mac', async () => {
    mockAnswer = (kind) => told(OFFER, kind === 'start' ? run({ trigger: 'draftAccepted' }) : null);
    await draw();
    act(() => void ctl.afterDraft());
    move();
    await tick();
    expect([mockAsked.map((one) => one.kind), ctl.card, ctl.line]).toEqual([['read'], null, null]);
  });

  it('approves the one she said, and closes no cycle over the next', async () => {
    mockStanding = 'away';
    await draw();
    mockSaves = [];
    await approve();
    await saved();
    move();
    await saved();
    expect(approvals()).toEqual(['approve [{"branchId":"p.md","change":{"kind":"approve"}}]']);
    expect(approved).not.toHaveBeenCalled();
  });
});
