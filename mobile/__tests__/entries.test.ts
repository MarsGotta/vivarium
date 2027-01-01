import type { CanonDocumentView, Resume } from '@engine/bindings';

import type { Queued } from '../src/features/team/ai';
import { attributeCall, attributionCall, attributionNote, canonEntry, decideLineCall, isConversation, polishCall, polishPress, polishRow, proposalLine, proposalsOf, rootQuestion, type Attribution } from '../src/features/team/entries';
import { rootChatPart } from '../src/space/stored-talk';

const queued = (over: Partial<Queued> = {}): Queued => ({
  id: 'q1',
  at: '2026-12-21T10:00:00Z',
  workId: '',
  branchId: '',
  kind: 'polish',
  text: '',
  state: 'waiting',
  reason: null,
  call: { type: 'polish', id: '', polish: true },
  ...over,
});

const document = (over: Partial<CanonDocumentView['lines'][number]> = {}): CanonDocumentView => ({
  document: { id: 't1e6.md', title: 'T1E6', source: null, lines: 3, attributed: 2, scenes: 1, proposed: 0, kind: null, added: null, origin: null, media: null, pictures: [], minutes: null, pages: null, underlined: [] },
  scenes: [{ id: 's001', title: 'Episodio 6', level: 2, episode: null }],
  lines: [
    { id: 'l0001', scene: 0, speaker: 'IRIS', addressee: null, text: '¿Te vas a quedar ahí toda la noche?', time: null, proposal: null },
    { id: 'l0002', scene: 0, speaker: 'NORA', addressee: 'IRIS', text: 'Solo hasta que se vaya el autobús.', time: null, proposal: null },
    { id: 'l0003', scene: 0, speaker: null, addressee: null, text: 'Vale. Pues entonces me quedo contigo.', time: null, proposal: null, ...over },
  ],
});

const answer = (over: Partial<Attribution> = {}): Attribution => ({
  type: 'attribution',
  version: 1,
  running: false,
  stage: null,
  view: document({ proposal: { speaker: 'Iris', addressee: 'Nora', reason: 'Responde a Nora.' } }),
  ...over,
});

describe('«Pulir mi voz» on the phone', () => {
  it('asks the Mac to turn it on or off, or only reads it', () => {
    expect(JSON.parse(polishCall(true))).toEqual({ type: 'polish', id: '', polish: true });
    expect(JSON.parse(polishCall(null))).toEqual({ type: 'polish', id: '', polish: null });
  });

  it('shows the switch as the Mac last said, and says what she asked while it waits', () => {
    const row = polishRow(false, [queued()], 'away');
    expect(row.on).toBe(false);
    expect(row.enabled).toBe(true);
    expect(row.note).toBe('Pediste activarlo. Esperando a tu Mac');
    expect(polishRow(true, [queued({ call: { type: 'polish', id: '', polish: false }, reason: 'busy: a run' })], 'ready').note).toBe(
      'Pediste desactivarlo. Tu Mac está ocupado. Se enviará en cuanto pueda.',
    );
  });

  it('is drawn disabled, and says it needs the Mac, when no Mac is paired', () => {
    const row = polishRow(false, [], 'none');
    expect(row.enabled).toBe(false);
    expect(row.note).toBe('Necesita tu Mac: Claude y Codex trabajan en él.');
    expect(polishRow(false, [], 'ready').note).toBeNull();
  });

  it('asks for the other state, or takes back the change that waits', () => {
    expect(polishPress(polishRow(false, [], 'ready'))).toEqual({ kind: 'ask', polish: true });
    expect(polishPress(polishRow(true, [], 'away'))).toEqual({ kind: 'ask', polish: false });
    expect(polishPress(polishRow(false, [queued()], 'away'))).toEqual({ kind: 'discard', id: 'q1' });
  });
});

describe('«Atribuir con la IA» on the phone', () => {
  it('asks the Mac with the work and the document, follows it and sends her decision with the exact names', () => {
    expect(JSON.parse(attributeCall('tidewater', 't1e6.md'))).toEqual({ type: 'attribute', id: '', workId: 'tidewater', document: 't1e6.md' });
    expect(JSON.parse(attributionCall('tidewater', 't1e6.md', 3))).toEqual({ type: 'attribution', workId: 'tidewater', document: 't1e6.md', seen: 3 });
    const line = answer().view.lines[2];
    const proposal = line ? proposalLine(line) : null;
    expect(proposal?.who).toBe('La IA propone: Iris → Nora');
    expect(proposal?.reason).toBe('Motivo: Responde a Nora.');
    expect(JSON.parse(decideLineCall('tidewater', 't1e6.md', 'l0003', proposal?.confirm ?? { kind: 'dismiss' }))).toEqual({
      type: 'decideLine',
      workId: 'tidewater',
      document: 't1e6.md',
      line: 'l0003',
      action: { kind: 'confirm', speaker: 'Iris', addressee: 'Nora' },
    });
    expect(JSON.parse(decideLineCall('tidewater', 't1e6.md', 'l0003', { kind: 'dismiss' })).action).toEqual({ kind: 'dismiss' });
  });

  it('draws the Mac’s reading of the document, with its proposals, once the Mac answered for it', () => {
    const mine = document();
    expect(canonEntry({ mine, answer: null, queue: [], standing: 'ready' }).view).toBe(mine);
    const entry = canonEntry({ mine, answer: answer(), queue: [], standing: 'ready' });
    expect(entry.view?.lines[2]?.proposal?.speaker).toBe('Iris');
    expect([...proposalsOf(entry.view ?? mine).keys()]).toEqual(['l0003']);
    const other = answer({ view: { ...answer().view, document: { ...answer().view.document, id: 't1e7.md' } } });
    expect(canonEntry({ mine, answer: other, queue: [], standing: 'ready' }).view).toBe(mine);
  });

  it('can be asked while a Mac is paired and a line is open, and waits in the queue while the Mac is away', () => {
    const mine = document();
    expect(canonEntry({ mine, answer: null, queue: [], standing: 'ready' }).canAttribute).toBe(true);
    expect(canonEntry({ mine, answer: null, queue: [], standing: 'away' }).canAttribute).toBe(true);
    expect(canonEntry({ mine, answer: null, queue: [], standing: 'none' }).canAttribute).toBe(false);
    expect(canonEntry({ mine, answer: null, queue: [], standing: 'noAgent' }).canAttribute).toBe(false);
    expect(canonEntry({ mine: document({ speaker: 'NORA' }), answer: null, queue: [], standing: 'ready' }).canAttribute).toBe(false);
    const waiting = queued({ kind: 'canon', workId: 'tidewater', call: { type: 'attribute', id: '', workId: 'tidewater', document: 't1e6.md' } });
    const entry = canonEntry({ mine, answer: null, queue: [waiting], standing: 'away' });
    expect(entry.waiting).toBe(waiting);
    expect(entry.canAttribute).toBe(false);
    expect(entry.note).toBe('Esperando a tu Mac');
    expect(canonEntry({ mine, answer: answer({ running: true }), queue: [], standing: 'ready' }).canAttribute).toBe(false);
  });

  it('says it is reading while it runs, and how it ended, in the desktop’s words', () => {
    expect(attributionNote(answer({ running: true }), null)).toBe('La IA está leyendo el documento…');
    expect(attributionNote(answer({ stage: 'done' }), null)).toBe('La IA ha terminado. Revisa sus propuestas.');
    expect(attributionNote(answer({ stage: 'error' }), null)).toBe('La IA no ha podido atribuir este documento.');
    expect(attributionNote(answer(), null)).toBeNull();
    expect(attributionNote(null, queued({ kind: 'canon', state: 'refused', reason: 'noSpace' }))).toBe('Tu Mac no pudo hacerlo');
  });
});

describe('«Preguntar sobre esta raíz» on the phone', () => {
  it('starts with the desktop’s words for the root and hangs on the part she last wrote', () => {
    expect(rootQuestion('Nora Vance')).toBe('Sobre «Nora Vance»: ');
    const resume = { whereWeAre: null, follow: { branchId: 'branches/ep4-the-storm/ch-07-iris/part-1.md' } } as unknown as Resume;
    expect(rootChatPart(resume)).toBe('branches/ep4-the-storm/ch-07-iris/part-1.md');
    expect(rootChatPart({ whereWeAre: null, follow: null } as unknown as Resume)).toBeNull();
    expect(rootChatPart(undefined)).toBeNull();
  });
});

describe('what the Mac took from the queue', () => {
  it('is followed by the chat only when it started a conversation', () => {
    expect(isConversation('c1')).toBe(true);
    for (const other of ['draft', 'polish', 'canon']) expect(isConversation(other)).toBe(false);
  });
});
