// Plain TypeScript, no framework: the day axis of the chronology (PropCronologia). Only the days the author's plans say are
// drawn; a part with no day is placed by its order between the dated parts around it, and counted.
import type { Timeline, TimelineEvent, TimelinePart, TimelineThread } from '../engine/bindings';

/** The days since 1970-01-01 of a `YYYY-MM-DD` day. */
export function dayNumber(day: string): number {
  const [year = 0, month = 1, date = 1] = day.split('-').map(Number);
  const y = month <= 2 ? year - 1 : year;
  const era = Math.floor(y / 400);
  const inEra = y - era * 400;
  const inYear = Math.floor((153 * ((month + 9) % 12) + 2) / 5) + date - 1;
  return era * 146_097 + inEra * 365 + Math.floor(inEra / 4) - Math.floor(inEra / 100) + inYear - 719_468;
}

const LONG = new Intl.DateTimeFormat('es', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' });
const LONG_NO_YEAR = new Intl.DateTimeFormat('es', { weekday: 'long', day: 'numeric', month: 'long', timeZone: 'UTC' });
const SHORT = new Intl.DateTimeFormat('es', { day: 'numeric', month: 'short', timeZone: 'UTC' });
const WEEKDAY = new Intl.DateTimeFormat('es', { weekday: 'long', timeZone: 'UTC' });

const at = (days: number): Date => new Date(days * 86_400_000);
/** «sábado 20 de noviembre de 2004», without the comma the formatter puts after the weekday. */
export const longDay = (days: number): string => LONG.format(at(days)).replace(',', '');
export const longDayNoYear = (days: number): string => LONG_NO_YEAR.format(at(days)).replace(',', '');
const shortDay = (days: number): string => SHORT.format(at(days)).replace('.', '');
/** «lunes 29 nov»: the weekday and the short day, as the marker of the open part says it. */
export const pillDay = (days: number): string => `${WEEKDAY.format(at(days))} ${shortDay(days)}`;

/** How long an episode with only a first day is drawn. */
const WEEK = 7;

export interface Band { readonly label: string; readonly left: number; readonly width: number; readonly draft: boolean }
export interface Dot { readonly id: string; readonly label: string; readonly left: number; readonly draft: boolean; readonly room?: number }
export interface Span { readonly id: string; readonly text: string; readonly left: number; readonly width: number; readonly open: boolean; readonly closed: boolean }
export interface Tick { readonly left: number; readonly label: string }

export interface DayLayout {
  readonly first: number;
  readonly last: number;
  readonly ticks: Tick[];
  readonly episodes: Band[];
  readonly parts: Dot[];
  readonly events: (Dot & { readonly root: string })[];
  readonly threads: Span[];
  readonly undatedParts: TimelinePart[];
  readonly undatedEvents: TimelineEvent[];
  readonly dated: boolean;
}

function range(view: Timeline): { first: number; last: number; ends: number[] } {
  const starts = view.episodes.map((episode) => dayNumber(episode.from));
  const ends = view.episodes.map((episode, index) => {
    if (episode.to) return dayNumber(episode.to);
    const next = starts.filter((day) => day > starts[index]).sort((a, b) => a - b)[0];
    return next ?? starts[index] + WEEK;
  });
  const days = [...starts, ...ends, ...view.events.flatMap((event) => (event.day ? [dayNumber(event.day)] : []))];
  return { first: Math.min(...days), last: Math.max(...days), ends };
}

/** Where a thread is planted, as the bar says it: the chapter's number («plantado en 2»), or the part's short name. */
function plantedName(part: TimelinePart | undefined, fallback: string | null): string | null {
  if (!part) return fallback;
  return /^\s*(\d+)/u.exec(part.groupLabel ?? '')?.[1] ?? partShort(part);
}

function threadText(thread: TimelineThread, parts: readonly TimelinePart[], words: { planted: string; closes: string; open: string }): string {
  const where = plantedName(thread.start === null ? undefined : parts[thread.start], thread.plantedIn);
  const planted = where ? words.planted.replace('{part}', where) : '';
  const closing = thread.end === null ? undefined : parts[thread.end];
  const end = closing ? partShort(closing) : undefined;
  if (thread.openEnded || end === undefined) return `${thread.root.name} · ${planted}${planted ? ', ' : ''}${words.open}`;
  return `${thread.root.name} · ${words.closes.replace('{part}', end)}`;
}

function threadSpan(thread: TimelineThread, parts: readonly TimelinePart[], left: ReadonlyMap<string, number>, words: { planted: string; closes: string; open: string }): Span[] {
  const at = (index: number | null): number | undefined => left.get(parts[index ?? -1]?.id ?? '');
  const from = at(thread.start);
  if (from === undefined) return [];
  const ended = thread.end !== null && !thread.openEnded;
  const to = (ended ? at(thread.end) : undefined) ?? 100;
  return [{ id: thread.root.id, text: threadText(thread, parts, words), left: from, width: Math.max(4, to - from), open: thread.openEnded, closed: ended }];
}

/** The parts without a day, each placed by its order between the dated parts told before and after it. */
function byOrder(all: readonly TimelinePart[], dated: ReadonlyMap<string, number>): Dot[] {
  const placed: Dot[] = [];
  let run: TimelinePart[] = [];
  let before = 0;
  const flush = (after: number): void => {
    run.forEach((part, index) => placed.push({ id: part.id, label: part.label, left: before + ((after - before) * (index + 1)) / (run.length + 1), draft: part.draft }));
    run = [];
  };
  for (const part of all) {
    const left = dated.get(part.id);
    if (left === undefined) {
      run.push(part);
      continue;
    }
    flush(left);
    before = left;
  }
  flush(100);
  return placed;
}

/** How much of the axis each part has before it would touch its neighbours, in %: crowded days draw narrower parts. */
function roomed(parts: Dot[]): void {
  const order = [...parts].sort((a, b) => a.left - b.left);
  order.forEach((dot, at) => {
    const gaps = [order[at - 1], order[at + 1]].filter((other): other is Dot => other !== undefined).map((other) => Math.abs(other.left - dot.left));
    const room = gaps.length ? Math.min(...gaps) : 100;
    parts[parts.indexOf(dot)] = { ...dot, room };
  });
}

/** What the axis spans, in words, and how many parts it places by order: «Del sábado 20 de noviembre de 2004 al lunes 3 de enero de 2005 · 2 partes sin fecha se colocan por orden». */
export function rangeText(layout: DayLayout, words: { range: string; loose: string; looseOne: string }): string {
  if (!layout.dated) return '';
  const text = words.range.replace('{from}', longDay(layout.first)).replace('{to}', longDay(layout.last));
  const loose = layout.undatedParts.length;
  if (!loose) return text;
  return `${text} · ${(loose === 1 ? words.looseOne : words.loose).replace('{count}', String(loose))}`;
}

/** A part as the marker and the telling name it: its chapter and its numeral, «8 · Anya (III)», or its own label. */
export function partName(part: Pick<TimelinePart, 'label' | 'groupLabel'>): string {
  const numeral = /\(([IVXLCDM]+|\d+)\)\s*$/u.exec(part.label);
  if (!part.groupLabel) return part.label;
  return numeral ? `${part.groupLabel} (${numeral[1]})` : `${part.groupLabel} · ${part.label}`;
}

/** The shortest name of a part on the telling's axis: its chapter's number and its numeral, «8 (III)». */
export function partShort(part: Pick<TimelinePart, 'label' | 'groupLabel'>): string {
  const numeral = /\(([IVXLCDM]+|\d+)\)\s*$/u.exec(part.label);
  const chapter = /^\s*(\d+)/u.exec(part.groupLabel ?? '');
  if (numeral && chapter) return `${chapter[1]} (${numeral[1]})`;
  return part.label.split(/\s+·\s+|\s+/u)[0] || part.label;
}

/** The room one part takes on the axis, in pixels: a 14 px pill and its gap, so every part can be counted. */
const PART_ROOM = 18;
/** The least room between two ticks, as a share of the axis. */
const TICK_ROOM = 7;

/** The days each dated part stands at: spread evenly over its episode's days, in the order they are told. */
function partDays(view: Timeline, ends: readonly number[]): { part: TimelinePart; day: number }[] {
  return view.episodes.flatMap((episode, index) => {
    const mine = view.parts.filter((part) => part.episode === index);
    const from = dayNumber(episode.from);
    return mine.map((part, order) => ({ part, day: from + ((order + 0.5) / mine.length) * Math.max(1, ends[index] - from) }));
  });
}

/**
 * Where a day stands on the axis, in %. The days keep their order, and each stretch between two episode edges gets its
 * share of the days or, when its parts need more, room for each of them (PART_ROOM pixels): a crowded week widens, an empty
 * one narrows, so that no part is ever thinner than its pill.
 */
function axisOf(view: Timeline, bounds: { first: number; last: number; ends: readonly number[] }, days: readonly number[], width: number): (day: number) => number {
  const { first, last, ends } = bounds;
  const span = Math.max(1, last - first);
  const edges = [...new Set([first, last, ...view.episodes.map((episode) => dayNumber(episode.from)), ...ends])].sort((a, b) => a - b);
  const lengths = edges.slice(0, -1).map((from, at) => {
    const to = edges[at + 1];
    const count = days.filter((day) => day >= from && (day < to || (at === edges.length - 2 && day <= to))).length;
    return Math.max((to - from) / span, width > 0 ? (count * PART_ROOM) / width : 0);
  });
  const total = lengths.reduce((sum, length) => sum + length, 0) || 1;
  const starts = lengths.map((_, at) => lengths.slice(0, at).reduce((sum, length) => sum + length, 0));
  return (day: number): number => {
    const at = Math.max(0, Math.min(lengths.length - 1, edges.findIndex((edge, index) => day >= edge && day <= (edges[index + 1] ?? edge)) ));
    const [from, to] = [edges[at], edges[at + 1] ?? edges[at]];
    const into = to > from ? (day - from) / (to - from) : 0;
    return ((starts[at] + into * lengths[at]) / total) * 100;
  };
}

/** Ticks every few days, never crowding one another, and one on the axis's last day. */
function ticksOf(first: number, last: number, place: (day: number) => number): Tick[] {
  const step = Math.max(1, Math.ceil((last - first) / 6));
  const days = Array.from({ length: Math.floor((last - first) / step) + 1 }, (_, index) => first + index * step);
  const ticks: Tick[] = [];
  for (const day of [...days.filter((day) => day !== last), last]) {
    const tick = { left: place(day), label: shortDay(day) };
    // The last day always has its tick; a tick it would crowd gives way to it.
    if (day === last && ticks.length && tick.left - ticks[ticks.length - 1].left < TICK_ROOM) ticks.pop();
    if (day === last || !ticks.length || tick.left - ticks[ticks.length - 1].left >= TICK_ROOM) ticks.push(tick);
  }
  return ticks;
}

/** `width` is how wide the axis is drawn, in pixels; with it, crowded days are widened so each part keeps its pill. */
export function dayLayout(view: Timeline, words: { planted: string; closes: string; open: string }, width = 0): DayLayout {
  const empty: DayLayout = { first: 0, last: 0, ticks: [], episodes: [], parts: [], events: [], threads: [], undatedParts: view.parts.slice(), undatedEvents: view.events.filter((event) => !event.day), dated: false };
  if (!view.episodes.length && !view.events.some((event) => event.day)) return empty;
  const { first, last, ends } = range(view);
  const placedDays = partDays(view, ends);
  const pct = axisOf(view, { first, last, ends }, placedDays.map(({ day }) => day), width);
  const episodes = view.episodes.map((episode, index) => {
    const from = dayNumber(episode.from);
    return { label: episode.label, left: pct(from), width: Math.max(1.5, pct(ends[index]) - pct(from)), draft: view.parts.filter((part) => part.episode === index).every((part) => part.draft) };
  });
  const parts: Dot[] = placedDays.map(({ part, day }) => ({ id: part.id, label: part.label, left: pct(day), draft: part.draft }));
  parts.push(...byOrder(view.parts, new Map(parts.map((dot) => [dot.id, dot.left]))));
  roomed(parts);
  const left = new Map(parts.map((dot) => [dot.id, dot.left]));
  const threads = view.threads.flatMap((thread) => threadSpan(thread, view.parts, left, words));
  const events = view.events.flatMap((event) => (event.day ? [{ id: event.root.id, root: event.root.id, label: event.root.name, left: pct(dayNumber(event.day)), draft: false }] : []));
  return {
    first, last, ticks: ticksOf(first, last, pct), episodes, parts, events, threads, dated: true,
    undatedParts: view.parts.filter((part) => part.episode === null),
    undatedEvents: view.events.filter((event) => !event.day),
  };
}

/** Where the open part stands on the axis, and the words of its pill: «8 · Anya (III) · lunes 29 nov». */
export function partMarker(layout: DayLayout, view: Timeline, current: string | null): { readonly left: number; readonly text: string } | null {
  const dot = layout.parts.find((part) => part.id === current);
  const part = view.parts.find((item) => item.id === current);
  const episode = part?.episode == null ? undefined : view.episodes[part.episode];
  return dot && part && episode ? { left: dot.left, text: `${partName(part)} · ${pillDay(dayNumber(episode.from))}` } : null;
}

/** The open thread the telling has left longest without naming it: the one the «Hilos abiertos» card speaks of. */
export function mostAway(view: Timeline): TimelineThread | null {
  const open = view.threads.filter((thread) => thread.openEnded && (thread.away ?? 0) > 0);
  return open.reduce<TimelineThread | null>((most, thread) => ((thread.away ?? 0) > (most?.away ?? 0) ? thread : most), null);
}

/** «Domingo 28 de noviembre»: the long day without its year, as a card opens with it. */
export function cardDay(day: string): string {
  const text = longDayNoYear(dayNumber(day));
  return text.charAt(0).toLocaleUpperCase('es') + text.slice(1);
}

/** The part told just before, and its day when the plans give it another one: what «Este día» says comes before. */
export function partBefore(view: Timeline, current: string): { readonly name: string; readonly day: string | null } | null {
  const at = view.parts.findIndex((part) => part.id === current);
  const before = at > 0 ? view.parts[at - 1] : undefined;
  if (!before) return null;
  const dayOf = (part: TimelinePart): string | null => (part.episode === null ? null : view.episodes[part.episode]?.from ?? null);
  const [mine, theirs] = [dayOf(view.parts[at]), dayOf(before)];
  return { name: partShort(before), day: theirs && theirs !== mine ? pillDay(dayNumber(theirs)) : null };
}

/**
 * An episode band's words: its whole label when it fits in the band, or when its number and a few letters do (the band
 * cuts it with «…»), else only its number (the board's «2»), the whole label staying in its title. `room` is the band's
 * width in pixels.
 */
export function bandLabel(label: string, room: number): string {
  const fits = (text: string): boolean => 19 + text.length * 6.2 <= room;
  const number = /^\s*(\d+)/u.exec(label)?.[1];
  // The name stays while its number and a few letters fit: the band cuts the rest with «…» (fix pass T13).
  if (!number || fits(label) || fits(`${label.slice(0, number.length + 6)}…`)) return label;
  return number;
}
