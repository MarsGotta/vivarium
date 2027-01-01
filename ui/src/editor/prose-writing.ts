// What a screen writes where she is, from its own buttons and keys: a block, a link, a quote, dictated words and the marks on
// what is selected. Each is an edit of hers, saved and undone as typing is.
import type { Editor } from '@tiptap/core';
import { BLOCK_ID, FIXED } from '../rules/writing/blocks';
import { joinDictation } from '../rules/language/dictation';
import type { InsertId } from '../rules/writing/insert';
import { newBlockId } from '../rules/ids';
import { inLines } from './ends-here';
import { type InsertHooks, insertBlock, runInsert } from './insert-run';
import { openLine } from './open-line';
import type { ProseScenes } from './prose-scenes';

export class ProseWriting {
  constructor(private readonly editor: Editor, private readonly scenes: ProseScenes) {}

  /**
   * Puts the block `id` on a line of its own, for a screen that offers the blocks outside the text (the phone): the empty line the
   * caret is on, or a new one after its block. A scene break is the line `***`, which undo takes back as any other edit.
   */
  block(id: InsertId, hooks: InsertHooks): boolean {
    if (!this.editor.isEditable || (id === 'scene' && this.scenes.breakFollowsCaret())) return false;
    openLine(this.editor);
    if (id === 'scene') insertBlock(this.editor, this.editor.schema.nodes[FIXED]!.create({ [BLOCK_ID]: newBlockId(), text: '***', rule: true }), 'after');
    else runInsert(this.editor, id, hooks);
    return true;
  }

  /** A link with these words where the caret is, to what `href` names: what «Enlazar a una parte» writes. */
  link(label: string, href: string): boolean {
    if (!this.editor.isEditable) return false;
    return this.editor.chain().focus().insertContent({ type: 'text', text: label, marks: [{ type: 'link', attrs: { href } }] }).unsetMark('link').run();
  }

  /** Writes dictated text at the caret, in place of the selection: an edit like typing, which saves the same way. The keyboard stays where it is. */
  dictation(text: string): boolean {
    if (!this.editor.isEditable) return false;
    const { from, to } = this.editor.state.selection;
    const before = this.editor.state.doc.textBetween(Math.max(0, from - 1), from, '\n', '\n');
    const joined = joinDictation(before, text);
    if (!joined) return false;
    return this.editor.chain().insertContentAt({ from, to }, joined).scrollIntoView().run();
  }

  /**
   * Puts a quote with its source below it after the block the caret is in, so no sentence is split; an empty paragraph
   * gives way to it.
   */
  quote(words: string, source: string, href: string): boolean {
    if (!this.editor.isEditable) return false;
    const { $from } = this.editor.state.selection;
    const top = $from.depth ? $from.node(1) : null;
    const empty = top?.type.name === 'paragraph' && !top.content.size;
    const at = empty ? { from: $from.before(1), to: $from.after(1) } : { from: $from.depth ? $from.after(1) : $from.pos, to: $from.depth ? $from.after(1) : $from.pos };
    const paragraph = (content: object): object => ({ type: 'paragraph', content: [content] });
    const content = [paragraph({ type: 'text', text: words }), paragraph({ type: 'text', text: source, marks: [{ type: 'link', attrs: { href } }] })];
    return this.editor.chain().focus().insertContentAt(at, { type: 'blockquote', content }).run();
  }

  /** Whether ↵ is the next line where the caret stands, in a paragraph written in its place, and not its end. */
  inLines(): boolean {
    return inLines(this.editor.state);
  }

  /** Bold or italic on the selection, as the shortcuts do, leaving the selection where it is. */
  toggleMark(mark: 'bold' | 'italic'): void {
    const chain = this.editor.chain();
    (mark === 'bold' ? chain.toggleBold() : chain.toggleItalic()).run();
  }

  /** The bulleted list on the selection, or out of it. */
  toggleList(): void {
    this.editor.chain().focus().toggleBulletList().run();
  }

  /** Links the selection to `href`; an empty one takes the link away. */
  setLink(href: string): void {
    const chain = this.editor.chain().focus().extendMarkRange('link');
    (href ? chain.setLink({ href }) : chain.unsetLink()).run();
  }
}
