// Plain TypeScript, no framework: how the marks of one block become the links the author sees and hovers.
import type { MentionMark } from '../../engine/bindings';

export interface MentionGroup {
  readonly key: string;
  readonly blockId: string;
  readonly start: number;
  end: number;
  /** The marks that share this stretch of text: the root of each one, longest name first. */
  readonly marks: MentionMark[];
}

/**
 * Turns marks into links, each with its own stretch of text. Marks over the very same stretch (a shared alias) share a link whose
 * menu acts on each root. Where names overlap («Río» inside «Río Grande»), the longest match wins the words it covers, and a
 * shorter name keeps only the words the longer one leaves, so that every link opens one root.
 */
export function groupMentions(marks: readonly MentionMark[]): MentionGroup[] {
  const blocks = new Map<string, MentionMark[]>();
  for (const mark of marks) blocks.set(mark.blockId, [...(blocks.get(mark.blockId) ?? []), mark]);
  const groups: MentionGroup[] = [];
  for (const [blockId, inBlock] of [...blocks].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))) groups.push(...groupBlock(blockId, inBlock));
  return groups;
}

function groupBlock(blockId: string, marks: readonly MentionMark[]): MentionGroup[] {
  const longestFirst = [...marks].sort((a, b) => b.end - b.start - (a.end - a.start) || a.start - b.start || (a.rootId < b.rootId ? -1 : a.rootId > b.rootId ? 1 : 0));
  const taken: { start: number; end: number }[] = [];
  const spans = new Map<string, MentionGroup[]>();
  const groups: MentionGroup[] = [];
  for (const mark of longestFirst) {
    const span = `${mark.start}:${mark.end}`;
    const sharing = spans.get(span);
    if (sharing) {
      for (const group of sharing) group.marks.push(mark);
      continue;
    }
    const own = freeParts(mark.start, mark.end, taken).map(([start, end]): MentionGroup => ({ key: `${blockId}:${start}`, blockId, start, end, marks: [mark] }));
    taken.push({ start: mark.start, end: mark.end });
    spans.set(span, own);
    groups.push(...own);
  }
  return groups.sort((a, b) => a.start - b.start || a.end - b.end);
}

/** The pieces of [start, end) that no longer match covers. */
function freeParts(start: number, end: number, taken: readonly { start: number; end: number }[]): [number, number][] {
  let free: [number, number][] = [[start, end]];
  for (const cover of taken) {
    free = free.flatMap(([from, to]): [number, number][] => {
      if (cover.end <= from || cover.start >= to) return [[from, to]];
      const parts: [number, number][] = [];
      if (cover.start > from) parts.push([from, cover.start]);
      if (cover.end < to) parts.push([cover.end, to]);
      return parts;
    });
  }
  return free;
}
