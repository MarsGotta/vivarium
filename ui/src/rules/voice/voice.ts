// Plain TypeScript, no framework: how the voice's dates and examples are worded.
import { agree, es, fill } from '../../copy/es';
import type { Block, GapFrequency, VoiceMoved, VoicePlace } from '../../engine/bindings';
import { viewDay } from '../documents/document-views';
import { markdownLine } from '../markdown';
import { calendarOf } from '../time';

/**
 * A day of the log, short: «2 dic» for one written `YYYY-MM-DD`, with its year only when it is not `year`. A day the author
 * wrote in her own words («13 dic 2026», «15 a 17 nov 2026») keeps them, without the year when it is this one.
 */
export function voiceDay(date: string, year: number): string {
  const iso = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);
  const month = iso ? es.versions.shortMonths[Number(iso[2]) - 1] : undefined;
  if (iso && month) return Number(iso[1]) === year ? `${Number(iso[3])} ${month}` : `${Number(iso[3])} ${month} ${iso[1]}`;
  const own = /^(.*\S)\s+(\d{4})$/.exec(date.trim());
  return own && Number(own[2]) === year ? own[1] : date;
}

/** A day as `YYYY-MM-DD` to order by, also from the author's own words («13 dic 2026», the last of «15 a 17 nov 2026»); empty when it says none. */
function sortableDay(date: string): string {
  const own = /(\d{1,2})\s+(\S+)\s+(\d{4})$/.exec(date.trim());
  const months: readonly string[] = es.versions.shortMonths;
  const month = own ? months.indexOf(own[2]) + 1 : 0;
  if (own && month) return `${own[3]}-${String(month).padStart(2, '0')}-${own[1].padStart(2, '0')}`;
  return /^\d{4}-\d{2}-\d{2}$/.test(date) ? date : '';
}

/**
 * The passages from the last marked to the first, by their day and within a day the one the file has last, since a new one is
 * written at its end. Each keeps its `index` in the file, which is how it is named to change it or take it away.
 */
export function newestFirst<T extends { date: string }>(passages: readonly T[]): { passage: T; index: number }[] {
  return passages
    .map((passage, index) => ({ passage, index, day: sortableDay(passage.date) }))
    .sort((a, b) => b.day.localeCompare(a.day) || b.index - a.index)
    .map(({ passage, index }) => ({ passage, index }));
}

/** What a field of the voice holds in the file: its blocks to edit and its Markdown, to tell it was not changed meanwhile. */
export interface FieldSaved {
  readonly blocks: readonly Block[];
  readonly was: string;
}

/** What a write of a field came to: refused over a text that changed, when that is why it failed, and null when it was not written. */
export function fieldOutcome(saved: boolean, now: FieldSaved | null, was: string): FieldSaved | { readonly changed: FieldSaved } | null {
  if (!now) return null;
  if (saved) return now;
  return now.was === was ? null : { changed: now };
}

/** The word beside where a passage is from, «publicada» or «aprobado», as the noun of its part says it; none for a draft. */
export function placeState(at: VoicePlace | null): string | null {
  if (at?.approved) return agree(es.state.approved, at.approved);
  return at?.published ? agree(es.status.published, at.published) : null;
}

/** «esta frase cambió el 14 dic»: the day of the author's own calendar in which the part that had it changed. */
export function changedOn(moved: VoiceMoved, year: number): string {
  const { day, month, year: inYear } = calendarOf(moved.at);
  return fill(es.voice.changed, { day: viewDay({ day, month: month + 1, year: inYear }, year) });
}

/** A line of the voice with its bold opening words apart, marks removed: «**Se detiene.** Una emoción…» keeps «Se detiene.» bold. */
export function leadIn(text: string): { lead: string | null; rest: string } {
  const found = /^\*\*(.+?)\*\*\s*(.*)$/s.exec(text.trim());
  return found ? { lead: markdownLine(found[1]), rest: markdownLine(found[2]) } : { lead: null, rest: markdownLine(text) };
}

/** An example split around the part the author would cut. */
export function voiceExample(text: string, cut: string | null): { before: string; cut: string; after: string } {
  const at = cut ? text.indexOf(cut) : -1;
  if (!cut || at < 0) return { before: text, cut: '', after: '' };
  return { before: text.slice(0, at), cut, after: text.slice(at + cut.length) };
}

/** What a line of the log says, with the words for the kinds that are not a trait. */
export function logText(kind: string, text: string): string {
  const copy = es.voice;
  switch (kind) {
    case 'added': return fill(copy.added, { text });
    case 'changed': return fill(copy.changedEntry, { text });
    case 'accepted': return fill(copy.accepted, { text });
    case 'restored': return fill(copy.restored, { text });
    case 'removed': return fill(copy.removed, { text });
    case 'declared': return fill(copy.declared, { text });
    case 'passage': return fill(copy.passage, { text });
    default: return text;
  }
}

/**
 * «4 veces en el capítulo 5 · baja desde el 4»: how often the part to cut is in the latest chapter, and whether that is
 * less, more or as much as in the chapter before. Only counts, never a score.
 */
export function gapFrequency(frequency: GapFrequency): string {
  const copy = es.voice.frequency;
  const times = frequency.count === 1 ? copy.once : fill(copy.times, { n: String(frequency.count) });
  const where = fill(copy.where, {
    article: agree({ masculine: 'el', feminine: 'la' }, frequency.level.gender), noun: frequency.level.noun, number: frequency.number === null ? '' : String(frequency.number),
  });
  const { since } = frequency;
  if (!since) return `${times} ${where}`;
  const trend = frequency.count < since.count ? copy.down : frequency.count > since.count ? copy.up : copy.same;
  return `${times} ${where} · ${trend} ${fill(copy.since, { number: String(since.number) })}`;
}

/** «4 rasgos», «1 rasgo»: a count with its words. */
export function counted(n: number, one: string, many: string): string {
  return n === 1 ? one : fill(many, { n: String(n) });
}

/** A passage split around the words that were searched, ignoring case and accents, so they can be drawn bold. */
export function matched(text: string, query: string): { before: string; match: string; after: string } {
  const plain = (value: string): string => value.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  const chars = [...text];
  const folded = chars.map(plain);
  const at = folded.join('').indexOf(plain(query.trim()));
  if (at < 0 || !query.trim()) return { before: text, match: '', after: '' };
  const ends: number[] = [];
  folded.reduce((length, piece) => (ends.push(length + piece.length), length + piece.length), 0);
  const from = ends.findIndex((end) => end > at);
  const to = ends.findIndex((end) => end >= at + plain(query.trim()).length);
  return { before: chars.slice(0, from).join(''), match: chars.slice(from, to + 1).join(''), after: chars.slice(to + 1).join('') };
}

/** The name a field of the trait at a place of the list has among the words that are in no file. */
export const traitField = (kind: string, place: number | 'new', field: 'how' | 'when'): string => `${kind}/${place}/${field}`;

/** A trait by its lines, and by which it is of those that say the same. */
function told(items: readonly { stamp: string }[]): string[] {
  const seen = new Map<string, number>();
  return items.map(({ stamp }) => {
    const nth = seen.get(stamp) ?? 0;
    seen.set(stamp, nth + 1);
    return `${stamp}/${nth}`;
  });
}

/** Where the traits that changed place are now, by their place before. One written or renamed counts as still in its place. */
export function movedTraits(before: readonly { stamp: string }[], after: readonly { stamp: string }[]): ReadonlyMap<number, number> {
  const places = new Map(told(after).map((key, place) => [key, place]));
  return new Map(told(before).flatMap((key, place): [number, number][] => {
    const now = places.get(key);
    return now === undefined || now === place ? [] : [[place, now]];
  }));
}
