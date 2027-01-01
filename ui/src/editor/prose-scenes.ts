// The scenes of a part in the text: where a new one would start, which blocks have words, and the way to a divider.
import type { Editor } from '@tiptap/core';
import { TextSelection } from '@tiptap/pm/state';
import { BLOCK_ID, FIXED, PARAGRAPH } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { emptyLine, writtenBlock } from './written-block';

export class ProseScenes {
  constructor(private readonly editor: Editor, private readonly element: HTMLElement, private readonly quietly: (edit: () => void) => void) {}

  /** The block the cursor is in, when it is one the author writes in: where «Nueva escena» starts a scene after. */
  caretBlockId(): string | null {
    const block = writtenBlock(this.editor.state);
    const id: unknown = block?.attrs[BLOCK_ID];
    return block && block.type.name !== FIXED && !emptyLine(block) && typeof id === 'string' ? id : null;
  }

  /** The blocks as the text has them now, in order, and whether the author writes in each. */
  blockOrder(): { id: string; written: boolean }[] {
    const order: { id: string; written: boolean }[] = [];
    this.editor.state.doc.forEach((node) => order.push({ id: String(node.attrs[BLOCK_ID]), written: node.type.name !== FIXED && !emptyLine(node) }));
    return order;
  }

  /**
   * Puts the caret in an empty line under the scene break `blockId`, which the engine has just written, for the author to go on
   * in the new scene. The line is no edit and no step to undo until there are words in it.
   */
  goOnUnder(blockId: string): void {
    const { state, view } = this.editor;
    let under = -1;
    state.doc.forEach((node, at) => { if (node.attrs[BLOCK_ID] === blockId) under = at + node.nodeSize; });
    if (under < 0) return;
    const next = state.doc.nodeAt(under);
    const tr = state.tr;
    if (!next || !emptyLine(next)) tr.insert(under, state.schema.nodes[PARAGRAPH]!.create({ [BLOCK_ID]: newBlockId() }));
    this.quietly(() => view.dispatch(tr.setSelection(TextSelection.create(tr.doc, under + 1)).setMeta('addToHistory', false).scrollIntoView()));
    view.focus();
  }

  /** Whether a scene break stands right after the block the cursor is in: a second one would touch it. */
  breakFollowsCaret(): boolean {
    const { $head } = this.editor.state.selection;
    if (!$head.depth) return false;
    const { doc } = this.editor.state;
    let at = $head.index(0) + 1;
    while (at < doc.childCount && emptyLine(doc.child(at))) at += 1;
    const next = doc.maybeChild(at);
    return next?.type.name === FIXED && next.attrs['rule'] === true;
  }

  /** Scrolls the divider of a scene into view; the first scene has its place at the top of the text. */
  reveal(index: number): void {
    const divider = this.element.querySelector<HTMLElement>(`.vv-scene[data-scene="${index}"]`);
    (divider ?? this.element).scrollIntoView({ block: 'start' });
  }
}
