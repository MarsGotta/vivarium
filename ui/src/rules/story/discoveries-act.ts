// What the views of «Descubrimientos» decide when she presses or changes something, the same on the Mac, the iPhone and the
// iPad: what the panel opens on, what a change says once saved and which questions it answers.
import { discoveries as copy } from '../../copy/discoveries';
import { fill } from '../../copy/es';
import type { Discoveries, DiscoveryChange, DiscoveryLook, DocumentViewData, Stands } from '../../engine/bindings';
import { type Glance, READER, type Row, glances, groups } from './discoveries';
import { planned } from './discoveries-panel';
import { bands } from './discoveries-path';

/** What the panel shows: one person's moment, a secret's history, or the way to add one. */
export type Selection =
  | { readonly kind: 'moment'; readonly secret: string; readonly who: string; readonly fromHistory: boolean; readonly glance?: string }
  | { readonly kind: 'history'; readonly secret: string; readonly glance?: string }
  | { readonly kind: 'add' }
  | null;

/** The moment someone waits for with a secret, or else its history. */
export function about(read: Discoveries | undefined, secret: string, who: string, glance?: string): Selection {
  const found = read?.secrets.find((one) => one.id === secret);
  return found && planned(found, who) ? { kind: 'moment', secret, who, fromHistory: false, glance } : { kind: 'history', secret, glance };
}

export function ofRow(one: Row): Selection {
  const who = one.who[0] ?? READER;
  return one.pending ? { kind: 'moment', secret: one.secret, who, fromHistory: false } : { kind: 'history', secret: one.secret };
}

/** What the view opens on: the first thing on screen, what is to be looked at before the rest. */
export function opening(read: Discoveries, route: boolean): Selection {
  if (route) {
    const line = bands(read, null).open[0]?.lines[0];
    return line ? { kind: 'history', secret: line.secret } : null;
  }
  const glance: Glance | undefined = glances(read, null)[0];
  if (glance) return about(read, glance.secret, glance.who, glance.key);
  const first = groups(read, null).find((group) => group.id !== 'past')?.rows[0];
  return first ? ofRow(first) : null;
}

/** Changing the way of looking keeps what was chosen: a moment becomes its secret's history, and back. */
export function lookingAs(read: Discoveries | undefined, selection: Selection, path: boolean): Selection {
  if (!selection || selection.kind === 'add') return selection;
  if (path) return { kind: 'history', secret: selection.secret };
  const secret = read?.secrets.find((one) => one.id === selection.secret);
  const waits = secret?.claims.find((claim) => claim.planned && claim.planned.at === null) ?? secret?.claims.find((claim) => claim.planned);
  return waits ? { kind: 'moment', secret: selection.secret, who: waits.who, fromHistory: false } : selection;
}

/** The notice of a moment put in a part; `name` is how the view calls the person. */
export function placedSaid(who: string, know: Stands, name: string, part: string): string {
  const words = who === READER ? copy.readerToast : know === 'knows' ? copy.learnsToast : copy.suspectsToast;
  return fill(words, { name, part });
}

/** Taking a moment back to undecided answers what was asked about its part: it is not asked again. */
export function answeredBy(read: Discoveries, secret: string, change: DiscoveryChange): DiscoveryLook[] {
  if (change.kind !== 'place' || change.part !== null) return [];
  return read.looks.filter((look) => look.kind === 'published' && look.who === change.who && read.secrets[look.secret]?.id === secret);
}

/** What the work's outline says of each part, by branch. */
export function summariesOf(outline: DocumentViewData | null): ReadonlyMap<string, string> {
  const view = outline?.view.kind === 'outline' ? outline.view.outline : null;
  const units = view?.stations.flatMap((station) => station.units) ?? [];
  return new Map(units.map((unit) => [unit.id, unit.line.map((run) => run.text).join('')]));
}
