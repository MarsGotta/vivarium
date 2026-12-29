// The chronology as the phone and the tablet list it (P17): the episodes by the day they are dated, each with the parts it holds
// and the threads it plants; or the parts in the order they are told.
import type { Timeline, TimelinePart } from '@engine/bindings';
import { scaleMarks } from '@ui/rules/time-scale';
import { dayNumber, partShort } from '@ui/rules/timeline-days';
import { fill } from '@ui/copy/es';

import { roots as words } from './copy';

export type PartState = 'pub' | 'bor';

export interface PartChip {
  readonly id: string;
  readonly label: string;
  readonly state: PartState;
}

export interface DayBand {
  readonly key: string;
  /** «1 · La primera marea». */
  readonly label: string;
  /** «3 oct», or nothing for an episode with no day. */
  readonly day: string | null;
  /** «sáb 1998». */
  readonly weekday: string | null;
  readonly chips: readonly PartChip[];
  /** «Hilo que se planta: Las cartas». */
  readonly notes: readonly string[];
}

export interface TellingGroup {
  readonly key: string;
  readonly label: string;
  readonly chips: readonly PartChip[];
}

const MONTHS = ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sep', 'oct', 'nov', 'dic'] as const;
const WEEKDAYS = ['dom', 'lun', 'mar', 'mié', 'jue', 'vie', 'sáb'] as const;

/** «3 oct» of a `YYYY-MM-DD` day. */
export function shortDay(day: string): string {
  const [, month = 1, date = 1] = day.split('-').map(Number);
  return `${date} ${MONTHS[month - 1] ?? ''}`;
}

/** «sáb» of a `YYYY-MM-DD` day: 1970-01-01 was a Thursday. */
export function weekdayOf(day: string): string {
  return WEEKDAYS[(((dayNumber(day) + 4) % 7) + 7) % 7] ?? '';
}

function yearOf(day: string): string {
  return day.split('-')[0] ?? '';
}

/** «3 oct 1998 → 19 nov 1998»: what the episodes span. */
export function rangeLine(timeline: Timeline): string | null {
  const days = timeline.episodes.flatMap((episode) => [episode.from, ...(episode.to ? [episode.to] : [])]).sort();
  const [first, last] = [days[0], days.at(-1)];
  return first && last ? `${shortDay(first)} ${yearOf(first)} → ${shortDay(last)} ${yearOf(last)}` : null;
}

/** A part as a chip says it: its chapter's number and its numeral («8 (III)»), or its own short name («Víspera»). */
export function chipLabel(part: Pick<TimelinePart, 'label' | 'groupLabel'>): string {
  const numeral = /\(([IVXLCDM]+|\d+)\)\s*$/u.exec(part.label)?.[1];
  const chapter = /(\d+)\s*$/u.exec(part.groupLabel ?? '')?.[1] ?? /^\s*(\d+)/u.exec(part.groupLabel ?? '')?.[1];
  if (numeral && chapter) return `${chapter} (${numeral})`;
  // A chapter's own text keeps its whole name («Capítulo 5»); an eve or a plan keeps its first word.
  return /\d/u.test(part.label) ? part.label : partShort(part);
}

function chipOf(part: TimelinePart): PartChip {
  return { id: part.id, label: chipLabel(part), state: part.draft ? 'bor' : 'pub' };
}

/** Whether a part is the text of its own episode: the band is that text's heading, not a chip in it. */
function isEpisodeText(timeline: Timeline, part: TimelinePart): boolean {
  const episode = part.episode === null ? undefined : timeline.episodes[part.episode];
  return Boolean(episode) && part.groupLabel === null && episode?.label === part.label;
}

/** The episodes by the day the plans date them, in the order they are told, each with its parts and the threads planted in it. */
export function storyBands(timeline: Timeline): DayBand[] {
  const bands = timeline.episodes.map<DayBand>((episode, index) => {
    const mine = timeline.parts.filter((part) => part.episode === index);
    const planted = timeline.threads.filter((thread) => {
      const at = thread.start === null ? undefined : timeline.parts[thread.start];
      return at?.episode === index && !thread.startsBefore;
    });
    return {
      key: `${index}`,
      label: episode.label,
      day: shortDay(episode.from),
      weekday: `${weekdayOf(episode.from)} ${yearOf(episode.from)}`,
      chips: mine.filter((part) => !isEpisodeText(timeline, part)).map(chipOf),
      notes: planted.map((thread) => fill(words.chronology.planted, { name: thread.root.name })),
    };
  });
  const loose = timeline.parts.filter((part) => part.episode === null).map(chipOf);
  return loose.length ? [...bands, { key: 'loose', label: words.chronology.notDated, day: null, weekday: null, chips: loose, notes: [] }] : bands;
}

/** The parts in the order the telling gives them, under the chapter each sits in (an eve under its episode). */
export function tellingGroups(timeline: Timeline): TellingGroup[] {
  const groups: { key: string; label: string; chips: PartChip[] }[] = [];
  timeline.parts.forEach((part, index) => {
    if (isEpisodeText(timeline, part)) return;
    const episode = part.episode === null ? undefined : timeline.episodes[part.episode];
    const label = part.groupLabel ?? episode?.label ?? part.label;
    const last = groups.at(-1);
    if (last?.label === label) last.chips.push(chipOf(part));
    else groups.push({ key: `${index}`, label, chips: [chipOf(part)] });
  });
  return groups;
}

export interface DatedEvent {
  readonly key: string;
  /** How it reads at the scale the dates ask for: «1920», «marzo». */
  readonly mark: string;
  readonly name: string;
  /** Said as «about»: drawn with soft edges (E162). */
  readonly soft: boolean;
}

/** The events whose words are a date, in story order: each mark is written only where it changes, as the Mac's axis does. */
export function datedEvents(timeline: Timeline): DatedEvent[] {
  const changes = scaleMarks(timeline.events, timeline.scale);
  return timeline.events.flatMap((event) => {
    const read = timeline.scale ? event.marks?.[timeline.scale] : null;
    return read ? [{ key: event.root.id, mark: changes.get(event.root.id) ?? '', name: event.root.name, soft: event.soft }] : [];
  });
}
