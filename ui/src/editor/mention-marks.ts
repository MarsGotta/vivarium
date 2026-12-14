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

/** The lists of the text: a name in a list item is marked as it is in a paragraph. */
const LISTS = new Set(['bulletList', 'orderedList', 'taskList']);

/** Where a stretch of a block's text starts, in the text and in the document. */
interface Run {
  readonly at: number;
  readonly pos: number;
}

/** A list's text as the engine reads it for mentions, one line per item, and where each line sits in the document. */
function listText(node: ProseNode, pos: number): { text: string; runs: Run[] } {
  let text = '';
  const runs: Run[] = [];
  node.descendants((child, offset) => {
    if (!child.isTextblock) return true;
    if (runs.length) text += '\n';
    runs.push({ at: text.length, pos: pos + offset + 2 });
    text += child.textContent;
    return false;
  });
  return { text, runs };
}

/** Every block whose names are marked: the paragraphs, and the lists, each as one text. */
export function mentionBlocks(doc: ProseNode): MentionParagraph[] {
  const blocks: MentionParagraph[] = [];
  doc.forEach((node, pos, index) => {
    const id = node.attrs[BLOCK_ID];
    if (typeof id !== 'string') return;
    if (node.type.name === PARAGRAPH) blocks.push({ blockId: id, index, text: node.textContent });
    else if (LISTS.has(node.type.name)) blocks.push({ blockId: id, index, text: listText(node, pos).text });
  });
  return blocks;
}

/** Where an offset of a block's text sits in the document: in a paragraph, straight after its start; in a list, in its line. */
function positionsOf(doc: ProseNode): Map<string, (offset: number) => number> {
  const positions = new Map<string, (offset: number) => number>();
  doc.forEach((node, pos) => {
    const id = node.attrs[BLOCK_ID];
    if (typeof id !== 'string') return;
    if (!LISTS.has(node.type.name)) {
      positions.set(id, (offset) => textPosition(pos, offset));
      return;
    }
    const { runs } = listText(node, pos);
    positions.set(id, (offset) => {
      const run = runs.filter((candidate) => candidate.at <= offset).at(-1) ?? { at: 0, pos: pos + 2 };
      return run.pos + (offset - run.at);
    });
  });
  return positions;
}

function mapMentions(tr: Transaction, old: DecorationSet): DecorationSet {
  const mapped = old.map(tr.mapping, tr.doc);
  if (mapped === DecorationSet.empty) return mapped;
  const affected = new Set<Decoration>();
  tr.mapping.maps.forEach((map, index) => {
    const rest = tr.mapping.slice(index + 1);
    map.forEach((_oldStart, _oldEnd, start, end) => {
      tr.doc.nodesBetween(rest.map(start, -1), rest.map(end, 1), (node, pos) => {
        if (node.type.name === PARAGRAPH || LISTS.has(node.type.name)) {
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
  const positions = positionsOf(doc);
  const decorations = groups.flatMap(({ blockId, start, end, key }) => {
    const at = positions.get(blockId);
    return at === undefined ? [] : [mentionDecoration(at(start), at(end), key)];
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
