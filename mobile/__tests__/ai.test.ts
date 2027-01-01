import { AiClient, type AiSpace } from '../src/features/team/ai-client';
import { type LinkParts } from '../src/features/phone/link';
import {
  conversationRows,
  decideCall,
  draftView,
  proposalView,
  queueState,
  refusalText,
  sendCall,
  standingLine,
  standingOf,
  turnView,
} from '../src/features/team/ai';
import { sync } from '../src/copy/copy';
import type { ChatProposal, ChatTurn, Conversation, DraftState } from '@engine/bindings';

const proposal = (over: Partial<ChatProposal> = {}): ChatProposal => ({
  id: 'p1',
  target: 'roots/relationships/nora-iris.md',
  label: 'Raíz · la madre de Nora',
  quote: 'La marea entre ellas',
  replacement: 'El recuerdo las separa\n  (con dos espacios)',
  rationale: 'Porque sí.',
  status: 'open',
  revision: 'r',
  field: null,
  pending: null,
  kind: 'document',
  ...over,
});
const turn = (over: Partial<ChatTurn> = {}): ChatTurn => ({
  id: 't1',
  branch: { id: 'b', label: 'Parte (III)' },
  quote: null,
  question: '¿La madre sabe lo de las cartas?',
  model: null,
  reading: ['la raíz'],
  answer: 'No está decidido.',
  stage: 'done',
  resetAt: null,
  proposals: [proposal()],
  branchProposals: [],
  sent: null,
  ...over,
});
const conversation = (over: Partial<Conversation> = {}): Conversation => ({ id: 'c1', title: 'Cartas', updatedAt: '2026-12-21T10:00:00Z', model: null, turns: [turn()], ...over }) as Conversation;

describe('the conversation as the screen draws it', () => {
  it('shows the exact text the Mac would write and sends it back unchanged when she applies it', () => {
    const view = proposalView(proposal());
    expect(view.replacement).toBe('El recuerdo las separa\n  (con dos espacios)');
    const sent = JSON.parse(decideCall('tidewater', 'c1', view, 'apply'));
    expect(sent.action).toEqual({ kind: 'accept', shown: proposal(), replacement: view.replacement });
    expect(sent.proposalId).toBe('p1');
  });
  it('sets a proposal aside with the reason she gave, or none', () => {
    const view = proposalView(proposal());
    expect(JSON.parse(decideCall('w', 'c', view, { reject: '  Prefiero el muelle ' })).action).toEqual({ kind: 'reject', reason: '  Prefiero el muelle ' });
    expect(JSON.parse(decideCall('w', 'c', view, { reject: '   ' })).action).toEqual({ kind: 'reject', reason: null });
    expect(JSON.parse(decideCall('w', 'c', view, { reject: null })).action).toEqual({ kind: 'reject', reason: null });
  });
  it('says what a decided card did, and names a plot decision', () => {
    expect(proposalView(proposal({ status: 'accepted' })).outcome).toContain('Aceptada');
    expect(proposalView(proposal({ status: 'rejected' })).outcome).toContain('Rechazada');
    expect(proposalView(proposal({ kind: 'decision', label: 'La campana no suena' })).header).toContain('La campana no suena');
  });
  it('reads while it thinks and says why a reply did not end well', () => {
    const live = turnView(turn({ stage: 'thinking', proposals: [] }));
    expect(live.thinking).toBe(true);
    expect(live.reading).toBe('Leyendo: la raíz');
    expect(turnView(turn()).reading).toBe('Leyó: la raíz');
    expect(turnView(turn()).hasRead).toBe('Ha leído: la raíz');
    expect(turnView(turn({ stage: 'thinking' })).hasRead).toBeNull();
    expect(turnView(turn({ stage: 'disconnected' })).note).toContain('Claude no está conectado');
    expect(turnView(turn()).note).toBeNull();
  });
  it('lists the newest conversation first', () => {
    const rows = conversationRows([conversation({ id: 'a', updatedAt: '2026-12-20T10:00:00Z' }), conversation({ id: 'b' })]);
    expect(rows.map((row) => row.id)).toEqual(['b', 'a']);
  });
  it('orders them by the moment, whether it is written in UTC or in her own time', () => {
    const older = conversation({ id: 'older', updatedAt: '2026-12-12T00:10:00+01:00' });
    const newer = conversation({ id: 'newer', updatedAt: '2026-12-11T23:30:00Z' });
    expect(conversationRows([older, newer]).map((row) => row.id)).toEqual(['newer', 'older']);
  });
  it('builds the request with the context the desktop chat sends', () => {
    const call = JSON.parse(sendCall({ workId: 'tidewater', branchId: 'branches/p.md', text: 'Hola', conversationId: null, selection: { revision: 'x', ranges: [] }, panel: 'chat' }));
    expect(call).toMatchObject({ type: 'send', workId: 'tidewater', request: { kind: 'send', branchId: 'branches/p.md', text: 'Hola', panel: 'chat', selection: { revision: 'x' } } });
  });
});

describe('how the Mac stands', () => {
  it('says one line when there is no Mac to ask', () => {
    expect(standingLine(standingOf({ kind: 'none' }, null))).toContain('Sin un Mac emparejado');
    expect(standingLine(standingOf({ kind: 'offline' }, null))).toContain('no responde');
    expect(standingLine(standingOf({ kind: 'connected', route: 'wifi' }, { name: 'M', claude: false, codex: false }))).toContain('ni Codex');
    expect(standingLine(standingOf({ kind: 'connected', route: 'wifi' }, { name: 'M', claude: true, codex: false }))).toBeNull();
    expect(standingLine(standingOf({ kind: 'connected', route: 'wifi' }, { name: 'M', claude: null, codex: null }))).toBeNull();
    expect(standingLine(standingOf({ kind: 'slow' }, null))).toContain('tarda en contestar');
    expect(standingLine(standingOf({ kind: 'version' }, null))).toContain('otra versión');
  });
});

describe('the draft', () => {
  const state = (over: Partial<DraftState> = {}): DraftState => ({ versions: [], active: null, cursor: null, stale: false, stage: null, ...over });
  it('is nothing until the Mac writes one, and shows its note and exact paragraphs after', () => {
    expect(draftView(state())).toBeNull();
    expect(draftView(state({ stage: 'thinking' }))?.writing).toBe(true);
    const version = { id: 'v1', createdAt: 'x', note: { advances: 'la madre pregunta', invented: 'el mantel', decided: '' }, paragraphs: [[{ text: 'El mantel ', bold: false, italic: false }, { text: 'de hule.', bold: true, italic: false }]], discarded: false, model: null };
    const shown = draftView(state({ versions: [version as never], active: 'v1', stage: 'done' }));
    expect(shown?.paragraphs).toEqual(['El mantel de hule.']);
    expect(shown?.note.map((line) => line.label)).toEqual(['Mueve', 'Se ha inventado']);
  });
});

const link: LinkParts = { keyDer: new ArrayBuffer(1), certificateDer: new ArrayBuffer(1), fingerprint: 'f', port: 1, addresses: ['10.0.0.2'], deviceName: 'iPhone' };

function fakeSpace(log: string[], flush: () => Promise<string>): AiSpace {
  const queue: { id: string; state: string; reason: string | null }[] = [];
  return {
    aiQueue: () => JSON.stringify(queue),
    aiEnqueue: (_call, branch) => {
      const item = { id: `r${queue.length + 1}`, at: 'now', workId: 'w', branchId: branch, kind: 'chat', text: 'x', state: 'waiting', reason: null };
      queue.push(item);
      log.push(`enqueue ${item.id}`);
      return JSON.stringify(item);
    },
    aiDequeue: (id) => {
      queue.splice(0, queue.length, ...queue.filter((item) => item.id !== id));
    },
    aiFlush: async () => {
      log.push('flush');
      const text = await flush();
      for (const sent of (JSON.parse(text) as { sent: { id: string }[] }).sent) queue.splice(0, queue.length, ...queue.filter((item) => item.id !== sent.id));
      return text;
    },
    aiAsk: async () => '{"type":"stopped"}',
  };
}

describe('the queue', () => {
  it('keeps what she asked while the Mac is away, with its state, and sends it when they meet', async () => {
    const log: string[] = [];
    let here = false;
    const space = fakeSpace(log, async () => {
      if (!here) throw new Error('Unreachable');
      return JSON.stringify({ sent: [{ id: 'r1', conversationId: 'c9', workId: 'w', branchId: 'b' }], waiting: 0, busy: false });
    });
    const client = new AiClient(space, async () => [link]);
    const first = await client.submit('{}', 'b');
    expect(first.kind).toBe('waiting');
    expect(queueState(first.item)).toBe('Esperando a tu Mac');
    expect(client.queue()).toHaveLength(1);
    here = true;
    const flushed = await client.flush();
    expect(flushed?.sent[0].conversationId).toBe('c9');
    expect(client.queue()).toHaveLength(0);
    expect(log.filter((line) => line.startsWith('enqueue'))).toHaveLength(1);
  });
  it('says at once that what she asked could not be kept, while it is still hers', () => {
    const full = new AiClient({ ...fakeSpace([], async () => ''), aiEnqueue: () => { throw new Error('the queue is full'); } }, async () => [link]);
    expect(() => full.submit('{}', 'b')).toThrow('the queue is full');
  });
  it('tries the next address only when the Mac does not answer, and never queues twice', async () => {
    const tried: string[] = [];
    const space = fakeSpace([], async () => JSON.stringify({ sent: [], waiting: 0, busy: false }));
    const wrapped: AiSpace = {
      ...space,
      aiFlush: async (to) => {
        tried.push(to.port.toString());
        if (to.port === 1) throw new Error('Unreachable');
        return space.aiFlush(to);
      },
    };
    const client = new AiClient(wrapped, async () => [link, { ...link, port: 2 }]);
    await client.flush();
    expect(tried).toEqual(['1', '2']);
    const stranger = new AiClient({ ...space, aiAsk: async () => { throw new Error('NotPaired'); } }, async () => [link, { ...link, port: 2 }]);
    expect(await stranger.ask('{}', false)).toEqual({ kind: 'away' });
  });
  it('is not away when the Mac is there and does not take the sync the step needs: its reason is the answer', async () => {
    const refused = Object.assign(new Error('LinkError.Refused'), { tag: 'Refused', inner: { reason: 'otherCopy' } });
    const client = new AiClient({ ...fakeSpace([], async () => '{}'), aiAsk: async () => { throw refused; } }, async () => [link]);
    const answer = await client.ask('{}', true);
    expect(answer).toEqual({ kind: 'reply', reply: { type: 'refused', reason: 'otherCopy', detail: '' } });
    expect(refusalText('otherCopy')).toContain('otra copia');
  });
  it('reports away when there is no Mac at all', async () => {
    const client = new AiClient(fakeSpace([], async () => '{}'), async () => null);
    expect(await client.ask('{}', true)).toEqual({ kind: 'away' });
    expect(await client.flush()).toBeNull();
  });
});

describe('what waits while the Mac is in use', () => {
  it('says so, and goes on waiting', () => {
    const item = { id: 'r', at: 'x', workId: 'w', branchId: 'b', kind: 'chat', text: 'x', state: 'waiting', reason: 'busy: a run is under way', call: { type: 'stop', workId: 'w', conversationId: 'c' } } as const;
    expect(queueState(item)).toBe('Tu Mac está ocupado. Se enviará en cuanto pueda.');
    expect(queueState({ ...item, reason: 'otherSpace' })).toBe('Tu Mac tiene abierto otro espacio.');
    expect(queueState({ ...item, reason: 'noVersions' })).toBe(sync.problems.noVersions);
    expect(queueState({ ...item, reason: null })).toBe('Esperando a tu Mac');
  });
});

describe('what an answer quotes', () => {
  const place = { kind: 'branch' as const, id: 'b', label: 'Parte (II)', quote: 'La campana suena' };
  const quoted = turn({ citations: [{ quote: 'La campana suena', place }, { quote: 'Lena no volvió', place: null }] });

  it('names the place of each quote and keeps apart the words the work does not hold', () => {
    const view = turnView(quoted);
    expect(view.places).toEqual([{ quote: 'La campana suena', label: 'Parte (II)' }]);
    expect(view.missing).toEqual(['Lena no volvió']);
  });

  it('says nothing while the answer is being written, or when nothing was checked', () => {
    expect(turnView({ ...quoted, stage: 'thinking' })).toMatchObject({ places: [], missing: [] });
    expect(turnView(turn())).toMatchObject({ places: [], missing: [] });
  });
});
