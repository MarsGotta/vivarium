// Plain TypeScript, no framework: how the voice's dates and examples are worded.
import { agree, es, fill } from '../copy/es';
import type { GapFrequency } from '../engine/bindings';
import { markdownLine } from './markdown';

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
