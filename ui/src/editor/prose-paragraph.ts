// The paragraph written where a document's Vista draws it: what the small editor holds is an edit of this document at once,
// and it is found again each time the document is read. Plain TypeScript over ProseMirror; no Angular.
import type { Editor } from '@tiptap/core';
import { Node as ProseNode } from '@tiptap/pm/model';
import type { Block, BlockEdit } from '../engine/bindings';
import { BLOCK_ID, blockKey, blockOfEdit, toDocJson } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { HeldParagraph, type ParagraphChange, type ParagraphPlace } from '../rules/writing/held-paragraph';

/** The small editor in which a paragraph of this document is being written, in the document's Vista. */
export interface ParagraphWriter {
  /** The document can, or cannot, be typed into now: neither can the paragraph. */
  editable: (on: boolean) => void;
  /** The paragraph is no longer in the document, or its place is not sure: there is nothing to write it into. */
  lost: () => void;
}

/** What the paragraph asks of the editor that holds the whole document. */
export interface WholeText {
  /** Every block as the editor holds it now. */
  blocks: () => Block[];
  /** The blocks as the engine saves them. */
  edits: () => BlockEdit[];
  /** The blocks as the file held them when they were read or last saved. */
  inFile: () => readonly (Block | BlockEdit)[];
}

export class ProseParagraph {
  private current: { held: HeldParagraph; writer: ParagraphWriter } | null = null;

  constructor(private readonly editor: Editor, private readonly text: WholeText) {}

  /** Opens the paragraph at `place` to be written in the small editor. False when the text has no such block, or another one is open. */
  open(place: ParagraphPlace, writer: ParagraphWriter): boolean {
    const held = this.current ? null : HeldParagraph.at(this.text.blocks(), place, newBlockId);
    if (held) this.current = { held, writer };
    return held !== null;
  }

  /** What the small editor holds now, or null while it reads as it did when it opened. */
  write(words: readonly Block[] | null): void {
    this.change(this.current?.held.write(words) ?? null);
  }

  /** The small editor closed: what it wrote is the document's. */
  close(): void {
    this.current = null;
  }

  /** The author let what she wrote go: the small editor closes with it. */
  letGo(): void {
    const writer = this.current?.writer;
    this.current = null;
    writer?.lost();
  }

  /** Whether the author wrote something in the paragraph that is open in the Vista. */
  written(): boolean {
    return this.current?.held.written ?? false;
  }

  /**
   * Whether the paragraph open in the Vista is all that this document has over the file, and has one sure place in `blocks`,
   * what the file holds since another program changed it: its words can go there with no question.
   */
  fits(blocks: readonly Block[]): boolean {
    const held = this.current?.held;
    if (!held?.fits(blocks)) return false;
    const rest = (all: readonly (Block | BlockEdit)[]): string => JSON.stringify(all.flatMap((one) => {
      if (one.kind === 'removed') return [one.id];
      const block = blockOfEdit(one, newBlockId);
      return block && !held.owns(block.id) ? [block.id, blockKey(block)] : [];
    }));
    return rest(this.text.edits()) === rest(this.text.inFile());
  }

  /** The document was read again: the open paragraph is found in it by what it said, and gets what was written over it back. */
  follow(blocks: readonly Block[]): void {
    const held = this.current?.held;
    if (!held) return;
    if (held.follow(blocks)) this.change(held.again());
    else this.letGo();
  }

  /** The file holds these edits. */
  saved(edits: readonly BlockEdit[]): void {
    this.current?.held.wasSaved(edits);
  }

  editable(on: boolean): void {
    this.current?.writer.editable(on);
  }

  private change(change: ParagraphChange | null): void {
    if (!change) return;
    const { state, view } = this.editor;
    const at = changeRange(state.doc, change);
    if (!at) return;
    if (!change.blocks.length) {
      view.dispatch(state.tr.delete(at.from, at.to));
      return;
    }
    const content = ProseNode.fromJSON(this.editor.schema, toDocJson(change.blocks, newBlockId)).content;
    view.dispatch(state.tr.replaceWith(at.from, at.to, content));
  }
}

/** Where the top-level block with this id stands in the document, or null. */
function blockRange(doc: ProseNode, blockId: string): { from: number; to: number } | null {
  let found: { from: number; to: number } | null = null;
  doc.forEach((node, offset) => {
    if (!found && node.attrs[BLOCK_ID] === blockId) found = { from: offset, to: offset + node.nodeSize };
  });
  return found;
}

/** Where a change to the paragraph written in the Vista goes in the document: over the blocks it had, or after the one it follows. */
function changeRange(doc: ProseNode, change: ParagraphChange): { from: number; to: number } | null {
  const { before, replaced } = change;
  if (replaced.length > 0) {
    const [first, last] = [replaced[0], replaced.at(-1)].map((id) => blockRange(doc, id ?? ''));
    return first && last ? { from: first.from, to: last.to } : null;
  }
  const at = before === 'start' ? 0 : before === 'end' ? doc.content.size : blockRange(doc, before.id)?.to;
  return at === undefined ? null : { from: at, to: at };
}
