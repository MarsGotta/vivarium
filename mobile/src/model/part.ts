// What the writing screen shows around the text, from what the engine says of the part: the state, the words, how long it reads
// and the Preparar line. The rules are the desktop's (`ui/src/rules/preparation.ts`), shared as they are; the words are the desktop's.
import '../lib/segmenter';
import { es, fill } from '@ui/copy/es';
import type { BranchNode, Preparation, RootCatalogue } from '@engine/bindings';
import { lowerFirst } from '@ui/rules/phrases';
import { castOf, firstSentences, namesList, partNames, planClause, planExcerpt, practiceLine, shortName } from '@ui/rules/preparation';

import type { Block } from './blocks';

export type PartStatus = 'draft' | 'approved' | 'scheduled' | 'published' | 'none';

/** A part opened to be written in, as the bridge returns it (`PartView`), with its JSON read. */
export interface Part {
  readonly id: string;
  readonly label: string;
  /** How a sentence names it: its type's noun, its number and its title. */
  readonly reference: string;
  /** The gender of its type's noun. */
  readonly gender: 'masculine' | 'feminine';
  /** The branch it sits in as a line names it («8 · Nora»), for the way back. */
  readonly parent: string | null;
  readonly status: PartStatus;
  readonly locked: boolean;
  /** Changed after it was approved: a draft again until she says. */
  readonly reopened: boolean;
  readonly blocks: Block[];
  readonly words: number;
  readonly readingMinutes: number;
  /** A token for the bytes read: the next save is made over it. */
  readonly revision: string;
  readonly modifiedAt: number;
  readonly preparation: Preparation | null;
  readonly catalogue: RootCatalogue | null;
}

/** The fields of the bridge's `PartView` this module reads. */
export interface PartRecord {
  readonly id: string;
  readonly label: string;
  readonly reference: string;
  readonly gender: string;
  readonly parent?: string | undefined;
  readonly status: string;
  readonly locked: boolean;
  readonly reopened?: boolean | undefined;
  readonly blocksJson: string;
  readonly words: number;
  readonly readingMinutes: number;
  readonly revision: string;
  readonly modifiedAt: number;
  readonly preparationJson?: string | undefined;
  readonly catalogueJson?: string | undefined;
}

const STATUSES: readonly PartStatus[] = ['draft', 'approved', 'scheduled', 'published', 'none'];

export function parsePart(record: PartRecord): Part {
  const status = STATUSES.find((known) => known === record.status) ?? 'none';
  return {
    id: record.id,
    label: record.label,
    reference: record.reference,
    gender: record.gender === 'masculine' ? 'masculine' : 'feminine',
    parent: record.parent ?? null,
    status,
    locked: record.locked,
    reopened: record.reopened === true,
    blocks: JSON.parse(record.blocksJson) as Block[],
    words: record.words,
    readingMinutes: record.readingMinutes,
    revision: record.revision,
    modifiedAt: record.modifiedAt,
    preparation: record.preparationJson ? (JSON.parse(record.preparationJson) as Preparation) : null,
    catalogue: record.catalogueJson ? (JSON.parse(record.catalogueJson) as RootCatalogue) : null,
  };
}

/** The state's word, as the Mac's badge says it. */
export const STATUS_WORD: Readonly<Record<PartStatus, string>> = {
  draft: 'Borrador',
  approved: 'Aprobada',
  scheduled: 'Programada',
  published: 'Publicada',
  none: '',
};

/** «1.240»: a number with the Spanish dot from a thousand on. */
export function thousands(count: number): string {
  return String(Math.trunc(count)).replace(/\B(?=(\d{3})+(?!\d))/g, '.');
}

/** «1.240 palabras», or «1 palabra». */
export function wordsLine(count: number): string {
  return count === 1 ? '1 palabra' : `${thousands(count)} palabras`;
}

/** «unos 6 min», or «1 min» for a part that reads in a minute. */
export function minutesLine(minutes: number): string {
  return minutes <= 1 ? '1 min' : `unos ${minutes} min`;
}

/** «Borrador · 1.240 palabras · unos 6 min»: the line under the part's title. */
export function metaLine(status: PartStatus, words: number, minutes: number): string {
  return [STATUS_WORD[status], wordsLine(words), minutesLine(minutes)].filter(Boolean).join(es.titleBar.crumbSeparator);
}

/** The state of the text on screen: saved, or waiting to be (the desktop's two). */
export type SaveState = 'saved' | 'unsaved';

export function saveStateWord(state: SaveState): string {
  return state === 'saved' ? es.statusBar.saved : es.statusBar.unsaved;
}

/** The Preparar card is for a part still being written: an approved, scheduled or published part shows none. */
export function preparable(status: PartStatus): boolean {
  return status === 'draft' || status === 'none';
}

/** Past this many characters the plan's sentence gives only its first clause, so that «Salen …» and «Practicar …» show too. */
const PLAN_ROOM = 40;
const FOLDED_NAMES = 2;

/**
 * The folded Preparar line, made as the desktop's `PrepareBar` makes it: what the plan asks of this part, who comes out and what to
 * practise, joined by «·». Null when the engine has no context for the part or the part is no longer being written.
 */
export function prepareLine(part: Part, nodes: readonly BranchNode[]): string | null {
  const context = part.preparation;
  if (!context || !preparable(part.status)) return null;
  const catalogue = part.catalogue ?? undefined;
  const names = partNames(nodes, part.id);
  const plan = planClause(firstSentences(planExcerpt(context.plan, names, context.part_item), 1), PLAN_ROOM);
  const cast = castOf(context.roots, catalogue).map((root) => shortName(root.name, catalogue));
  const practice = practiceLine(context.practice_now, context.practice);
  const parts = [
    plan,
    cast.length ? fill(es.prepare.cast, { names: namesList(cast, FOLDED_NAMES) }) : '',
    practice ? fill(es.prepare.practiceLine, { practice: lowerFirst(practice.replace(/\.$/, '')) }) : '',
  ].filter(Boolean);
  if (parts.length) return parts.join(es.titleBar.crumbSeparator);
  return context.plan ? es.prepare.summary : es.prepare.summaryNoPlan;
}
