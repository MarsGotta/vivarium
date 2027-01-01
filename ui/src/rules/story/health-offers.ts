// Plain TypeScript, no framework: what each finding of Salud offers, the same in the status bar's popover and in Ajustes. One list,
// so that a button is named, and leads or puts right, in one place only.
import { es, fill } from '../../copy/es';
import type { ArchivedRoots, HealthFinding, PlaceKind } from '../../engine/bindings';
import type { HealthItem } from './health';

/** What puts a finding right. */
export type Remedy =
  | { readonly kind: 'recover'; readonly path: string }
  | { readonly kind: 'rebuild' }
  | { readonly kind: 'keepRoot'; readonly alias: string; readonly rootId: string }
  | { readonly kind: 'keepAlias'; readonly alias: string }
  | { readonly kind: 'dropAlias'; readonly alias: string }
  | { readonly kind: 'takeBack'; readonly id: string; readonly place: PlaceKind }
  | { readonly kind: 'reveal'; readonly id: string; readonly place: PlaceKind }
  | { readonly kind: 'download' };

/** Where a button leads; each window goes there its own way. */
export type Way = { readonly kind: 'show'; readonly place: PlaceKind; readonly id: string } | { readonly kind: 'connect' };

export interface Choice {
  readonly label: string;
  readonly remedy: Remedy;
}

/** The button of a problem: it puts it right, leads somewhere, or opens under its row what she chooses from. */
export type Offer =
  | { readonly label: string; readonly remedy: Remedy }
  | { readonly label: string; readonly way: Way }
  | { readonly label: string; readonly choices: readonly Choice[] }
  | { readonly label: string; readonly repair: { readonly rootId: string; readonly target: string } }
  | { readonly label: string; readonly archived: ArchivedRoots };

const copy = es.health;

type Finding<K extends HealthFinding['kind']> = Extract<HealthFinding, { kind: K }>;

const show = (place: PlaceKind, id: string): Way => ({ kind: 'show', place, id });

/** The kinds that offer nothing are not listed. */
const OFFERS: { readonly [K in HealthFinding['kind']]?: (finding: Finding<K>, item: HealthItem) => Offer } = {
  // A broken link the author can edit is repaired where it is said; one she cannot (a table, a heading) only opens its root.
  brokenLink: (finding, item) => {
    const target = item.repairable?.[0];
    return target ? { label: copy.repair, repair: { rootId: finding.rootId, target } } : { label: copy.open, way: show('root', finding.rootId) };
  },
  repeatedAlias: (finding) => ({
    label: copy.choose,
    choices: finding.rootIds.map((rootId, at) => ({
      label: fill(copy.rows.aliasKeep, { root: finding.roots[at] ?? rootId }),
      remedy: { kind: 'keepRoot', alias: finding.alias, rootId },
    })),
  }),
  aliasInName: ({ alias, root }) => ({
    label: copy.choose,
    choices: [
      { label: fill(copy.rows.aliasKeepHere, { root }), remedy: { kind: 'keepAlias', alias } },
      { label: fill(copy.rows.aliasDrop, { root }), remedy: { kind: 'dropAlias', alias } },
    ],
  }),
  unreadable: ({ id, place }) => ({
    label: copy.choose,
    choices: [
      { label: es.outsideFiles.reveal, remedy: { kind: 'reveal', id, place } },
      { label: es.outsideFiles.useGood, remedy: { kind: 'takeBack', id, place } },
    ],
  }),
  archivedRoots: (finding) => ({ label: copy.show, archived: finding.archived }),
  missingCover: (finding) => ({ label: copy.open, way: show('branch', finding.branchId) }),
  // Data left in the old format is only seen on its root.
  oldKeys: (finding) => ({ label: copy.open, way: show('root', finding.rootId) }),
  linksNowhere: ({ opens, place, id }) => (opens ? { label: copy.open, way: show(place, id) } : { label: copy.reveal, remedy: { kind: 'reveal', place, id } }),
  missingFile: (finding) => ({ label: copy.recover, remedy: { kind: 'recover', path: finding.path } }),
  indexStale: () => ({ label: copy.rebuild, remedy: { kind: 'rebuild' } }),
  connectionDown: () => ({ label: copy.reconnect, way: { kind: 'connect' } }),
  dictationModelPartial: () => ({ label: copy.download, remedy: { kind: 'download' } }),
};

/** The button of an item, or null when it has none. A group's button only unfolds it, which each window does itself. */
export function offerOf(item: HealthItem): Offer | null {
  if (item.members) return null;
  const offer = OFFERS[item.finding.kind] as ((finding: HealthFinding, item: HealthItem) => Offer) | undefined;
  return offer?.(item.finding, item) ?? null;
}
