import type { CommentCard, CycleClose, IndexedCraft, NormReport, NormSlip, PublishInfo, ReviewProgress, ReviewReading } from '@engine/bindings';

import { outcomeOf, attempt } from '../src/lib/review-bridge';
import { canFinish, closeGroups, closeState, countLine, subLine, versionLine } from '../src/model/close';
import { craftLines, footLine, nowModel, nowSteps, openByGroup, plainSteps, publishModel, readingRows, readLabel, sameModelNote, stepWords, stoppedModel, upToDate, type ReadingNews } from '../src/model/check';
import { actionFor, chipWord, commentList, commentsTitle, exactLine, labelOf, noteAction, toneOfComment } from '../src/model/review';
import { toolStates } from '../src/model/toolbar';
import { mentionGroups, mentionText } from '../src/model/mention';
import commentsJson from './payloads/review/comments.json';
import normJson from './payloads/review/norm.json';
import closeJson from './payloads/review/close.json';
import publishJson from './payloads/review/publish-info.json';
import rootsJson from './payloads/review/roots.json';

// The payloads are what the bridge returns for `fixtures/mobile-space`, as the engine's own commands do on the Mac.
const cards = JSON.parse(JSON.stringify(commentsJson)) as CommentCard[];
const norm = JSON.parse(JSON.stringify(normJson)) as NormReport;
const close = JSON.parse(JSON.stringify(closeJson)) as CycleClose;
const info = JSON.parse(JSON.stringify(publishJson)) as PublishInfo;
const roots = JSON.parse(JSON.stringify(rootsJson)) as Parameters<typeof mentionGroups>[0];

describe('the comments panel', () => {
  const list = commentList(cards);

  it('lists the open comments that have a place in the text, and counts them for the segment', () => {
    expect(list.rows).toHaveLength(3);
    expect(list.open).toBe(3);
    expect(commentsTitle(list.open)).toBe('Comentarios · 3');
    expect(commentsTitle(0)).toBe('Comentarios');
    expect(list.detached).toHaveLength(0);
    expect(list.nothing).toBe(false);
    expect(commentList([]).nothing).toBe(true);
  });

  it('tints each chip by its label and says «Tuyo» for the author’s own notes', () => {
    const byQuote = (quote: string) => list.rows.find((row) => row.quote === quote);
    const continuity = byQuote('Se fue el día dos.');
    expect(continuity?.chip).toBe('Continuidad');
    expect(continuity?.tone).toBe(1);
    expect(continuity?.root).toBe('roots/characters/marta.md');
    expect(byQuote('Nora asintió como si lo supiera.')?.chip).toBe('Oficio');
    expect(byQuote('contó los escalones para no pensar')?.chip).toBe('Tuyo');
    const own = cards.find((card) => card.comment.author === 'author');
    expect(own && labelOf(own.comment)).toBe('gusto');
    expect(own && chipWord(own.comment)).toBe('Tuyo');
    expect(own && toneOfComment(own.comment)).toBe(0);
  });

  it('offers Aceptar only where there is a proposal, and the reply and «Mandar a la IA» dimmed for the AI through the Mac', () => {
    const proposal = list.rows.find((row) => row.proposal !== null);
    expect(proposal?.acceptable).toBe(true);
    expect(proposal?.rejectable).toBe(true);
    expect(proposal?.askable).toBe('reply');
    expect(proposal?.raw).toEqual({ before: 'Nora asintió como si lo supiera.', after: 'Nora asintió.' });
    const note = list.rows.find((row) => row.own);
    expect(note?.acceptable).toBe(false);
    expect(note?.askable).toBe('send');
    const flag = list.rows.find((row) => row.quote === 'Se fue el día dos.');
    expect(flag?.acceptable).toBe(false);
    expect(flag?.rejectable).toBe(true);
  });

  it('shows the exact words a proposal writes, with the spaces and line ends that count', () => {
    expect(exactLine({ before: 'a  b', after: 'a b\n' })).toBe('"a  b" → "a b\\n"');
  });

  it('builds the engine’s action for a button, with the ranges the card holds', () => {
    const proposal = list.rows.find((row) => row.proposal !== null);
    if (!proposal) throw new Error('no proposal');
    expect(actionFor(proposal, 'accept')).toEqual({ kind: 'accept', id: proposal.id, ranges: [...proposal.ranges], quote: proposal.quote, proposal: 'Nora asintió.' });
    expect(actionFor(proposal, 'reject', 'estilo')).toEqual({ kind: 'reject', id: proposal.id, proposal: 'Nora asintió.', reason: 'estilo' });
    expect(actionFor(proposal, 'resolve')).toEqual({ kind: 'resolve', id: proposal.id });
    const note = list.rows.find((row) => row.own);
    expect(note && actionFor(note, 'accept')).toBeNull();
  });

  it('keeps a note only with words and a selection', () => {
    const range = { blockId: 'b0', start: 0, end: 4 };
    expect(noteAction('n1', [range], '  Mirar esto  ')).toEqual({ kind: 'note', id: 'n1', ranges: [range], text: 'Mirar esto' });
    expect(noteAction('n1', [range], '   ')).toBeNull();
    expect(noteAction('n1', [], 'Algo')).toBeNull();
  });

  it('draws a decided comment in the resolved list and a comment without a place as loose', () => {
    const decided = cards.map((card, index) => (index === 0 ? { ...card, comment: { ...card.comment, status: 'resolved' as const } } : card));
    const open = commentList(decided);
    expect(open.rows).toHaveLength(2);
    expect(open.hasResolved).toBe(true);
    expect(commentList(decided, { resolved: true }).rows).toHaveLength(1);
    const loose = cards.map((card, index) => (index === 1 ? { ...card, ranges: [] } : card));
    const result = commentList(loose);
    expect(result.rows).toHaveLength(2);
    expect(result.detached).toHaveLength(1);
    expect(result.open).toBe(2);
    expect(result.labels).toEqual(['continuidad', 'oficio', 'gusto']);
  });
});

const offered: ReviewReading[] = [
  { id: 'story', label: 'Historia', about: 'Lo publicado, las raíces y quién sabe qué', chosen: true, lenses: ['consistency'], labels: ['continuidad'] },
  { id: 'writing', label: 'Escritura', about: 'Oficio, voz y tono', chosen: true, lenses: ['craft'], labels: ['oficio', 'voz'] },
  { id: 'proof', label: 'Corrección', about: 'Puntuación fina y estilo', chosen: false, lenses: ['copy'], labels: ['norma'] },
];

const report = (reading: string, stage: ReviewProgress['stage'], comments: number[] = [], provider: ReviewProgress['provider'] = 'claude', reason: ReviewProgress['sameModelReason'] = null): ReviewProgress => ({
  workId: 'mareas', branchId: 'p', stage, commentId: null, lens: null, commentsByLens: comments, reading, provider, fallback: false, secondReading: false, sameModelReason: reason, resetAt: null,
});
const news = (over: Partial<ReadingNews>): ReadingNews => ({ running: false, asked: ['story', 'writing', 'proof'], progress: [], last: null, writers: ['claude'], ...over });

describe('Revisar, al momento', () => {
  const spelled = [{ target: { word: 'tristesa', top: 0, left: 0, from: 1, to: 9 }, correction: 'tristeza', passage: [{ kind: 'del' as const, text: 'tristesa' }, { kind: 'add' as const, text: 'tristeza' }] }];
  const slips = [0, 1, 2].map((at) => ({ slip: norm.slips[at] as NormSlip, passage: [{ kind: 'same' as const, text: `frase ${at}` }] }));

  it('E64: shows the four notices at once, and offers to fix them in one press or one by one', () => {
    const steps = nowSteps({ spelled, slips }, new Set());
    expect(nowModel({ steps, misspelled: 1, names: 0, warnings: 0 })).toEqual({ spelling: '1 falta', marks: '3 avisos', names: 'en orden', early: 'en orden', clear: false, fix: 'Arreglar los 4', oneByOne: true });
    expect(nowModel({ steps: [], misspelled: 0, names: 0, warnings: 0 })).toMatchObject({ clear: true, fix: null, oneByOne: false });
  });

  it('leaves out of «Arreglar los N» a word that may be a name of hers, and out of the list what she left as it is', () => {
    const name = [{ ...(spelled[0] as (typeof spelled)[number]), target: { ...(spelled[0] as (typeof spelled)[number]).target, word: 'Theo' }, correction: 'Tea', passage: [{ kind: 'del' as const, text: 'Theo' }, { kind: 'add' as const, text: 'Tea' }] }];
    const steps = nowSteps({ spelled: name, slips }, new Set());
    expect(plainSteps(steps)).toHaveLength(3);
    expect(nowSteps({ spelled: name, slips }, new Set([steps[0]?.key ?? '']))).toHaveLength(3);
  });

  it('E54: names what «Uno a uno» is on and why it is one', () => {
    const steps = nowSteps({ spelled: [], slips }, new Set());
    expect(stepWords(steps, 1)).toEqual({ title: 'Rayas y comillas · 2 de 3', why: 'El diálogo se abre con raya, no con guion.' });
  });

  it('draws the craft of the part: the rhythm, the dialogue and what repeats most', () => {
    const repeats: IndexedCraft = { ...norm.craft, dialogue: 42, repeats: [{ word: 'despacio', count: 3 }], crutch: [] };
    expect(craftLines(repeats).detail).toBe('Diálogo 42 % · lo que más repites: «despacio» ×3');
    expect(craftLines(repeats).title).toMatch(/^Ritmo (variado|parejo)$/);
  });
});

describe('Revisar, que la lea la IA', () => {
  it('E35: says which reading is done, which is under way and which comes after', () => {
    const rows = readingRows(news({ running: true, progress: [report('story', 'done', [1], 'codex'), report('writing', 'reviewing')] }), offered);
    expect(rows.map((row) => [row.label, row.reader, row.state, row.says])).toEqual([
      ['Historia', 'Codex', 'done', '1 comentario'],
      ['Escritura', 'Claude', 'reading', 'leyendo…'],
      ['Corrección', '', 'next', 'después'],
    ]);
  });

  it('E06: says in which reading it stopped, keeps what was made and offers Codex for Claude’s limit', () => {
    const stopped = stoppedModel(news({ progress: [report('story', 'done', [4]), report('writing', 'usageLimit')] }), offered);
    expect(stopped).toEqual({ title: 'La lectura se detuvo en Escritura', body: 'Claude llegó a su límite de uso. Los 4 comentarios ya creados se quedan.', from: 1, codex: true });
    expect(stoppedModel(news({ progress: [report('story', 'done')] }), offered)).toBeNull();
    expect(stoppedModel(news({ progress: [report('story', 'cancelled')] }), offered)).toBeNull();
  });

  it('E50: says that the same model drafts and reads when Codex is down', () => {
    const note = sameModelNote(news({ running: true, progress: [report('story', 'reviewing', [], 'claude', 'codexOff')] }), offered);
    expect(note).toEqual({ title: 'Esta vez redacta y revisa el mismo modelo', body: 'Codex está desconectado, así que Historia la lee Claude. Puede pasar por alto lo que él mismo escribió.' });
    expect(sameModelNote(news({ running: true, writers: ['codex'], progress: [report('story', 'reviewing', [], 'claude', 'codexOff')] }), offered)).toBeNull();
  });

  it('says it was read while what is marked has been and nothing changed, and not once a paragraph did', () => {
    const at = '2026-12-24T14:41:00+00:00';
    const last = { at, readings: [{ id: 'story', comments: 0 }, { id: 'writing', comments: 0 }], changed: 0 };
    const now = Date.parse(at) / 1000 + 60;
    expect(upToDate(last, ['story', 'writing'], offered, 'feminine', now)).toMatchObject({ names: 'Historia y Escritura', comments: 'sin comentarios' });
    expect(upToDate({ ...last, changed: 2 }, ['story', 'writing'], offered, 'feminine', now)).toBeNull();
    expect(upToDate(last, ['story', 'proof'], offered, 'feminine', now)).toBeNull();
    expect(readLabel('Parte', 'feminine', false)).toBe('Leer la parte');
    expect(readLabel('Parte', 'feminine', true)).toBe('Leer la selección');
    expect(footLine(null, false, false, now)).toBe('Lo que encuentre llega como comentarios. Todavía no lo ha leído nadie. Nada bloquea: publicas cuando quieras.');
    expect(footLine(null, false, false, now, true)).toBe('Lo que encuentre llega como comentarios. Todavía no lo ha leído nadie. Nada bloquea: apruebas cuando quieras.');
    expect(footLine(null, true, true, now)).toBe('Lo que encuentre llega como comentarios.');
  });

  it('E45, E46: the comments of the story reading are named Historia, and hers «Tuyo»', () => {
    const base = cards[0]?.comment as CommentCard['comment'];
    expect(chipWord({ ...base, author: 'ai', label: 'continuidad' }, offered)).toBe('Historia');
    expect(chipWord({ ...base, author: 'ai', label: 'voz' }, offered)).toBe('Escritura');
    expect(chipWord({ ...base, author: 'author', label: null }, offered)).toBe('Tuyo');
  });
});

describe('Publicar', () => {
  const input = { info: { ...info, facts: ['Lena se fue'], readingMinutes: 6 }, label: 'Parte (I)', gender: 'feminine' as const, misspelled: 1, slips: 0, comments: [{ label: 'Historia', own: false, count: 1 }], last: null };

  it('E64: says what is still open and that it does not keep her from publishing', () => {
    const model = publishModel(input);
    expect(model.title).toBe('¿Marcar la parte (i) como publicada?');
    expect(model.facts).toBe('1 hecho que sale de esta parte pasa de borrador a firme: Lena se fue.');
    expect(model.reading).toBe('Unos 6 minutos de lectura');
    expect(model.open).toBe('Queda abierto: 1 falta y 1 comentario de historia');
    expect(model.since).toBe('No impide publicar.');
    const since = publishModel({ ...input, last: { at: '2026-12-24T14:41:00+00:00', readings: [], changed: 2 } }).since;
    expect(since).toBe('Has cambiado 2 párrafos desde la última lectura. No impide publicar.');
    expect(publishModel({ ...input, misspelled: 0, comments: [] }).open).toBeNull();
  });

  it('counts the open comments of the part by the reading each came from', () => {
    const list = cards.map(({ comment }) => comment);
    const counted = openByGroup(list, offered);
    expect(counted.reduce((total, group) => total + group.count, 0)).toBe(list.filter((comment) => comment.status === 'open').length);
  });
});

describe('Cierre', () => {
  it('groups what a run prepared as the board draws it', () => {
    const groups = closeGroups(close);
    expect(groups.map((group) => group.key)).toEqual(['roots', 'voice']);
    expect(groups[0]?.title).toBe('Raíces');
    expect(groups[0]?.items.map((item) => item.title)).toEqual(['Marta', 'El faro']);
    expect(groups[0]?.acceptable).toBe(true);
    expect(groups[1]?.title).toBe('Voz y práctica');
    expect(groups[1]?.items[0]?.title).toBe('Bitácora de práctica');
  });

  it('keeps the exact Markdown each row would write', () => {
    const first = closeGroups(close)[0]?.items[0];
    expect(first?.raw.before).toBe('Marta barre el muelle cada mañana');
    expect(first?.raw.after).toBe('Marta barrió el muelle cada mañana hasta el día dos');
    expect(first?.rawLine).toBe('Markdown original "Marta barre el muelle cada mañana" · Markdown propuesto "Marta barrió el muelle cada mañana hasta el día dos"');
  });

  it('lets the author finish only when a run prepared it, versions are kept and nothing is pending', () => {
    expect(closeState(close)).toBe('prepared');
    expect(canFinish(close)).toBe(false);
    const decided: CycleClose = { ...close, proposals: close.proposals.map((item, index) => ({ ...item, status: index === 1 ? 'rejected' : 'accepted' })) };
    expect(canFinish(decided)).toBe(true);
    expect(canFinish({ ...decided, keepsVersions: false })).toBe(false);
    expect(canFinish({ ...decided, prepared: false })).toBe(false);
    expect(closeState({ ...close, prepared: false, proposals: [] })).toBe('waiting');
    expect(countLine(decided)).toBe('2 de 3 aceptadas · lo que dejes pendiente sigue aquí la próxima vez');
  });

  it('says which part closed and which version is kept', () => {
    expect(subLine('Parte (III)', true, 'feminine')).toBe('Parte (III) publicada. Esto es lo que cambió.');
    expect(subLine('Parte (III)', false, 'feminine')).toBe('Parte (III) · borrador');
    expect(versionLine('Parte (III)', true, 'feminine', 'Ciclo cerrado: capítulo 8, parte III')).toBe(
      'Parte (III) publicada. Al terminar se guarda la versión «Ciclo cerrado: capítulo 8, parte III».',
    );
  });
});

describe('the toolbar', () => {
  it('enables Insertar, Comentar, Dictar and Revisar on a part she can write in, and leaves IA dimmed for the Mac', () => {
    expect(toolStates({ open: true, locked: false })).toEqual({ insert: 'ready', comment: 'ready', dictate: 'ready', ai: 'ready', review: 'ready' });
  });

  it('keeps the tools that write dimmed on a locked part, and every tool dimmed while nothing is open', () => {
    expect(toolStates({ open: true, locked: true })).toEqual({ insert: 'dimmed', comment: 'ready', dictate: 'dimmed', ai: 'ready', review: 'ready' });
    expect(Object.values(toolStates({ open: false, locked: false })).every((state) => state === 'dimmed')).toBe(true);
  });
});

describe('Mencionar', () => {
  it('lists the work’s roots by type and puts a root’s short name in the text', () => {
    const groups = mentionGroups(roots);
    expect(groups.length).toBeGreaterThan(1);
    const people = groups.find((group) => group.roots.some((root) => root.name === 'Nora'));
    expect(people).toBeDefined();
    const nora = people?.roots.find((root) => root.name === 'Nora');
    expect(nora && mentionText(nora, roots)).toBe('Nora');
    const full = groups.flatMap((group) => group.roots).find((root) => root.name.includes(' '));
    if (full) expect(mentionText(full, roots).length).toBeGreaterThan(0);
  });
});

describe('what the bridge answers', () => {
  it('reads a done answer as its payload, a stale one as «the text moved on» and a failure with its reason', () => {
    expect(outcomeOf({ tag: 'Done', inner: { json: '{"a":1}' } })).toEqual({ kind: 'done', value: { a: 1 } });
    expect(outcomeOf({ tag: 'Stale' })).toEqual({ kind: 'stale' });
    expect(outcomeOf({ tag: 'Failed', inner: { detail: 'no' } })).toEqual({ kind: 'failed', detail: 'no' });
    expect(outcomeOf({ tag: 'Done', inner: { json: '{' } }).kind).toBe('failed');
  });

  it('turns a call that throws into a failure', () => {
    expect(
      attempt(() => {
        throw new Error('boom');
      }).kind,
    ).toBe('failed');
  });
});
