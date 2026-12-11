// Plain TypeScript, no framework: what the screens of bringing in a folder say.
import { agree, es, fill } from '../copy/es';
import type { MigrationGroup, MigrationItem, PlaceLevel } from '../engine/bindings';
import { dayWords } from './phrases';

const COPY = es.bringIn;

/** "1 archivo", "14 archivos". */
export function fileCount(count: number): string {
  return fill(count === 1 ? COPY.files.one : COPY.files.many, { count: String(count) });
}

/** "hoy, 15:02": when the conversion started, as the author's clock says it. */
export function startedWords(at: string | null, now: number): string | null {
  const moment = at === null ? Number.NaN : Date.parse(at) / 1000;
  if (Number.isNaN(moment)) return null;
  const when = new Date(moment * 1000);
  const time = `${when.getHours()}:${String(when.getMinutes()).padStart(2, '0')}`;
  const day = dayWords(moment, now);
  return fill(COPY.when, { day: day.charAt(0).toUpperCase() + day.slice(1), time });
}

/** "capítulo 5, parte (II)": where a draft fact comes from. */
export function placeWords(place: readonly PlaceLevel[]): string {
  return place.map((level) => `${level.noun} ${level.number}`).join(', ');
}

/** The note under a group of items that stay as drafts. */
export function draftNotes(group: MigrationGroup): { id: string; text: string }[] {
  return group.items.flatMap((item) => {
    const origin = item.draftFrom;
    if (!origin || origin.place.length === 0) return [];
    const quote = item.fields.find((field) => field.kind === 'fromBible')?.value ?? item.name;
    const from = agree(COPY.from, origin.place[0]?.gender ?? 'feminine');
    return [{ id: item.id, text: fill(COPY.draftBody, { quote, from, place: placeWords(origin.place) }) }];
  });
}

/** Whether the author may correct the label of an item as well as its name. */
export function hasLabel(item: MigrationItem): boolean {
  return item.fields.some((field) => field.kind === 'label');
}

/** The group the author decided last or, failing that, the first they have not decided. */
export function firstPending(groups: readonly MigrationGroup[]): number {
  const at = groups.findIndex((group) => group.decision === 'pending');
  return at === -1 ? 0 : at;
}
