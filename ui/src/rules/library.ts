// Plain TypeScript, no framework: what the library lists of its works.
import { agree, es, fill } from '../copy/es';
import type { PlannedDelivery, TreeTurn, WorkSummary } from '../engine/bindings';
import { isIsoDate } from './planned';

/** One planned delivery of a branch, with the tree it belongs to. */
export interface Upcoming {
  readonly workId: string;
  readonly workTitle: string;
  readonly branchId: string;
  readonly label: string;
  readonly date: string;
  /** The state the part is in, worded for the row when it is more than a draft. */
  readonly state: string | null;
}

/**
 * Every planned delivery across the trees, earliest first. A day that has passed stays where its
 * date puts it and is listed exactly as the others: nothing here knows what day it is.
 */
export function upcomingDeliveries(works: readonly WorkSummary[]): Upcoming[] {
  return works
    .filter((work) => !work.missing)
    .flatMap((work) => work.deliveries.map((delivery) => ({
      workId: work.id,
      workTitle: work.title,
      branchId: delivery.branchId,
      label: delivery.label,
      date: delivery.date,
      state: deliveryState(delivery),
    })))
    .sort((a, b) => a.date.localeCompare(b.date) || a.workTitle.localeCompare(b.workTitle, 'es') || a.branchId.localeCompare(b.branchId));
}

function deliveryState(delivery: PlannedDelivery): string | null {
  if (delivery.status === 'approved') return agree(es.state.approved, delivery.gender);
  if (delivery.status === 'scheduled') return agree(es.state.scheduled, delivery.gender);
  return null;
}

/** The name of the folder a path ends in: «lia-montero» for `/Users/lia/Documentos/lia-montero`. */
export function folderName(path: string): string {
  return path.split('/').filter(Boolean).pop() ?? path;
}

/** "vie 12 dic": a planned day as the list of deliveries writes it, whatever the computer's time zone. */
export function deliveryDay(date: string): string {
  if (!isIsoDate(date)) return es.planned.none;
  const day = new Date(`${date}T00:00:00Z`);
  return fill(es.library.upcomingDay, {
    weekday: es.when.shortWeekdays[day.getUTCDay()] ?? '',
    day: String(day.getUTCDate()),
    month: es.versions.shortMonths[day.getUTCMonth()] ?? '',
  });
}

/**
 * The line above the reply of a turn that changed the seed or proposed roots: «Semilla actualizada · 2 raíces
 * propuestas». A turn that changed nothing has no line.
 */
export function turnActivity(turn: Pick<TreeTurn, 'changed' | 'rootsProposed'>): string | null {
  const copy = es.newTree.activity;
  const parts: string[] = [];
  if (turn.changed.length > 0) parts.push(copy.seed);
  if (turn.rootsProposed > 0) {
    parts.push(fill(turn.rootsProposed === 1 ? copy.roots.one : copy.roots.many, { count: String(turn.rootsProposed) }));
  }
  return parts.length > 0 ? parts.join(' · ') : null;
}
