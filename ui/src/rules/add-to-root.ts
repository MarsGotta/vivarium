import type { AdditionRoot, AdditionTarget } from '../engine/bindings';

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
