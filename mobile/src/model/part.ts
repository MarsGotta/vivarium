// What the writing screen shows around the text, from what the engine says of the part: the state, how long it reads, who
// narrates, the planned day and the Preparar line. The rules are the desktop's (`ui/src/rules/preparation.ts`), shared as they are; the words are the desktop's.
import '../lib/segmenter';
import { es, fill } from '@ui/copy/es';
import type { BranchNode, Preparation, RootCatalogue } from '@engine/bindings';
import { badgeWord, lowerFirst } from '@ui/rules/phrases';
import { shortDay, shortPlanned } from '@ui/rules/planned';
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
  /** Who tells it, as the work's data says: her own choice or the one of the branch it sits in. Null when nobody is named. */
  readonly narrator: string | null;
  /** The day it came out, as `YYYY-MM-DD`, when its file holds one. */
  readonly publishedOn: string | null;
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
  readonly narrator?: string | undefined;
  readonly publishedOn?: string | undefined;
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
    narrator: record.narrator ?? null,
    publishedOn: record.publishedOn ?? null,
    blocks: JSON.parse(record.blocksJson) as Block[],
    words: record.words,
    readingMinutes: record.readingMinutes,
    revision: record.revision,
    modifiedAt: record.modifiedAt,
    preparation: record.preparationJson ? (JSON.parse(record.preparationJson) as Preparation) : null,
    catalogue: record.catalogueJson ? (JSON.parse(record.catalogueJson) as RootCatalogue) : null,
  };
}

/** What the line under a part's title is made of: the part, how long it reads now and its planned day, from the tree. */
export interface MetaFacts {
  readonly part: Pick<Part, 'status' | 'gender' | 'narrator' | 'publishedOn'>;
  readonly minutes: number;
  readonly planned: string | null;
  /** Its number as the work writes it, when that places it on its own («3.2»). */
  readonly number?: string | null;
}

/**
 * The line under the part's title, with the Mac's words: «Borrador · 10 min de lectura · Narra Nora · Prevista vie 12 dic».
 * A published part says the day it came out before how long it reads, and neither who narrates nor a planned day.
 */
export function metaLine(facts: MetaFacts): string {
  const { state, line } = metaParts(facts);
  return [state, line].filter(Boolean).join(es.titleBar.crumbSeparator);
}

/** The same line with the state apart, which the screen draws as a pill. */
export function metaParts({ part, minutes, planned, number }: MetaFacts): { state: string | null; line: string } {
  const state = part.status === 'none' ? null : badgeWord(part.status, { gender: part.gender });
  const reading = fill(es.listen.readingTime, { minutes: String(minutes) });
  const published = part.status === 'published';
  const day = published && part.publishedOn ? shortDay(part.publishedOn) : null;
  const narrates = !published && part.narrator ? fill(es.pointOfView.tells, { name: part.narrator }) : null;
  const due = !published && planned ? shortPlanned(planned) : null;
  const placed = number?.includes('.') ? number : null;
  return { state, line: [day, reading, placed, narrates, due].filter(Boolean).join(es.titleBar.crumbSeparator) };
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
