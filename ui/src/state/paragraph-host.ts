import { InjectionToken } from '@angular/core';
import type { ParagraphWriter, ProseEditor } from '../editor/prose-editor';
import type { Block } from '../engine/bindings';
import type { ParagraphPlace } from '../rules/held-paragraph';

/** A paragraph open in place: the document's editor holds what is written in it, so it is saved as the document's typing is. */
export interface OpenParagraph {
  /** Hands over what the small editor holds, at each change, or null while it reads as it did when it opened. */
  write(words: readonly Block[] | null): void;
  /** Saves now. False when something could not be saved: the paragraph then stays open, with its words on the screen. */
  save(): Promise<boolean>;
  /** The small editor is gone. What was written stays in the document's editor, which saves it before anything leaves it. */
  close(): void;
}

/**
 * What a document's Vista edits one paragraph through: the editor that holds the document, hidden under the view. It keeps
 * the text and saves it as it saves typing, so a paragraph edited in place goes through the same block edits, the same
 * revision check and the same question when another program changed the file. The frame of the work's documents provides
 * it over the workspace's editor; the practice guide over its own.
 */
export interface ParagraphHost {
  /** The block as the editor holds it now, or null when the text no longer has it. */
  block(blockId: string): Block | null;
  /** Opens the paragraph at `place` to be written by `writer`, or null when the text has no such paragraph. */
  open(place: ParagraphPlace, writer: ParagraphWriter): OpenParagraph | null;
  /** Whether the text can be changed now: not locked, and no other change holds the editor. */
  editable(): boolean;
}

/** The host a view is given: the view was read apart from the editor, so it also says whether both still speak of the same blocks. */
export interface ViewParagraphs extends ParagraphHost {
  /**
   * Asked when the author presses something on a paragraph, says from then on whether the ids the view shows at that moment still
   * name the same paragraphs: they stop once the document is read again, because its blocks are numbered anew.
   */
  seen(): () => boolean;
  /** Resolves once the paragraph that is being saved to close has closed, or stayed open because it could not be saved. */
  free(): Promise<void>;
}

/** A paragraph that does not exist yet («Añadir»): where it goes, and the text it starts with. */
export interface NewParagraph {
  /** The block it goes after, or null for the end of the text. */
  after: string | null;
  /** What the small editor starts with; it is saved only when the author wrote something beyond it. */
  start: Block;
}

export const PARAGRAPH_HOST = new InjectionToken<ViewParagraphs>('vv.paragraphHost');

/** The paragraph at `place` of a document's own editor, saved by `save`: what every host opens. */
export function openInEditor(editor: DocumentEditor | null, place: ParagraphPlace, writer: ParagraphWriter, save: () => Promise<boolean>): OpenParagraph | null {
  if (!editor?.openParagraph(place, writer)) return null;
  return { write: (words) => editor.writeParagraph(words), save, close: () => editor.closeParagraph() };
}

/** What a host asks of the document's editor. */
type DocumentEditor = Pick<ProseEditor, 'openParagraph' | 'writeParagraph' | 'closeParagraph'>;
