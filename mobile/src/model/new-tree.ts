// What «Nuevo árbol» (P3) draws, from the desktop's payloads: the kinds she can choose (each kit's forms), the conversation with the
// line above each reply that changed something, the roots each reply proposed with their exact words to accept or discard, what
// waits for her Mac, the card that says how the tree would start and the iPad's «Lo que va saliendo». The turns run on the Mac and
// the engine takes each reply into the saved conversation; this file only reads. Pure, so Jest runs it without the phone.
import { es, fill } from '@ui/copy/es';
import { turnActivity } from '@ui/rules/library';
import type { KitChoice, NewTreeOptions, RootDecision, RootIdeaCard, RootType, TreeDraft, Zeed, ZeedField } from '@engine/bindings';

import type { Queued } from './ai';
import { newTreeWords as words } from './new-tree-copy';

/** The kit whose levels she names herself. */
export const FREE = 'free';

export const FIELDS: readonly ZeedField[] = ['premise', 'centralProblem', 'intention'];

const blankZeed: Zeed = { premise: '', centralProblem: '', intention: '' };

export function parseOptions(text: string): NewTreeOptions {
  return JSON.parse(text) as NewTreeOptions;
}

/** A kind she can choose: one form of one kit, as the board's `.vm-pick` draws it. A kit still to come is drawn and never chosen. */
export interface FormChip {
  readonly key: string;
  readonly kitId: string | null;
  readonly formId: string | null;
  readonly label: string;
  readonly pressed: boolean;
  readonly disabled: boolean;
}

/**
 * Every form of every kit, in the kits' order, and then the kits that will come later, as the desktop lists them. Once the
 * conversation holds turns or roots, those belong to its kit: only that kit's forms can still be chosen.
 */
export function formChips(kits: readonly KitChoice[], chosen: { readonly kitId: string; readonly form: string }, locked: boolean): FormChip[] {
  // A free work is one kind (NuevaObra), first: how it comes out is asked under it.
  const free = kits
    .filter((kit) => kit.id === FREE)
    .map((kit) => ({ key: kit.id, kitId: kit.id, formId: kit.defaultForm, label: kit.name, pressed: kit.id === chosen.kitId, disabled: locked && kit.id !== chosen.kitId }));
  const forms = kits.filter((kit) => kit.id !== FREE).flatMap((kit) =>
    kit.forms.map((form) => ({
      key: `${kit.id}:${form.id}`,
      kitId: kit.id,
      formId: form.id,
      label: form.label,
      pressed: kit.id === chosen.kitId && form.id === chosen.form,
      disabled: locked && kit.id !== chosen.kitId,
    })),
  );
  const later = es.newTree.laterKits.map((name) => ({ key: `later:${name}`, kitId: null, formId: null, label: name, pressed: false, disabled: true }));
  return [...free, ...forms, ...later];
}

/** The kit the conversation grows from: the one chosen, else the first, which is offered by default. */
export function kitOf(options: NewTreeOptions | null, kitId: string): KitChoice | null {
  const kits = options?.kits ?? [];
  return kits.find((kit) => kit.id === kitId) ?? kits[0] ?? null;
}

/** A conversation not yet saved, with the name, kit and form she chose. */
export function newDraft(id: string, kit: KitChoice): TreeDraft {
  return { id, details: { name: '', kitId: kit.id, form: kit.defaultForm }, zeed: blankZeed, turns: [], authored: [], roots: [] };
}

/** Whether the name is a name: the engine refuses one with nothing to read in it. */
export function named(name: string): boolean {
  return /[\p{L}\p{N}]/u.test(name);
}

export function hasZeed(draft: TreeDraft): boolean {
  return FIELDS.some((key) => draft.zeed[key].trim() !== '');
}

/** Whether there is nothing to keep: «Cancelar» then asks nothing and keeps nothing, as on the desktop. */
export function isEmpty(draft: TreeDraft, waiting: number): boolean {
  return draft.turns.length === 0 && draft.roots.length === 0 && !hasZeed(draft) && waiting === 0;
}

/** What she asked of this conversation that the Mac has not answered yet, oldest first. */
export function waitingTurns(queue: readonly Queued[], draftId: string): Queued[] {
  return queue.filter((item) => item.kind === 'tree' && item.workId === draftId);
}

/** A root a reply proposed, as she decides it. */
export interface RootCard {
  /** Where it sits among the conversation's roots, which is what a decision names. */
  readonly index: number;
  readonly name: string;
  readonly typeLabel: string;
  readonly icon: string;
  /** The exact words the reply gave it, which the root's file will hold. */
  readonly description: string;
  readonly decision: RootDecision;
}

export interface ThreadTurn {
  readonly question: string;
  readonly answer: string;
  /** «Semilla actualizada · 2 raíces propuestas», or none when the reply changed nothing. */
  readonly activity: string | null;
  /** The roots this reply brought, but the ones she discarded. */
  readonly roots: readonly RootCard[];
}

function rootCard(card: RootIdeaCard, index: number, types: readonly RootType[]): RootCard | null {
  const kind = types.find((type) => type.id === card.idea.typeId);
  if (!kind) return null;
  return { index, name: card.idea.name, typeLabel: kind.label, icon: kind.icon, description: card.idea.description, decision: card.decision };
}

/**
 * The turns of the conversation, each with the roots its reply proposed. A reply adds its new roots after the ones the conversation
 * held, so the roots of each turn are the next `rootsProposed` of the list.
 */
export function threadTurns(draft: TreeDraft, types: readonly RootType[]): ThreadTurn[] {
  let next = 0;
  return draft.turns.map((turn) => {
    const indices = Array.from({ length: turn.rootsProposed }, (_, at) => next + at);
    next += turn.rootsProposed;
    const roots = indices
      .map((index) => (draft.roots[index] ? rootCard(draft.roots[index], index, types) : null))
      .filter((card): card is RootCard => card !== null && card.decision !== 'discarded');
    return { question: turn.question, answer: turn.answer, activity: turnActivity(turn), roots };
  });
}

/** Every root of the conversation she has not discarded, for the sheet where she decides them. */
export function liveRoots(draft: TreeDraft, types: readonly RootType[]): RootCard[] {
  return draft.roots
    .map((card, index) => rootCard(card, index, types))
    .filter((card): card is RootCard => card !== null && card.decision !== 'discarded');
}

/** «La abuela y la nieta»; «A, B y C». */
export function spokenList(items: readonly string[]): string {
  if (items.length <= 1) return items[0] ?? '';
  return `${items.slice(0, -1).join(', ')} y ${items[items.length - 1]}`;
}

function formLabel(kit: KitChoice | null, form: string): string {
  if (kit?.id === FREE) return kit.name;
  return kit?.forms.find((choice) => choice.id === form)?.label ?? '';
}

/** The card at the end of the conversation (`.vm-card`): how the tree would start if she created it now. */
export interface Summary {
  readonly title: string;
  /** «Serie por entregas · Semilla, Escaleta y 2 raíces»: what creating it writes, the roots she accepted counted. */
  readonly line: string;
}

export function summary(draft: TreeDraft, kit: KitChoice | null, outline: boolean): Summary {
  const accepted = draft.roots.filter((root) => root.decision === 'accepted').length;
  const parts = [words.zeed, ...(outline ? [words.outline] : []), ...(accepted > 0 ? [words.roots(accepted)] : [])];
  const name = draft.details.name.trim() || words.unnamed;
  const form = formLabel(kit, draft.details.form);
  return { title: words.startsAs(name), line: [form, spokenList(parts)].filter(Boolean).join(' · ') };
}

/** A row of the iPad's «Lo que va saliendo». */
export interface SideRow {
  readonly key: 'name' | 'kind' | 'zeed' | 'roots';
  readonly icon: string;
  readonly title: string;
  readonly detail: string;
}

/** The icon that stands for the roots: their kind's when they share one (two people are `users`), the roots' own otherwise. */
function rootsIcon(cards: readonly RootCard[]): string {
  const icons = new Set(cards.map((card) => card.icon));
  if (icons.size !== 1) return 'network';
  const [icon] = [...icons];
  return icon === 'user' && cards.length > 1 ? 'users' : (icon ?? 'network');
}

/** The first words of a text on one line, cut at a word with «…» when it is longer than `room` characters. */
export function shortLine(text: string, room: number): string {
  const line = text.split(/\s+/).filter(Boolean).join(' ');
  if (line.length <= room) return line;
  const cut = line.slice(0, room).replace(/\s+\S*$/, '');
  return `${cut || line.slice(0, room)}…`;
}

/** What the iPad shows beside the conversation: the name, the kind, the Semilla and the roots, as far as they have come. */
export function sideRows(draft: TreeDraft, kit: KitChoice | null, types: readonly RootType[]): SideRow[] {
  const rows: SideRow[] = [
    { key: 'name', icon: 'trees', title: draft.details.name.trim() || words.unnamed, detail: words.provisional },
    { key: 'kind', icon: 'shapes', title: formLabel(kit, draft.details.form), detail: words.kind },
    { key: 'zeed', icon: 'sprout', title: words.zeed, detail: shortLine(draft.zeed.premise, 36) || es.newTree.undecided },
  ];
  const roots = liveRoots(draft, types);
  if (roots.length === 0) return rows;
  return [...rows, { key: 'roots', icon: rootsIcon(roots), title: spokenList(roots.map((root) => root.name)), detail: words.roots(roots.length) }];
}

/** The fields of the Semilla the last reply changed, but the ones she wrote since: drawn in moss on a tint, as on the desktop. */
export function changedFields(draft: TreeDraft, edited: readonly ZeedField[]): ZeedField[] {
  const last = draft.turns[draft.turns.length - 1];
  return (last?.changed ?? []).filter((field) => !edited.includes(field));
}

/** The conversation after she wrote a field of the Semilla herself: the field is hers from then on. */
export function withField(draft: TreeDraft, key: ZeedField, value: string): TreeDraft {
  return { ...draft, zeed: { ...draft.zeed, [key]: value }, authored: [...new Set([...draft.authored, key])] };
}

/** The conversation after she accepted or discarded the root at `index`. */
export function withDecision(draft: TreeDraft, index: number, decision: RootDecision): TreeDraft {
  return { ...draft, roots: draft.roots.map((root, at) => (at === index ? { ...root, decision } : root)) };
}

/** The request that asks the Mac for a turn (`AiCall` `discussTree`); the engine gives it its id when it is queued. */
export function discussCall(draft: TreeDraft, question: string): string {
  return JSON.stringify({ type: 'discussTree', id: '', draft, question });
}

/** What a failed creation says: a name whose folder exists, or that it could not be saved. */
export function createError(error: unknown): string {
  return String(error).includes('folderTaken') ? es.newTree.taken : es.newTree.error;
}

/** «2 raíces propuestas», the line the desktop's library gives a conversation left half way. */
export function draftLine(draft: TreeDraft): string {
  const roots = draft.roots.filter((root) => root.decision !== 'discarded').length;
  const seed = draft.zeed.premise.trim() ? es.library.draftSeed.withPremise : es.library.draftSeed.blank;
  return roots === 0 ? seed : `${seed} · ${fill(roots === 1 ? es.library.draftRoots.one : es.library.draftRoots.many, { count: String(roots) })}`;
}
