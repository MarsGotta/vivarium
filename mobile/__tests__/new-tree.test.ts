import { joinWith } from '@ui/rules/phrases';
// «Nuevo árbol» from the engine's own payloads (`crates/mobile/tests/payloads/new_tree.rs`): the kits and their forms, a conversation
// after the engine took the fake Claude's reply into it, and a turn waiting for the Mac.
import { es } from '@ui/copy/es';
import type { NewTreeOptions, TreeDraft } from '@engine/bindings';

import { queueState, type Queued } from '../src/features/team/ai';
import {
  changedFields,
  createError,
  discussCall,
  draftLine,
  formChips,
  hasZeed,
  isEmpty,
  kitOf,
  liveRoots,
  named,
  newDraft,
  shortLine,
  sideRows,
  summary,
  threadTurns,
  waitingTurns,
  withDecision,
  withField,
} from '../src/features/library/new-tree/new-tree';
import answeredPayload from './payloads/new-tree/answered.json';
import optionsPayload from './payloads/new-tree/options.json';
import queuedPayload from './payloads/new-tree/queued.json';

const options = optionsPayload as unknown as NewTreeOptions;
const answered = answeredPayload as unknown as TreeDraft;
const queued = queuedPayload as unknown as Queued;
const narrative = kitOf(options, 'long-form-narrative');
const types = narrative?.rootTypes ?? [];

describe('the kinds she chooses from', () => {
  it('lists every form of every kit, then the kit to come, drawn and never chosen', () => {
    const chips = formChips(options.kits, { kitId: 'long-form-narrative', form: 'serial' }, false);
    expect(chips.map((chip) => chip.label)).toEqual([
      'Libre',
      'Novela por capítulos',
      'Serie por entregas',
      'Colección de poemas',
      'Un poema',
      'Un texto',
      'Colección de textos',
      // E149 (P28): a script is the fifth species, still to come.
      'Guion',
      'Escritura técnica',
    ]);
    expect(chips.filter((chip) => chip.pressed).map((chip) => chip.label)).toEqual(['Serie por entregas']);
    expect(chips.filter((chip) => chip.disabled).map((chip) => chip.label)).toEqual(['Guion', 'Escritura técnica']);
  });

  it('keeps a conversation that holds turns or roots in its kit', () => {
    const chips = formChips(options.kits, { kitId: 'long-form-narrative', form: 'serial' }, true);
    expect(chips.filter((chip) => !chip.disabled).map((chip) => chip.label)).toEqual(['Novela por capítulos', 'Serie por entregas']);
  });

  it('offers the first kit and its default form to a new conversation', () => {
    const kit = kitOf(options, '');
    expect(kit?.id).toBe('long-form-narrative');
    const draft = newDraft(options.newDraftId, kit!);
    expect(draft.details).toEqual({ name: '', kitId: 'long-form-narrative', form: 'serial' });
    expect(isEmpty(draft, 0)).toBe(true);
    expect(isEmpty(draft, 1)).toBe(false);
    expect(hasZeed(draft)).toBe(false);
  });

  it('needs a name with something to read in it', () => {
    expect(named('Las noches largas')).toBe(true);
    expect(named('  ¿?  ')).toBe(false);
  });
});

describe('the conversation', () => {
  it('shows the reply with the line of what it changed and the roots it proposed, with their exact words', () => {
    const [turn] = threadTurns(answered, types);
    expect(turn?.question).toBe('Una farera se queda en el faro.');
    expect(turn?.answer).toBe('¿Qué está dispuesta a dejar la nieta?');
    expect(turn?.activity).toBe('Semilla actualizada · 2 raíces propuestas');
    expect(turn?.roots.map((root) => [root.name, root.typeLabel, root.icon, root.description, root.decision])).toEqual([
      ['La abuela', 'Personaje', 'user', 'Farera jubilada.', 'pending'],
      ['La nieta', 'Personaje', 'user', 'Viene a llevársela y acaba quedándose.', 'pending'],
    ]);
  });

  it('hides a root she discarded and keeps the one she accepted', () => {
    const decided = withDecision(withDecision(answered, 0, 'accepted'), 1, 'discarded');
    expect(threadTurns(decided, types)[0]?.roots.map((root) => [root.name, root.decision])).toEqual([['La abuela', 'accepted']]);
    expect(liveRoots(decided, types).map((root) => root.index)).toEqual([0]);
  });

  it('marks the fields the last reply changed until she writes in them, and her field is hers from then on', () => {
    expect(changedFields(answered, [])).toEqual(['premise', 'centralProblem']);
    expect(changedFields(answered, ['premise'])).toEqual(['centralProblem']);
    const mine = withField(answered, 'premise', 'Mía.');
    expect(mine.zeed.premise).toBe('Mía.');
    expect(mine.authored).toEqual(['premise']);
  });

  it('shows a turn waiting for the Mac with the chat’s wording', () => {
    const waiting = waitingTurns([queued, { ...queued, id: 'chat', kind: 'chat' }], answered.id);
    expect(waiting.map((item) => [item.text, queueState(item)])).toEqual([['¿Y si la nieta no quiere quedarse?', 'Esperando a tu Mac']]);
    expect(waitingTurns([queued], 'another')).toEqual([]);
  });

  it('asks the Mac with the conversation and her words, leaving the id to the queue', () => {
    expect(JSON.parse(discussCall(answered, 'Hola'))).toEqual({ type: 'discussTree', id: '', draft: answered, question: 'Hola' });
  });
});

describe('how the tree would start', () => {
  it('names the documents and counts only the roots she accepted', () => {
    expect(summary(answered, narrative, true)).toEqual({ title: 'Así empezaría «Las noches largas»', line: 'Serie por entregas · Semilla y Escaleta' });
    const both = withDecision(withDecision(answered, 0, 'accepted'), 1, 'accepted');
    expect(summary(both, narrative, true).line).toBe('Serie por entregas · Semilla, Escaleta y 2 raíces');
    const poems = { ...answered, details: { name: 'Sal', kitId: 'poetry', form: 'collection' }, roots: [] };
    expect(summary(poems, kitOf(options, 'poetry'), false).line).toBe('Colección de poemas · Semilla');
  });

  it('draws the iPad’s «Lo que va saliendo» as far as the conversation has come', () => {
    expect(sideRows(answered, narrative, types)).toEqual([
      { key: 'name', icon: 'trees', title: 'Las noches largas', detail: 'Título provisional' },
      { key: 'kind', icon: 'shapes', title: 'Serie por entregas', detail: 'Especie' },
      { key: 'zeed', icon: 'sprout', title: 'Semilla', detail: 'Una farera se niega a dejar el faro…' },
      { key: 'roots', icon: 'users', title: 'La abuela y La nieta', detail: '2 raíces' },
    ]);
    const blank = newDraft('x', narrative!);
    expect(sideRows(blank, narrative, types).map((row) => row.detail)).toEqual(['Título provisional', 'Especie', es.newTree.undecided]);
  });

  it('says a taken name as the desktop does', () => {
    expect(createError(new Error('Failed: folderTaken'))).toBe(es.newTree.taken);
    expect(createError(new Error('anything else'))).toBe(es.newTree.error);
  });

  it('describes a conversation left half way as the desktop’s library does', () => {
    expect(draftLine(answered)).toBe('Semilla con premisa · 2 raíces propuestas');
    expect(draftLine(newDraft('x', narrative!))).toBe('Semilla en blanco');
  });
});

describe('the small words', () => {
  it('joins names as Spanish does and cuts a line at a word', () => {
    expect(joinWith(['La abuela'], 'y')).toBe('La abuela');
    expect(joinWith(['A', 'B', 'C'], 'y')).toBe('A, B y C');
    expect(shortLine('Una farera se niega a dejar el faro automatizado.', 36)).toBe('Una farera se niega a dejar el faro…');
    expect(shortLine('Corta.', 36)).toBe('Corta.');
  });
});
