// Métricas: what the engine counted, drawn as shapes. Deterministic, never a score: bars of mentions, the roots that have not been
// named for a while and the rhythm of a part's sentences. The rules are the desktop's (`ui/src/rules/metrics.ts`).
import { es, fill } from '@ui/copy/es';
import type { CraftRow, RootMetrics, WorkMetrics } from '@engine/bindings';
import { dormantRoots, flatNote, repeated } from '@ui/rules/metrics';

import { metricsCopy } from './notebook-copy';

export interface MentionBar {
  readonly id: string;
  readonly name: string;
  readonly count: number;
  /** Width as a share of the most named root, 0 to 100. */
  readonly width: number;
}

/** The roots named most, as bars; the engine's list is the work's roots by type, so they are put in order here. */
export function mentionBars(roots: readonly RootMetrics[], limit = 6): MentionBar[] {
  const ordered = [...roots].filter((root) => root.count > 0).sort((a, b) => b.count - a.count || a.name.localeCompare(b.name, 'es')).slice(0, limit);
  const most = ordered[0]?.count ?? 1;
  return ordered.map((root) => ({ id: root.id, name: root.name, count: root.count, width: Math.max(4, Math.round((root.count / most) * 100)) }));
}

export interface DormantRow {
  readonly id: string;
  readonly icon: string;
  readonly name: string;
  /** «Última vez: Capítulo 4 (I)». */
  readonly meta: string;
}

/** The roots not named in the latest groups, the longest away first. */
export function dormantRows(report: WorkMetrics): DormantRow[] {
  return dormantRoots(report.roots).map(({ root, missed }) => {
    const group = report.groups[root.presence.length - 1 - missed];
    return {
      id: root.id,
      icon: root.icon ?? 'user',
      name: root.name,
      meta: fill(es.metrics.lastSeen, { where: root.latest ?? group ?? es.metrics.emptyValue }),
    };
  });
}

export interface RhythmBar {
  /** 0 to 100: the average sentence of the paragraph against the longest one of the part. */
  readonly height: number;
  readonly flat: boolean;
}

export interface Rhythm {
  readonly part: string;
  readonly bars: readonly RhythmBar[];
  /** «Tramo plano en los párrafos 10 a 13.», or nothing. */
  readonly note: string | null;
  readonly dialogue: number;
  readonly repeats: string | null;
}

/** One bar for each paragraph of a part: its average sentence, and a mark where the engine found a flat stretch. */
export function rhythmOf(row: CraftRow): Rhythm {
  const averages = row.craft.rhythm.map((sentences) => (sentences.length ? sentences.reduce((sum, length) => sum + length, 0) / sentences.length : 0));
  const longest = Math.max(1, ...averages);
  const flat = row.craft.flat;
  const bars = averages.map((average, at): RhythmBar => ({
    height: Math.max(8, Math.round((average / longest) * 100)),
    flat: flat.some((stretch) => at + 1 >= stretch.first && at + 1 <= stretch.last),
  }));
  const first = flat[0];
  const note = flat.length === 1 && first ? fill(metricsCopy.flatStretch, { first: String(first.first), last: String(first.last) }) : flat.length > 1 ? (flatNote(flat, bars.length) ?? null) : null;
  const words = repeated(row.craft.crutch, row.craft.repeats, 3).map(({ word, count }) => `«${word}» ×${count}`);
  return { part: row.label, bars, note, dialogue: row.craft.dialogue, repeats: words.length ? fill(metricsCopy.repeats, { words: words.join(', ') }) : null };
}

/** The part the rhythm card is about: the first of the engine's list that has sentences (the engine lists the latest first). */
export function latestRhythm(report: WorkMetrics): Rhythm | null {
  const row = report.parts.find((part) => part.craft.rhythm.length > 0);
  return row ? rhythmOf(row) : null;
}

/** The parts with a rhythm, for the «Oficio» tab. */
export function craftRows(report: WorkMetrics): Rhythm[] {
  return report.parts.filter((part) => part.craft.rhythm.length > 0).map(rhythmOf);
}
