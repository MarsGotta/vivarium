// Plain TypeScript, no framework: what Revisiones (P16) says of each revision and how it filters them, on both apps.
import { es, fill } from '../../copy/es';
import type { BranchNode, NotebookEntry } from '../../engine/bindings';
import { shortDay } from '../dates';
import { wholeLine } from './entries';

export type RevisionFilter = 'all' | 'published' | 'noReason';

/** One revision as its row says it. */
export interface Revision {
  readonly entry: NotebookEntry;
  /** «13 dic · publicada». */
  readonly meta: string;
  readonly published: boolean;
  readonly reason: string;
}

/** Where the part a revision is about stands, as its row says it: «publicada», «borrador». */
function stateWord(node: BranchNode): string {
  const at = node.status === 'published' ? 'published' : node.status === 'approved' || node.status === 'scheduled' ? 'approved' : 'draft';
  return es.calendar.states[at][node.level.gender ?? 'feminine'].toLocaleLowerCase('es');
}

/** A revision's row, `node` being the part it is about, when the work still has it. */
export function revisionOf(entry: NotebookEntry, node: BranchNode | undefined): Revision {
  return {
    entry,
    meta: [entry.date ? shortDay(entry.date) : null, node ? stateWord(node) : null].filter(Boolean).join(' · '),
    published: node?.firm === true,
    reason: wholeLine(entry),
  };
}

export function passesRevision({ published, reason }: Pick<Revision, 'published' | 'reason'>, filter: RevisionFilter): boolean {
  return filter === 'all' || (filter === 'published' ? published : reason === '');
}

/** The filters over the list, each with how many it lets through. A work that comes out together says «aprobadas». */
export function revisionFilters(rows: readonly Revision[], installments: boolean): readonly { readonly filter: RevisionFilter; readonly label: string }[] {
  const words = es.notebook.pages;
  const labels = { all: words.all, published: installments ? words.published : words.approved, noReason: words.noReason };
  return (['all', 'published', 'noReason'] as const).map((filter) => ({ filter, label: fill(labels[filter], { count: String(rows.filter((row) => passesRevision(row, filter)).length) }) }));
}
