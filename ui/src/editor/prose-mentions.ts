// The names of roots in the text: what the engine is asked about, the links drawn over it, and the way to one of them.
import type { Editor } from '@tiptap/core';
import { DecorationSet } from '@tiptap/pm/view';
import type { Block, BlockEdit, MentionDraft, MentionParagraph, MentionRow } from '../engine/bindings';
import { FIXED } from '../rules/writing/blocks';
import { richWords } from '../rules/writing/rich';
import { hasWords, positionOfOffset, wordsOf } from './block-text';
import { MENTION_KEY, type MentionGroup, mentionBlocks, mentionDecoration, mentionDecorations, replaceMentions, undrawnBlocks } from './mention-marks';

export class ProseMentions {
  /** What each paragraph said in the file, to tell the engine only what changed since; null when nothing follows the names. */
  private readonly base: Map<string, string> | null;

  constructor(private readonly editor: Editor, followed: boolean) {
    this.base = followed ? new Map() : null;
  }

  /** The file holds these blocks now. */
  rebase(blocks: readonly (Block | BlockEdit)[]): void {
    if (!this.base) return;
    this.base.clear();
    for (const block of blocks) {
      if (block.kind === 'paragraph' && block.id) this.base.set(block.id, block.runs.map((run) => run.text).join(''));
      else if (block.kind === 'rich' && block.id) this.base.set(block.id, richWords(block.node));
    }
  }

  /** The paragraphs, headings, lists, quotes and tables, whose names the text marks. */
  blocks(): MentionParagraph[] {
    return mentionBlocks(this.editor.state.doc);
  }

  draft(branchId: string, revision: string): MentionDraft {
    const order: (string | null)[] = [];
    const changed: MentionParagraph[] = [];
    for (const paragraph of this.blocks()) {
      while (order.length < paragraph.index) order.push(null);
      order.push(paragraph.blockId);
      if (this.base?.get(paragraph.blockId) !== paragraph.text) changed.push(paragraph);
    }
    while (order.length < this.editor.state.doc.childCount) order.push(null);
    return { branchId, revision, order, changed };
  }

  goTo(row: MentionRow): void {
    this.editor.state.doc.forEach((node, pos, index) => {
      if (row.paragraph !== index) return;
      if (node.type.name === FIXED && row.formerName !== null) {
        const block = this.editor.view.nodeDOM(pos);
        if (block instanceof HTMLElement) block.scrollIntoView({ block: 'nearest' });
        return;
      }
      if (!hasWords(node)) return;
      const [start, end, whole] = mentionRange(row, wordsOf(node).text);
      if (end > wordsOf(node).text.length) return;
      this.editor.commands.setTextSelection(whole
        ? { from: positionOfOffset(node, pos, start), to: positionOfOffset(node, pos, end) }
        : positionOfOffset(node, pos, start));
      this.editor.view.focus();
      this.editor.view.dispatch(this.editor.state.tr.scrollIntoView());
    });
  }

  show(groups: readonly MentionGroup[]): void {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(MENTION_KEY, mentionDecorations(state.doc, groups)));
  }

  /** The blocks of `known` whose links the editor no longer shows, however the text came to be as it is now. */
  undrawn(known: ReadonlySet<string>): Set<string> {
    const { state } = this.editor;
    return undrawnBlocks(state.doc, MENTION_KEY.getState(state) ?? DecorationSet.empty, known);
  }

  /** Draws the links of the blocks that changed and leaves those of every other block as they are. */
  update(blocks: ReadonlySet<string>, groups: readonly MentionGroup[]): void {
    const { state, view } = this.editor;
    const current = MENTION_KEY.getState(state) ?? DecorationSet.empty;
    view.dispatch(state.tr.setMeta(MENTION_KEY, replaceMentions(state.doc, current, blocks, groups)));
  }

  focus(element: HTMLElement, key: string, active: boolean): void {
    const { state, view } = this.editor;
    const decorations = MENTION_KEY.getState(state);
    if (!decorations || !view.dom.contains(element)) return;
    const position = view.posAtDOM(element, 0);
    const marks = decorations.find(position, position, (spec) => spec['key'] === key);
    if (!marks.length) return;
    const replacement = marks.map(({ from, to }) => mentionDecoration(from, to, key, active));
    const updated = decorations.remove(marks).add(state.doc, replacement);
    view.dispatch(state.tr.setMeta(MENTION_KEY, updated));
  }
}

/** Where a mention row points in its paragraph: its own range, or, for a row that only names a sentence (a retired
 *  phrase's place), that sentence where the paragraph tells it. The last item says the range is to be selected whole. */
function mentionRange(row: MentionRow, text: string): [number, number, boolean] {
  const told = row.start === 0 && row.end === 0 && row.sentence ? text.indexOf(row.sentence) : -1;
  return told >= 0 ? [told, told + row.sentence.length, true] : [row.start, row.end, false];
}
