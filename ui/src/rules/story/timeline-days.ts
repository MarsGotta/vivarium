// Plain TypeScript, no framework: the day axis of the chronology (Cronologia). Only the days the author's plans say are
// drawn; a part with no day is placed by its order between the dated parts around it, and counted.
import type { Timeline, TimelineEvent, TimelinePart, TimelineThread } from '../../engine/bindings';
import { dayNumber, longDayNoYear } from '../dates';

const LONG = new Intl.DateTimeFormat('es', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' });
const SHORT = new Intl.DateTimeFormat('es', { day: 'numeric', month: 'short', timeZone: 'UTC' });
const WEEKDAY = new Intl.DateTimeFormat('es', { weekday: 'long', timeZone: 'UTC' });

const at = (days: number): Date => new Date(days * 86_400_000);
/** «sábado 3 de octubre de 1998», without the comma the formatter puts after the weekday. */
export const longDay = (days: number): string => LONG.format(at(days)).replace(',', '');
const shortDay = (days: number): string => SHORT.format(at(days)).replace('.', '');
/** «20 nov» for a day written `YYYY-MM-DD`. */
export const dayAndMonth = (date: string): string => shortDay(dayNumber(date));
/** «lunes 12 oct»: the weekday and the short day, as the marker of the open part says it. */
export const pillDay = (days: number): string => `${WEEKDAY.format(at(days))} ${shortDay(days)}`;

/** How long an episode with only a first day is drawn. */
const WEEK = 7;

export interface Band { readonly label: string; readonly left: number; readonly width: number; readonly draft: boolean; readonly undated?: boolean }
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
  return numberOf(part.groupLabel ?? '') ?? partShort(part);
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

/** A run of told parts with no day, and the day of the end of the dated episode told just before it (none at the start of the telling). */
interface Run {
  readonly parts: readonly TimelinePart[];
  readonly after: number | null;
}

/** The runs of parts with no day, each with the end of the dated episode told before it: where the axis makes room for it. */
function runsOf(view: Timeline, ends: readonly number[]): Run[] {
  const runs: { parts: TimelinePart[]; after: number | null }[] = [];
  let after: number | null = null;
  let open = false;
  for (const part of view.parts) {
    if (part.episode === null) {
      if (open) runs[runs.length - 1].parts.push(part);
      else runs.push({ parts: [part], after });
      open = true;
    } else {
      after = ends[part.episode];
      open = false;
    }
  }
  return runs;
}

/** Where a stretch of the axis the undated parts of a run take lies, in %. */
interface Slot {
  readonly from: number;
  readonly to: number;
}

/**
 * The dots of the parts with no day, each in the stretch the axis keeps for its run, in the order they are told, and the
 * bands of the episodes whose «Cuándo.» says no day (fix pass, map-undated-episode-band): each run of those parts that sit in the
 * same chapter is one band, marked as undated, so that the axis says where the order puts them and that no day is claimed.
 */
function undated(runs: readonly Run[], slots: ReadonlyMap<Run, Slot>): { dots: Dot[]; bands: Band[] } {
  const dots: Dot[] = [];
  const bands: Band[] = [];
  for (const run of runs) {
    const slot = slots.get(run) ?? { from: 0, to: 100 };
    const step = (slot.to - slot.from) / run.parts.length;
    const mine = run.parts.map((part, at) => ({ part, left: slot.from + step * (at + 0.5) }));
    dots.push(...mine.map(({ part, left }) => ({ id: part.id, label: part.label, left, draft: part.draft })));
    for (let at = 0; at < mine.length; at += 1) {
      const label = mine[at].part.groupLabel;
      if (!label) continue;
      let last = at;
      while (mine[last + 1]?.part.groupLabel === label) last += 1;
      const group = mine.slice(at, last + 1);
      bands.push({ label, left: group[0].left - step / 2, width: Math.max(1.5, step * group.length), draft: group.every(({ part }) => part.draft), undated: true });
      at = last;
    }
  }
  return { dots, bands };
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

/** What the axis spans, in words, and how many parts it places by order: «Del sábado 3 de octubre de 1998 al jueves 19 de noviembre de 1998 · 2 partes sin fecha se colocan por orden». */
export function rangeText(layout: DayLayout, words: { range: string; loose: string; looseOne: string }): string {
  if (!layout.dated) return '';
  const text = words.range.replace('{from}', longDay(layout.first)).replace('{to}', longDay(layout.last));
  const loose = layout.undatedParts.length;
  if (!loose) return text;
  return `${text} · ${(loose === 1 ? words.looseOne : words.loose).replace('{count}', String(loose))}`;
}

/** A part as the marker and the telling name it: its chapter and its numeral, «8 · Aida (III)», or its own label. */
export function partName(part: Pick<TimelinePart, 'label' | 'groupLabel'>): string {
  const numeral = /\(([IVXLCDM]+|\d+)\)\s*$/u.exec(part.label);
  if (!part.groupLabel) return part.label;
  return numeral ? `${part.groupLabel} (${numeral[1]})` : `${part.groupLabel} · ${part.label}`;
}

/** What a branch with a number and no title is called: its kind's word and the number, «Capítulo 4». */
const KIND_AND_NUMBER = /^\s*\p{L}+\.?\s+(\d+(?:\.\d+)*)\s*$/u;

/** The number a branch goes by: the one before its title («8 · Aida»), or the one after its kind's word («Capítulo 4»). */
export function numberOf(label: string): string | undefined {
  return /^\s*(\d+(?:\.\d+)*)/u.exec(label)?.[1] ?? KIND_AND_NUMBER.exec(label)?.[1];
}

/** The shortest name of a part on the telling's axis: its chapter's number and its numeral, «8 (III)». */
export function partShort(part: Pick<TimelinePart, 'label' | 'groupLabel'>): string {
  const numeral = /\(([IVXLCDM]+|\d+)\)\s*$/u.exec(part.label);
  if (!numeral) {
    // A number tells one «Capítulo» from another, so it stays; an eve or a plan keeps its first word.
    const [name = ''] = part.label.split(/\s+·\s+/u);
    return (/\d/u.test(name) ? name : name.split(/\s+/u)[0]) || part.label;
  }
  const chapter = numberOf(part.groupLabel ?? '');
  // With no number to stand for the chapter its name does, never the word «Parte» alone.
  return chapter ? `${chapter} (${numeral[1]})` : partName(part);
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

/** The axis: where a day stands, in %, as the end of what comes before it or the start of what follows it, and the stretch of each run. */
interface Axis {
  readonly day: (day: number, side?: 'start' | 'end') => number;
  readonly slot: (run: Run) => Slot;
}

/**
 * Where a day stands on the axis, in %. The days keep their order, and each stretch between two episode edges gets its
 * share of the days or, when its parts need more, room for each of them (PART_ROOM pixels): a crowded week widens, an empty
 * one narrows, so that no part is ever thinner than its pill. The parts with no day (`runs`) get a stretch of their own, a
 * pill's room each, where the dated episode told before them ends: the axis says where the order puts them, not a day.
 */
function axisOf(view: Timeline, bounds: { first: number; last: number; ends: readonly number[] }, days: readonly number[], how: { width: number; runs: readonly Run[] }): Axis {
  const { first, last, ends } = bounds;
  const { width, runs } = how;
  const span = Math.max(1, last - first);
  const edges = [...new Set([first, last, ...view.episodes.map((episode) => dayNumber(episode.from)), ...ends])].sort((a, b) => a - b);
  const lengths = edges.slice(0, -1).map((from, at) => {
    const to = edges[at + 1];
    const count = days.filter((day) => day >= from && (day < to || (at === edges.length - 2 && day <= to))).length;
    return Math.max((to - from) / span, width > 0 ? (count * PART_ROOM) / width : 0);
  });
  // The room of a run: a pill each, or a share of the axis while the axis is not measured yet.
  const room = (run: Run): number => (width > 0 ? (run.parts.length * PART_ROOM) / width : run.parts.length * 0.015);
  const total = lengths.reduce((sum, length) => sum + length, 0) + runs.reduce((sum, run) => sum + room(run), 0) || 1;
  const [starts, slots] = [[] as number[], new Map<Run, Slot>()];
  let used = 0;
  const lay = (run: Run): void => {
    slots.set(run, { from: (used / total) * 100, to: ((used + room(run)) / total) * 100 });
    used += room(run);
  };
  runs.filter((run) => run.after === null).forEach(lay);
  edges.forEach((edge, index) => {
    // The runs told right after the episode that ends on this edge go before the stretch that starts on it.
    runs.filter((run) => run.after === edge).forEach(lay);
    if (index < lengths.length) {
      starts.push(used);
      used += lengths[index];
    }
  });
  return {
    slot: (run) => slots.get(run) ?? { from: 0, to: 100 },
    day: (day, side = 'end') => {
      if (!lengths.length) return 50;
      let found = Math.min(lengths.length - 1, Math.max(0, edges.findIndex((edge, index) => day >= edge && day <= (edges[index + 1] ?? edge))));
      // On the edge between two stretches, the start of a band is where the second begins and its end where the first ends.
      if (side === 'start' && day === edges[found + 1] && found + 1 < lengths.length) found += 1;
      const [from, to] = [edges[found], edges[found + 1] ?? edges[found]];
      const into = to > from ? (day - from) / (to - from) : 0;
      return ((starts[found] + into * lengths[found]) / total) * 100;
    },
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
  const runs = runsOf(view, ends);
  const axis = axisOf(view, { first, last, ends }, placedDays.map(({ day }) => day), { width, runs });
  const pct = axis.day;
  const episodes: Band[] = view.episodes.map((episode, index) => {
    const [from, to] = [pct(dayNumber(episode.from), 'start'), pct(ends[index], 'end')];
    return { label: episode.label, left: from, width: Math.max(1.5, to - from), draft: view.parts.filter((part) => part.episode === index).every((part) => part.draft) };
  });
  const loose = undated(runs, new Map(runs.map((run) => [run, axis.slot(run)])));
  const parts: Dot[] = [...placedDays.map(({ part, day }) => ({ id: part.id, label: part.label, left: pct(day), draft: part.draft })), ...loose.dots];
  roomed(parts);
  episodes.push(...loose.bands);
  episodes.sort((a, b) => a.left - b.left);
  const left = new Map(parts.map((dot) => [dot.id, dot.left]));
  const threads = view.threads.flatMap((thread) => threadSpan(thread, view.parts, left, words));
  const events = view.events.flatMap((event) => (event.day ? [{ id: event.root.id, root: event.root.id, label: event.root.name, left: pct(dayNumber(event.day)), draft: false }] : []));
  return {
    first, last, ticks: ticksOf(first, last, pct), episodes, parts, events, threads, dated: true,
    undatedParts: view.parts.filter((part) => part.episode === null),
    undatedEvents: view.events.filter((event) => !event.day),
  };
}

/** Where the open part stands on the axis, and the words of its pill: «8 · Aida (III) · lunes 12 oct». */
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
