import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { MentionParagraph } from '../engine/bindings';
import { BLOCK_ID } from '../rules/writing/blocks';
import { hasWords, positionOfOffset, wordsOf } from './block-text';
import type { MentionGroup } from '../rules/writing/mention-groups';
import { onceWhole } from './half-written';

export type { MentionGroup } from '../rules/writing/mention-groups';
export { groupMentions } from '../rules/writing/mention-groups';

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
      props: { decorations: onceWhole((state) => MENTION_KEY.getState(state)) },
    })];
  },
});

/** Every block whose names are marked: the paragraphs, the headings, and the lists, quotes and tables, each as one text. */
export function mentionBlocks(doc: ProseNode): MentionParagraph[] {
  const blocks: MentionParagraph[] = [];
  doc.forEach((node, _pos, index) => {
    const id = node.attrs[BLOCK_ID];
    if (typeof id === 'string' && hasWords(node)) blocks.push({ blockId: id, index, text: wordsOf(node).text });
  });
  return blocks;
}

/** Where an offset of a block's text sits in the document. `only` limits it to those blocks. */
function positionsOf(doc: ProseNode, only?: ReadonlySet<string>): Map<string, (offset: number) => number> {
  const positions = new Map<string, (offset: number) => number>();
  doc.forEach((node, pos) => {
    const id = node.attrs[BLOCK_ID];
    if (typeof id !== 'string' || !hasWords(node) || (only && !only.has(id))) return;
    positions.set(id, (offset) => positionOfOffset(node, pos, offset));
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
        if (hasWords(node)) {
          for (const mark of mapped.find(pos + 1, pos + node.nodeSize - 1)) affected.add(mark);
        }
        return false;
      });
    });
  });
  return affected.size ? mapped.remove([...affected]) : mapped;
}

function decorationsOf(doc: ProseNode, groups: readonly MentionGroup[], only?: ReadonlySet<string>): Decoration[] {
  const positions = positionsOf(doc, only);
  return groups.flatMap(({ blockId, start, end, key }) => {
    const at = positions.get(blockId);
    return at === undefined ? [] : [mentionDecoration(at(start), at(end), key)];
  });
}

export function mentionDecorations(doc: ProseNode, groups: readonly MentionGroup[]): DecorationSet {
  return DecorationSet.create(doc, decorationsOf(doc, groups));
}

/** The set with the links of `blocks` taken away and `groups` drawn in their place; every other block keeps its links as they were. */
export function replaceMentions(doc: ProseNode, current: DecorationSet, blocks: ReadonlySet<string>, groups: readonly MentionGroup[]): DecorationSet {
  const stale: Decoration[] = [];
  doc.forEach((node, pos) => {
    const id = node.attrs[BLOCK_ID];
    if (typeof id === 'string' && blocks.has(id)) stale.push(...current.find(pos, pos + node.nodeSize));
  });
  return current.remove(stale).add(doc, decorationsOf(doc, groups, blocks));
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

/** Which of `blocks` hold no link at all in `current`: typing drops every link of its paragraph until the next check draws them again. */
export function undrawnBlocks(doc: ProseNode, current: DecorationSet, blocks: ReadonlySet<string>): Set<string> {
  const out = new Set<string>();
  if (!blocks.size) return out;
  doc.forEach((node, pos) => {
    const id = node.attrs[BLOCK_ID];
    if (typeof id === 'string' && blocks.has(id) && current.find(pos, pos + node.nodeSize).length === 0) out.add(id);
  });
  return out;
}
