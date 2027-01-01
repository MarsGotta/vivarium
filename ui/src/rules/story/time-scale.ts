// The marks of the chronology's scale (P17, E162): the engine says how each dated event reads at every scale, and only
// where the mark changes is it written.
import type { TimeScale, TimelineEvent } from '../../engine/bindings';

export const SCALES: readonly TimeScale[] = ['days', 'months', 'years', 'centuries'];

export function scaleMarks(events: readonly TimelineEvent[], scale: TimeScale | null): ReadonlyMap<string, string> {
  const marks = new Map<string, string>();
  let previous: string | null = null;
  for (const event of events) {
    const mark = scale ? event.marks?.[scale] : null;
    if (mark && mark !== previous) {
      marks.set(event.root.id, mark);
      previous = mark;
    }
  }
  return marks;
}
