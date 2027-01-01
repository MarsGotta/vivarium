// What the writing screen shows around the text, from what the engine says of the part: the state, how long it reads, who
// narrates, the planned day and the Preparar line. The rules are the desktop's (`ui/src/rules/documents/preparation.ts`), shared as they are; the words are the desktop's.
import '../../platform/segmenter';
import { es, fill } from '@ui/copy/es';
import type { BranchNode, Preparation, RootCatalogue } from '@engine/bindings';
import { badgeWord } from '@ui/rules/phrases';
import { shortPlanned } from '@ui/rules/publishing/planned';
import { shortDay } from '@ui/rules/dates';
import { partNames, preparationLine } from '@ui/rules/documents/preparation';

import type { Block } from '../../platform/blocks';
import type { Part, PartStatus, SaveState } from '../../space/part';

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
  readonly verse: boolean;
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
    verse: record.verse,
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

export function saveStateWord(state: SaveState): string {
  return state === 'saved' ? es.statusBar.saved : es.statusBar.unsaved;
}

/** The Preparar card is for a part still being written: an approved, scheduled or published part shows none. */
export function preparable(status: PartStatus): boolean {
  return status === 'draft' || status === 'none';
}

/**
 * The folded Preparar line, the desktop's (`preparationLine`). Null when the engine has no context for the part or the part is
 * no longer being written. `plans` is whether the kit of the work keeps plans.
 */
export function prepareLine(part: Part, nodes: readonly BranchNode[], plans: boolean): string | null {
  const context = part.preparation;
  if (!context || !preparable(part.status)) return null;
  return preparationLine(context, { names: partNames(nodes, part.id), catalogue: part.catalogue ?? undefined, plans });
}
