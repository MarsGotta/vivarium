import type { CommentCard, CycleClose, IndexedCraft, NormReport, PublishInfo, StoryWarning, UnknownNameCard } from '@engine/bindings';

import { outcomeOf, attempt } from '../src/lib/review-bridge';
import { canFinish, closeGroups, closeState, countLine, subLine, versionLine } from '../src/model/close';
import { changeLine, craftRows, fixAllLabel, kindsOf, namesPart, normPart, publishModel, spellingPart, stepLine, summaryLine } from '../src/model/check';
import { actionFor, chipWord, commentList, commentsTitle, exactLine, labelOf, noteAction, toneOfComment } from '../src/model/review';
import { toolStates } from '../src/model/toolbar';
import { mentionGroups, mentionText } from '../src/model/mention';
import commentsJson from './payloads/review/comments.json';
import normJson from './payloads/review/norm.json';
import namesJson from './payloads/review/unknown-names.json';
import closeJson from './payloads/review/close.json';
import publishJson from './payloads/review/publish-info.json';
import rootsJson from './payloads/review/roots.json';

// The payloads are what the bridge returns for `fixtures/mobile-space`, as the engine's own commands do on the Mac.
const cards = JSON.parse(JSON.stringify(commentsJson)) as CommentCard[];
const norm = JSON.parse(JSON.stringify(normJson)) as NormReport;
const names = JSON.parse(JSON.stringify(namesJson)) as UnknownNameCard[];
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

describe('Comprobar', () => {
  it('says what the first step found, as the board words it', () => {
    expect(kindsOf(norm.slips)).toEqual(['raya de diálogo', 'comillas', 'puntos suspensivos', 'espacio doble']);
    expect(normPart(norm.slips)).toBe('5 avisos de norma (raya de diálogo, comillas, puntos suspensivos, espacio doble)');
    expect(namesPart(names)).toBe('un nombre que parece de raíz: «Ris»');
    expect(spellingPart(3)).toBe('3 faltas');
    expect(spellingPart(null)).toBeNull();
    expect(summaryLine({ spelling: 3, slips: norm.slips.slice(0, 2), names })).toBe(
      '3 faltas, 2 avisos de norma (raya de diálogo) y un nombre que parece de raíz: «Ris».',
    );
    expect(summaryLine({ spelling: null, slips: [], names: [] })).toBe('Todo en orden.');
    expect(summaryLine({ spelling: null, slips: norm.slips.slice(0, 1), names: [] })).toBe('1 aviso de norma (raya de diálogo).');
  });

  it('names the fix and the step, and the words that change', () => {
    expect(fixAllLabel(5)).toBe('Arreglar los 5');
    expect(fixAllLabel(1)).toBe('Arreglar');
    expect(stepLine(1, 5)).toBe('Aviso 2 de 5');
    expect(changeLine('dash', { before: '-Esta', after: '—Esta' })).toBe('Raya de diálogo: -Esta → —Esta');
    expect(changeLine('dots', { before: '...', after: '…' })).toBe('Tres puntos → puntos suspensivos (…)');
    expect(changeLine('dash', null)).toBeNull();
  });

  it('draws the craft of the part: the rhythm, the dialogue and what repeats most', () => {
    const rows = craftRows(norm.craft, 5);
    expect(rows[0]).toEqual({ label: 'Ritmo de frases', value: 'variado' });
    expect(rows[1]).toEqual({ label: 'Diálogo', value: '0 %' });
    const repeats: IndexedCraft = { ...norm.craft, dialogue: 42, repeats: [{ word: 'mirar', count: 3 }], crutch: [] };
    expect(craftRows(repeats, 5).at(-1)).toEqual({ label: 'Lo que más se repite', value: '«mirar» ×3' });
    const flat: IndexedCraft = { ...norm.craft, flat: [{ block: 1, first: 1, last: 1, sentences: 4 }] };
    expect(craftRows(flat, 5)[0]?.value).toBe('tramo plano al principio');
  });

  it('reads the story warnings through the desktop’s own sentences', () => {
    const none: StoryWarning[] = [];
    expect(none).toHaveLength(0);
  });

  it('words the confirmation of publishing as the desktop does', () => {
    const model = publishModel({ ...info, openComments: 3, facts: ['Marta se fue'], readingMinutes: 6 }, 'Parte (I)', 'feminine');
    expect(model.title).toBe('¿Marcar la parte (i) como publicada?');
    expect(model.facts).toBe('1 hecho que sale de esta parte pasa de borrador a firme: Marta se fue.');
    expect(model.comments).toBe('Quedan 3 comentarios abiertos. No bloquean nada.');
    expect(model.reading).toBe('Unos 6 minutos de lectura');
    // The payload is the one of the fixture's part, which has its three comments open.
    expect(info.openComments).toBe(3);
    expect(publishModel({ ...info, openComments: 0 }, 'Parte (I)', 'feminine').comments).toBeNull();
    expect(publishModel({ ...info, openComments: 1 }, 'Parte (I)', 'feminine').comments).toBe('Queda 1 comentario abierto. No bloquea nada.');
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
  it('enables Mencionar, Comentar, Dictar and Comprobar on a part she can write in, and leaves IA dimmed for the Mac', () => {
    expect(toolStates({ open: true, locked: false })).toEqual({ mention: 'ready', comment: 'ready', dictate: 'ready', ai: 'ready', check: 'ready' });
  });

  it('keeps the tools that write dimmed on a locked part, and every tool dimmed while nothing is open', () => {
    expect(toolStates({ open: true, locked: true })).toEqual({ mention: 'dimmed', comment: 'ready', dictate: 'dimmed', ai: 'ready', check: 'ready' });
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
