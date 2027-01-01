// Plain TypeScript, no framework: what Entregas says about the parts and their days. The phone can say the same.
import { es, fill } from '../../copy/es';
import type { Delivery, DeliveryMove, Gender } from '../../engine/bindings';
import { isIsoDate } from '../dates';
import { countWord } from '../phrases';

/** Where a part stands, as the author reads it: a part with its day is an approved part, not a state of its own. */
export type Standing = 'published' | 'approved' | 'draft' | 'unwritten';

export function standing(part: Delivery): Standing {
  if (part.status === 'published') return 'published';
  if (part.status !== 'draft') return 'approved';
  return part.written ? 'draft' : 'unwritten';
}

export function standingWord(part: Delivery, gender: Gender): string {
  return es.calendar.states[standing(part)][gender];
}

/** How an entry is filled: what is out, what is approved, and what only has its day. */
export function fillOf(part: Delivery): 'pub' | 'apr' | 'prev' {
  const at = standing(part);
  return at === 'published' ? 'pub' : at === 'approved' ? 'apr' : 'prev';
}

/** The day a part stands on, when it has a real one. */
export function dayOfPart(part: Delivery): string | null {
  return part.date !== null && isIsoDate(part.date) ? part.date : null;
}

export function partsOn(parts: readonly Delivery[], day: string): Delivery[] {
  return parts.filter((part) => dayOfPart(part) === day);
}

/** The parts that wait for a day: every one not yet out and with none. */
export function undatedParts(parts: readonly Delivery[]): Delivery[] {
  return parts.filter((part) => part.status !== 'published' && dayOfPart(part) === null);
}

/** The parts in the order of their days, those with none last and each in the order it is published. */
export function byDay(parts: readonly Delivery[]): Delivery[] {
  return [...parts].sort((a, b) => (dayOfPart(a) ?? '9999').localeCompare(dayOfPart(b) ?? '9999'));
}

function moment(day: string): Date {
  return new Date(`${day}T00:00:00Z`);
}

export function addDays(day: string, days: number): string {
  const at = moment(day);
  at.setUTCDate(at.getUTCDate() + days);
  return at.toISOString().slice(0, 10);
}

export function daysBetween(from: string, to: string): number {
  return Math.round((moment(to).getTime() - moment(from).getTime()) / 86_400_000);
}

export function weekdayOf(day: string): string {
  return es.when.weekdays[moment(day).getUTCDay()] ?? '';
}

function monthName(day: string): string {
  return es.when.months[moment(day).getUTCMonth()] ?? '';
}

/** «Martes 15 de diciembre». */
export function dayTitle(day: string): string {
  const words = `${weekdayOf(day)} ${moment(day).getUTCDate()} de ${monthName(day)}`;
  return words.charAt(0).toLocaleUpperCase('es') + words.slice(1);
}

/** «el martes 15» while it is this month's, «el martes 5 de enero» otherwise, without the article. */
export function dayNear(day: string, today: string): string {
  const near = `${weekdayOf(day)} ${moment(day).getUTCDate()}`;
  return day.slice(0, 7) === today.slice(0, 7) ? near : `${near} de ${monthName(day)}`;
}

/** «vie 18 dic», as the list writes a day. */
export function dayShort(day: string): string {
  return `${weekdayOf(day).slice(0, 3)} ${moment(day).getUTCDate()} ${monthName(day).slice(0, 3)}`;
}

/** The words a part takes from its kit. */
export interface Kind {
  readonly noun: string;
  readonly plural: string;
  readonly gender: Gender;
}

/** What the calendar is for, what is out this month and what comes next. */
export function sentence(parts: readonly Delivery[], today: string, kind: Kind): string {
  const copy = es.calendar;
  const out = parts.filter((part) => part.status === 'published' && dayOfPart(part)?.slice(0, 7) === today.slice(0, 7)).length;
  const published = copy.legendPublished[kind.gender];
  const first = out === 0 ? '' : out === 1
    ? fill(copy.outOne, { noun: kind.noun, published })
    : fill(copy.outMany, { count: String(out), plural: kind.plural, published: `${published}s` });
  const next = byDay(parts).find((part) => part.status !== 'published' && (dayOfPart(part) ?? '') >= today);
  const day = next && dayOfPart(next);
  const then = next && day
    ? fill(kind.gender === 'feminine' ? copy.next : copy.nextMasculine, { name: next.short, day: dayNear(day, today) })
    : copy.nothing;
  return [fill(copy.intro, { noun: kind.noun }), first, then].filter(Boolean).join(' ');
}

/**
 * The parts published after `part` that its new day would leave before it: the ones to ask about. None when the order of
 * publication stays as it was, or when the part had no day yet.
 */
export function overtaken(parts: readonly Delivery[], part: Delivery, to: string): Delivery[] {
  const from = dayOfPart(part);
  if (!from) return [];
  const behind = parts.slice(parts.findIndex((other) => other.branchId === part.branchId) + 1)
    .filter((other) => other.status !== 'published' && (dayOfPart(other) ?? '') >= from);
  return behind.some((other) => (dayOfPart(other) ?? '') < to) ? behind : [];
}

/** The moves that take `part` to `to`, with the ones behind it keeping the same days between them. */
export function together(part: Delivery, behind: readonly Delivery[], to: string): DeliveryMove[] {
  const shift = daysBetween(dayOfPart(part) ?? to, to);
  return [moveTo(part.branchId, to), ...behind.map((other) => moveTo(other.branchId, addDays(dayOfPart(other) ?? to, shift)))];
}

export function moveTo(branchId: string, day: string | null): DeliveryMove {
  return { branchId, change: { kind: 'day', day } };
}

function plain(text: string): string {
  return text.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase().trim();
}

/** Towards which days what she writes is read: those to come, or those that went by. */
type Way = 1 | -1;

/**
 * The days the author may mean by what she writes, the nearest first: a weekday («viernes»), a day of the month («22»), «hoy» or
 * «mañana», and none before today. For a day that went by, «ayer» and none after today.
 */
export function daysWritten(text: string, today: string, way: Way = 1): string[] {
  const said = plain(text);
  if (said === '') return [];
  if ('hoy'.startsWith(said)) return [today];
  if (way > 0 ? 'manana'.startsWith(said) && said.length > 2 : 'ayer'.startsWith(said)) return [addDays(today, way)];
  if (/^\d{1,2}$/.test(said)) return dayNumber(Number(said), today, way);
  const wanted = es.when.weekdays.findIndex((name) => plain(name).startsWith(said));
  if (wanted < 0) return [];
  const first = addDays(today, way * ((way * (wanted - moment(today).getUTCDay()) + 7) % 7));
  return [first, addDays(first, 7 * way)];
}

function dayNumber(day: number, today: string, way: Way): string[] {
  const [year, month] = today.split('-').map(Number) as [number, number];
  for (let months = 0; months < 3; months += 1) {
    const at = new Date(Date.UTC(year, month - 1 + way * months, day));
    const found = at.toISOString().slice(0, 10);
    if (at.getUTCDate() === day && way * daysBetween(today, found) >= 0) return [found];
  }
  return [];
}

function listed(words: readonly string[]): string {
  const last = words.at(-1) ?? '';
  return words.length < 2 ? last : `${words.slice(0, -1).join(', ')} y ${last}`;
}

/** The days some parts stand on, each said once: «el 19 y el 20», and «el 5 de enero» when it is of another month. */
function daysOf(parts: readonly Delivery[], today: string): string {
  const days = [...new Set(parts.flatMap((part) => dayOfPart(part) ?? []))].sort();
  return listed(days.map((day) => `el ${moment(day).getUTCDate()}${day.slice(0, 7) === today.slice(0, 7) ? '' : ` de ${monthName(day)}`}`));
}

/** A new day that would change the order of publication: the part that moves, its day and the ones behind it. */
export interface OrderQuestion {
  readonly part: Delivery;
  readonly to: string;
  readonly behind: readonly Delivery[];
}

/** What the question about the order says: the part that moves, the ones behind it and the two answers. */
export interface OrderWords {
  readonly title: string;
  readonly behind: string;
  readonly only: string;
  readonly onlyBody: string;
  readonly all: string;
  readonly allBody: string;
}

export function orderWords({ part, to, behind }: OrderQuestion, today: string, gender: Gender): OrderWords {
  const copy = es.calendar;
  const one = behind.length === 1;
  return {
    title: fill(copy.passes, { name: part.short, day: dayNear(to, today) }),
    behind: fill(one ? copy.behindOne : copy.behindMany, { names: listed(behind.map((other) => other.short)) }),
    only: copy.only[gender],
    onlyBody: fill((one ? copy.onlyBodyOne : copy.onlyBodyMany)[gender], { days: daysOf(behind, today) }),
    all: fill(copy.all[gender], { count: countWord(behind.length + 1) }),
    allBody: copy.allBody[gender],
  };
}
