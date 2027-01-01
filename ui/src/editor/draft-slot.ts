import { Extension } from '@tiptap/core';
import type { Node } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { DraftCursor } from '../engine/bindings';
import { textPosition } from '../engine/offsets';
import { BLOCK_ID, PARAGRAPH } from '../rules/writing/blocks';
import { onceWhole } from './half-written';

export const DRAFT_SLOT = new PluginKey<DecorationSet>('vivariumDraft');

export const DraftSlot = Extension.create({
  name: 'vivariumDraft',
  addProseMirrorPlugins: () => [new Plugin({
    key: DRAFT_SLOT,
    state: {
      init: () => DecorationSet.empty,
      apply: (transaction, previous) => {
        const refresh = transaction.getMeta(DRAFT_SLOT) as DecorationSet | undefined;
        return refresh ?? previous.map(transaction.mapping, transaction.doc);
      },
    },
    props: { decorations: onceWhole((state) => DRAFT_SLOT.getState(state)) },
  })],
});

export function draftWidget(doc: Node, element: HTMLElement | null, cursor: DraftCursor | null, stale: boolean): DecorationSet {
  if (!element) return DecorationSet.empty;
  let position = cursor || stale ? doc.content.size : 0;
  if (cursor) {
    doc.forEach((node, at) => {
      if (node.attrs[BLOCK_ID] !== cursor.blockId) return;
      if (cursor.offset === 0) position = at;
      // As the engine writes it: only a paragraph is cut; next to any other block, or at a paragraph's end, the draft goes after it.
      else if (node.type.name !== PARAGRAPH || cursor.offset >= node.content.size) position = at + node.nodeSize;
      else position = textPosition(at, cursor.offset);
    });
  }
  return DecorationSet.create(doc, [Decoration.widget(position, element, {
    side: -1,
    stopEvent: () => true,
    ignoreSelection: true,
  })]);
}

/**
 * A section of the page that stands inside the text without being part of it, right after the block `blockId` (at the end when the
 * text has no such block): a relationship's scenes after its drawing. Nothing of it reaches the document or a save.
 */
export function afterBlockWidget(doc: Node, element: HTMLElement, blockId: string | null): DecorationSet {
  let position = doc.content.size;
  doc.forEach((node, at) => {
    if (blockId !== null && node.attrs[BLOCK_ID] === blockId) position = at + node.nodeSize;
  });
  return DecorationSet.create(doc, [Decoration.widget(position, element, {
    side: 1,
    key: 'page-section',
    stopEvent: () => true,
    ignoreSelection: true,
  })]);
}
