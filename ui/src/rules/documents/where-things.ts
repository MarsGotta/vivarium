// Plain TypeScript, no framework: what «Dónde estamos» tells of a thing the author points at or presses, a day of its calendar or
// something pending (ComoSeUsa): what it is, what it says, where it is and what «Abrir» opens.
import { discoveries } from '../../copy/discoveries';
import { es, fill } from '../../copy/es';
import type { PendingDecisions, StripDay, StripPart, WhereDay, WhereWeAreView } from '../../engine/bindings';
import type { EarlyName } from '../story/discoveries';
import { type WorkPlaces, placeName } from '../notebook/notebook';
import { partName } from '../notebook/notebook-lines';
import { decisionLine, headingDay, listed, practiceWords, threadLine } from './where-we-are';

const copy = es.whereView;

/** Where «Abrir» goes: a part, a root, the decisions of the Cuaderno or the practice guide. */
export type WherePlace = { readonly kind: 'part' | 'root'; readonly id: string } | { readonly kind: 'decisions' | 'practice' };

export interface WhereThing {
  /** Which one it is while the view is read again: the day's date, or the kind of what is pending. */
  readonly key: string;
  readonly title: string;
  readonly line: string;
  readonly where: string;
  /** The author's own sentences it is about. */
  readonly quotes: readonly string[];
  readonly ways: readonly { readonly label: string; readonly to: WherePlace }[];
}

/** Something pending, as its row draws it. */
export interface PendingThing extends WhereThing {
  readonly icon: string;
  readonly count: number | null;
}

function told(parts: readonly StripPart[], words: { readonly one: string; readonly many: string }): string {
  if (parts.length === 0) return '';
  return fill(parts.length === 1 ? words.one : words.many, { parts: listed(parts.map((part) => part.name)) });
}

/** «Salieron 8 (I) y 8 (II).», «Toca 8 (III).»: what came out on a day of the calendar and what is planned for it. */
export function dayLine({ day, parts }: StripDay): string {
  const passed = day.daysAgo > 0;
  const out = told(parts.filter((part) => part.published), copy.dayOut);
  const due = told(parts.filter((part) => !part.published), passed ? copy.dayPassed : copy.dayPlanned);
  return [out, due].filter(Boolean).join(' ') || (passed ? copy.dayNothing : copy.dayFree);
}

/** A day of the calendar, with a way to each part of it. */
export function dayThing(day: StripDay): WhereThing {
  const one = day.parts.length === 1;
  return {
    key: day.day.date,
    title: headingDay(day.day),
    line: dayLine(day),
    where: copy.calendar,
    quotes: [],
    ways: day.parts.map((part) => ({ label: one ? copy.open : fill(copy.openNamed, { name: part.name }), to: { kind: 'part', id: part.branchId } })),
  };
}

function decisionsThing(pending: PendingDecisions, work: WorkPlaces, today: WhereDay): PendingThing {
  return {
    key: 'decisions',
    icon: 'flag',
    count: pending.count,
    title: copy.decisions,
    line: decisionLine(pending, placeName(pending.place, work), today),
    where: copy.decisionsAt,
    quotes: pending.place.hits.map((hit) => hit.quote),
    ways: [{ label: copy.open, to: { kind: 'decisions' } }],
  };
}

function earlyThing(first: EarlyName, count: number, work: WorkPlaces): PendingThing {
  const part = work.nodes.find((node) => node.id === first.part);
  return {
    key: 'early',
    icon: 'lightbulb',
    count,
    title: discoveries.early,
    line: first.whole,
    where: part ? partName(part, work.nodes) : '',
    quotes: [],
    ways: [{ label: copy.open, to: { kind: 'part', id: first.part } }],
  };
}

/** What is pending, in the order DocDonde draws it; what has nothing to say is left out. */
export function pendingThings(view: WhereWeAreView, early: readonly EarlyName[], work: WorkPlaces): PendingThing[] {
  const { decisions, threads, practice } = view.pending;
  const things: PendingThing[] = [];
  if (decisions) things.push(decisionsThing(decisions, work, view.today));
  if (early[0]) things.push(earlyThing(early[0], early.length, work));
  if (threads) {
    const ways = [{ label: copy.open, to: { kind: 'root', id: threads.rootId } }] as const;
    things.push({ key: 'threads', icon: 'git-branch', count: threads.count, title: copy.threads, line: threadLine(threads), where: copy.threadsAt, quotes: [], ways });
  }
  if (practice) {
    const ways = [{ label: copy.open, to: { kind: 'practice' } }] as const;
    things.push({ key: 'practice', icon: 'target', count: null, title: copy.practice, line: practiceWords(practice, view.todayPart), where: copy.practiceAt, quotes: [], ways });
  }
  return things;
}
