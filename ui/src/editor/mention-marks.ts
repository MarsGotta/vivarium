import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { MentionMark, MentionParagraph } from '../engine/bindings';
import { textPosition } from '../engine/offsets';
import { BLOCK_ID, PARAGRAPH } from '../rules/blocks';

export const MENTION_KEY = new PluginKey<DecorationSet>('vivarium-mentions');

/** Inline decorations never become part of the editor document or its history. */
export const MentionMarks = Extension.create({
  name: 'mentionMarks',
  addProseMirrorPlugins() {
    return [new Plugin({
      key: MENTION_KEY,
      state: {
        init: () => DecorationSet.empty,
        apply: (tr, old) => (tr.getMeta(MENTION_KEY) as DecorationSet | undefined) ?? mapMentions(tr, old),
      },
      props: { decorations: (state) => MENTION_KEY.getState(state) },
    })];
  },
});

export function mentionParagraphs(doc: ProseNode): MentionParagraph[] {
  const paragraphs: MentionParagraph[] = [];
  doc.forEach((node, _, index) => {
    const id = node.attrs[BLOCK_ID];
    if (node.type.name === PARAGRAPH && typeof id === 'string') {
      paragraphs.push({ blockId: id, index, text: node.textContent });
    }
  });
  return paragraphs;
}

function mapMentions(tr: Transaction, old: DecorationSet): DecorationSet {
  const mapped = old.map(tr.mapping, tr.doc);
  if (mapped === DecorationSet.empty) return mapped;
  const affected = new Set<Decoration>();
  tr.mapping.maps.forEach((map, index) => {
    const rest = tr.mapping.slice(index + 1);
    map.forEach((_oldStart, _oldEnd, start, end) => {
      tr.doc.nodesBetween(rest.map(start, -1), rest.map(end, 1), (node, pos) => {
        if (node.type.name === PARAGRAPH) {
          for (const mark of mapped.find(pos + 1, pos + node.nodeSize - 1)) affected.add(mark);
        }
        return false;
      });
    });
  });
  return affected.size ? mapped.remove([...affected]) : mapped;
}

export interface MentionGroup {
  readonly key: string;
  readonly blockId: string;
  readonly start: number;
  end: number;
  readonly marks: MentionMark[];
}

/** Overlapping occurrences share a link. Its menu can act on each matching root. */
export function groupMentions(marks: readonly MentionMark[]): MentionGroup[] {
  const sorted = [...marks].sort((a, b) => a.blockId.localeCompare(b.blockId) || a.start - b.start || b.end - a.end);
  const groups: MentionGroup[] = [];
  for (const mark of sorted) {
    const last = groups.at(-1);
    if (last?.blockId === mark.blockId && mark.start < last.end) {
      last.end = Math.max(last.end, mark.end);
      last.marks.push(mark);
    } else {
      groups.push({ key: `${mark.blockId}:${mark.start}`, blockId: mark.blockId, start: mark.start, end: mark.end, marks: [mark] });
    }
  }
  return groups;
}

export function mentionDecorations(doc: ProseNode, groups: readonly MentionGroup[]): DecorationSet {
  const positions = new Map<string, number>();
  doc.forEach((node, pos) => {
    const id = node.attrs[BLOCK_ID];
    if (typeof id === 'string') positions.set(id, pos);
  });
  const decorations = groups.flatMap(({ blockId, start, end, key }) => {
    const pos = positions.get(blockId);
    return pos === undefined ? [] : [mentionDecoration(textPosition(pos, start), textPosition(pos, end), key)];
  });
  return DecorationSet.create(doc, decorations);
}

export function mentionDecoration(from: number, to: number, key: string, active = false): Decoration {
  return Decoration.inline(from, to, {
    nodeName: 'a',
    href: '#',
    class: active ? 'vv-mention vv-mention-on' : 'vv-mention',
    'data-mention': key,
    'aria-haspopup': 'menu',
  }, { key });
}
