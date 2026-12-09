// The prose editor: TipTap with paragraphs, bold and italic, and read-only blocks. It never parses or
// serializes Markdown; it hands runs of text to the engine and takes runs back.
import { Editor } from '@tiptap/core';
import Bold from '@tiptap/extension-bold';
import Document from '@tiptap/extension-document';
import Italic from '@tiptap/extension-italic';
import Text from '@tiptap/extension-text';
import { Placeholder, UndoRedo } from '@tiptap/extensions';
import { Node as ProseNode } from '@tiptap/pm/model';
import { EditorState } from '@tiptap/pm/state';
import type { Block, BlockEdit } from '../engine/bindings';
import { type DocJson, docTexts, knownIdsOf, toDocJson, toEdits } from '../rules/blocks';
import { newBlockId } from '../rules/ids';
import { FixedBlock, IdentifiedParagraph, KeepFixedBlocks, UniqueBlockIds } from './nodes';

export interface ProseEditorOptions {
  element: HTMLElement;
  label: string;
  placeholder: string;
  /** Called when the author changes the text, never when a branch is loaded. */
  onEdit: () => void;
}

export class ProseEditor {
  private readonly editor: Editor;
  private readonly element: HTMLElement;
  private known = new Set<string>();

  constructor(options: ProseEditorOptions) {
    this.element = options.element;
    this.editor = new Editor({
      element: options.element,
      injectCSS: false,
      extensions: [
        Document,
        Text,
        IdentifiedParagraph,
        FixedBlock,
        Bold,
        Italic,
        UndoRedo,
        UniqueBlockIds,
        KeepFixedBlocks,
        Placeholder.configure({ placeholder: options.placeholder }),
      ],
      editorProps: {
        attributes: {
          class: 'vv-prose',
          'aria-label': options.label,
          'aria-multiline': 'true',
          spellcheck: 'false',
          autocorrect: 'off',
          autocapitalize: 'off',
        },
      },
      onUpdate: () => options.onEdit(),
    });
  }

  /** Takes the editor off the screen at once, so what is shown is never a branch the author has left. */
  hide(): void {
    this.element.hidden = true;
  }

  /** Puts the editor back on the screen as it was. */
  reveal(): void {
    this.element.hidden = false;
  }

  /** Shows a branch's blocks. Neither an edit nor an undo step: the history starts again. */
  load(blocks: readonly Block[]): void {
    const doc = ProseNode.fromJSON(this.editor.schema, toDocJson(blocks, newBlockId));
    const state = EditorState.create({ schema: this.editor.schema, doc, plugins: this.editor.state.plugins });
    this.editor.view.updateState(state);
    this.known = knownIdsOf(blocks);
    this.reveal();
  }

  /** The blocks as the engine saves them. */
  edits(): BlockEdit[] {
    return toEdits(this.json(), this.known, newBlockId);
  }

  /** The engine now knows these blocks. */
  acknowledge(edits: readonly BlockEdit[]): void {
    for (const edit of edits) this.known.add(edit.id ?? '');
  }

  /** The plain text of each block, to put two versions side by side. */
  texts(): string[] {
    return docTexts(this.json());
  }

  /** Puts the caret at the end of the text and takes the focus now, as the author expects of a new part. */
  focus(): void {
    this.editor.commands.focus('end');
    // TipTap gives the focus on the next animation frame, which a window that is not on screen never
    // runs: the editor takes it here as well, so the caret is where the author will type either way.
    this.editor.view.focus();
  }

  destroy(): void {
    this.editor.destroy();
  }

  private json(): DocJson {
    return this.editor.getJSON() as DocJson;
  }
}
