import { discoveries as words } from '../copy/discoveries';
import { fill } from '../copy/es';
import type { AdditionRoot, AdditionTarget, Discoveries, DiscoveryChange } from '../engine/bindings';
import { READER } from './discoveries';
import { planned } from './discoveries-panel';

/** How the words are to be kept in a root. */
export type KeepChoice = 'learns' | 'together' | 'alias' | 'field' | 'quote';

export function wordCount(text: string): number {
  return text.split(/\s+/u).filter((word) => /[\p{L}\p{N}]/u.test(word)).length;
}

/** A fixed rule, with no AI: one to three words read as another name, a sentence as a fact. */
export function isName(words: string, block: boolean): boolean {
  const count = wordCount(words);
  return !block && count >= 1 && count <= 3;
}

/** What the second step offers, the root's own option first. */
export function choices(target: AdditionTarget, words: string, block: boolean): KeepChoice[] {
  const own: KeepChoice[] = [];
  if (target.learns && !block) own.push('learns');
  if (target.together && !block) own.push('together');
  const alias: KeepChoice[] = isName(words, block) ? ['alias'] : [];
  const field: KeepChoice[] = target.fields.length ? ['field'] : [];
  return [...own, ...alias, ...field, 'quote'];
}

/** The one already chosen when the second step opens: a whole block is shown as it is. */
export function proposed(offered: readonly KeepChoice[], block: boolean): KeepChoice {
  return block ? 'quote' : offered[0] ?? 'quote';
}

function plain(text: string): string {
  return text.normalize('NFD').replace(/\p{M}/gu, '').toLocaleLowerCase('es').trim();
}

/** The roots whose name or other name holds what she writes. */
export function matching(roots: readonly AdditionRoot[], query: string): AdditionRoot[] {
  const wanted = plain(query);
  return roots.filter((root) => [root.name, ...root.aliases].some((name) => plain(name).includes(wanted)));
}

/** The words as the name of a new root. */
export function asName(words: string): string {
  const flat = words.replace(/\s+/gu, ' ').trim().replace(/[.,;:!?…]+$/u, '');
  return flat.charAt(0).toLocaleUpperCase('es') + flat.slice(1);
}

/** Where the card stands: under the selection, or over it when there is no room below. */
export function beside(anchor: { top: number; left: number; bottom: number }, view: { width: number; height: number }): { left: number; top: number | null; bottom: number | null } {
  const width = 372;
  const room = 440;
  const left = Math.max(8, Math.min(anchor.left, view.width - width - 8));
  const below = view.height - anchor.bottom >= room || anchor.top < room;
  return below ? { left, top: Math.max(8, Math.min(anchor.bottom + 8, view.height - room)), bottom: null } : { left, top: null, bottom: view.height - anchor.top + 8 };
}

/** The part a chosen sentence is in, among those of the work's moments: where someone can be said to find it out. */
export interface LearnedAt {
  readonly read: Discoveries;
  readonly id: string;
  readonly label: string;
}

export function learnedAt(read: Discoveries | null, document: string): LearnedAt | null {
  const part = read?.parts.find((one) => one.id === document);
  return read && part ? { read, id: part.id, label: part.label } : null;
}

/** Those who can find it out there: who reads first, then the work's people. */
export function knowersAt(people: readonly AdditionRoot[], at: LearnedAt | null): readonly AdditionRoot[] {
  return at ? [{ id: READER, name: words.reader, typeId: '', aliases: [] }, ...people] : people;
}

/** What was planned for who is chosen, on this root. */
function expected(at: LearnedAt, rootId: string, who: string) {
  const secret = at.read.secrets.find((one) => one.id === rootId);
  return secret ? planned(secret, who)?.planned : undefined;
}

/** «Lo tenías previsto en 10 (I). Pasa a 8 (III).»; suspecting leaves it where it was, so it says nothing. */
export function movesLine(at: LearnedAt | null, rootId: string, who: string, suspects: boolean): string {
  const from = at && !suspects ? expected(at, rootId, who)?.at : null;
  return at && from != null ? fill(words.moves, { from: at.read.parts[from]?.label ?? '', to: at.label }) : '';
}

/**
 * The moment that happens here, with its sentence: for who reads, and for whoever had it planned. None for anyone else, whose
 * knowing is added as any other words are.
 */
export function reachedChange(at: LearnedAt | null, rootId: string, said: { who: string; suspects: boolean; quote: string }): DiscoveryChange | null {
  if (!at || (said.who !== READER && !expected(at, rootId, said.who))) return null;
  return { kind: 'reached', who: said.who, know: said.suspects ? 'suspects' : 'knows', part: at.id, quote: said.quote, property: words.property };
}
