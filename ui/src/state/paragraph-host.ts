import { InjectionToken } from '@angular/core';
import type { Block } from '../engine/bindings';

/**
 * What a document's Vista edits one paragraph through: the editor that holds the document, hidden under the view. It keeps
 * the text and saves it as it saves typing, so a paragraph edited in place goes through the same block edits, the same
 * revision check and the same question when another program changed the file. The frame of the work's documents provides
 * it over the workspace's editor; the practice guide over its own.
 */
export interface ParagraphHost {
  /** The block as the editor holds it now, or null when the text no longer has it. */
  block(blockId: string): Block | null;
  /**
   * Puts `blocks` in place of the block `replace`, or after the block `after` (at the end with null) for a new paragraph,
   * and saves at once. Resolves with whether the text was saved; when another program changed the file, the workspace asks
   * which version to keep and nothing typed is lost.
   */
  put(blocks: readonly Block[], at: { replace: string } | { after: string | null }): Promise<boolean>;
  /** Whether the text can be changed now: not locked, and no other change holds the editor. */
  editable(): boolean;
}

/** A paragraph that does not exist yet («Añadir»): where it goes, and the text it starts with. */
export interface NewParagraph {
  /** The block it goes after, or null for the end of the text. */
  after: string | null;
  /** What the small editor starts with; it is saved only when the author wrote something beyond it. */
  start: Block;
}

export const PARAGRAPH_HOST = new InjectionToken<ParagraphHost>('vv.paragraphHost');
