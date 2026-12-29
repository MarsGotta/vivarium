// What «Descubrimientos» (P22) reads on the phone and the iPad. What it says and decides is the Mac's (`ui/src/rules` and
// `ui/src/copy`); here is only the read itself, and the words a finger needs where the Mac has a pointer.
import type { Discoveries, DiscoveryReceipt, DocumentViewData, NotebookEntry, WhoKnows, WorkViews } from '@engine/bindings';
import { summariesOf } from '@ui/rules/discoveries-act';

/** The calls of the bridge these screens make. */
export interface DiscoveryReads {
  discoveries(work: string): string;
  whoKnows(work: string, through: string | undefined, drafts: boolean): string;
  documentView(work: string, document: string, today: string): string;
  workViews(work: string): string;
}

export interface DiscoveryPage {
  readonly read: Discoveries;
  /** What can be found out: the roots that keep who knows them, and the secrets nobody has been put in yet. */
  readonly secrets: readonly { id: string; name: string }[];
  /** Everybody the work has who can know something, named by a root or not yet. */
  readonly people: readonly { id: string; name: string }[];
  /** The old notes about who knows what, which are still read. */
  readonly notes: readonly NotebookEntry[];
  /** What the work's outline says of each part. */
  readonly summaries: ReadonlyMap<string, string>;
  /** Whether she last looked at it as «Recorrido». */
  readonly route: boolean;
}

function attempt<T>(read: () => T): T | null {
  try {
    return read();
  } catch {
    return null;
  }
}

export function readDiscoveries(space: DiscoveryReads, work: string, today: string): DiscoveryPage | null {
  const read = attempt(() => JSON.parse(space.discoveries(work)) as Discoveries);
  if (!read) return null;
  const table = attempt(() => JSON.parse(space.whoKnows(work, undefined, true)) as WhoKnows);
  const outline = attempt(() => JSON.parse(space.documentView(work, 'outline.md', today)) as DocumentViewData);
  const views = attempt(() => JSON.parse(space.workViews(work)) as WorkViews);
  const secrets = new Map((table?.secrets ?? []).map((one) => [one.id, one.name]));
  for (const one of read.secrets) secrets.set(one.id, one.name);
  return { read, secrets: [...secrets].map(([id, name]) => ({ id, name })), people: table?.people ?? [], notes: table?.notes ?? [], summaries: summariesOf(outline), route: views?.route ?? false };
}

export type Receipt = DiscoveryReceipt;
