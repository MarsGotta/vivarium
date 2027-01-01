// What the page draws among the blocks: the draft where it would be written, a section of the page after a block, and the
// blocks it shows somewhere else instead. Only the view changes: none of it is saved or undone.
import type { Editor } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import type { DraftCursor } from '../engine/bindings';
import { textOffset } from '../engine/offsets';
import { BLOCK_ID } from '../rules/writing/blocks';
import { DRAFT_SLOT, afterBlockWidget, draftWidget } from './draft-slot';
import { showElsewhere } from './kept-elsewhere';
import { emptyLine, writtenBlock } from './written-block';

export class ProseSlots {
  constructor(private readonly editor: Editor, private readonly quietly: (edit: () => void) => void) {}

  /** Where a draft asked for now would be written. */
  draftCursor(): DraftCursor | null {
    const { $head } = this.editor.state.selection;
    const above = writtenBlock(this.editor.state);
    if (above && above !== $head.node(1)) return cursorAt(above, afterBlock(above));
    const block = $head.depth ? $head.node(1) : $head.nodeAfter ?? $head.nodeBefore;
    // Nothing is written above an empty first line: the draft goes before what comes next.
    if (block && emptyLine(block)) return cursorAt(firstWritten(this.editor.state.doc) ?? block, 0);
    return block && cursorAt(block, $head.depth ? textOffset($head.before(1), $head.pos) : 0);
  }

  showDraft(element: HTMLElement | null, cursor: DraftCursor | null, stale = false): void {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(DRAFT_SLOT, draftWidget(state.doc, element, cursor, stale)));
  }

  /** Puts a section of the page right after a block of the text (a relationship's scenes after its drawing); it is never saved. */
  showAfter(element: HTMLElement, blockId: string | null): void {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(DRAFT_SLOT, afterBlockWidget(state.doc, element, blockId)));
  }

  /** Leaves out of sight what the page draws elsewhere: the blocks whose footnotes are `labels`. */
  showElsewhere(labels: ReadonlySet<string>): void {
    this.quietly(() => showElsewhere(this.editor, labels));
  }
}

function firstWritten(doc: ProseNode): ProseNode | null {
  let first: ProseNode | null = null;
  doc.forEach((node) => { if (!emptyLine(node)) first ??= node; });
  return first;
}

function cursorAt(block: ProseNode, offset: number): DraftCursor | null {
  const id: unknown = block.attrs[BLOCK_ID];
  return typeof id === 'string' ? { blockId: id, offset } : null;
}

/** The place right after a block: the end of its words, or 1 for one that has none to be in, as a scene break. */
function afterBlock(block: ProseNode): number {
  return Math.max(block.content.size, 1);
}
