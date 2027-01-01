// Plain TypeScript, no framework: a paragraph a view adds to its document.
import type { Block } from '../../engine/bindings';

/** A paragraph that does not exist yet («Añadir»): where it goes, and the text it starts with. */
export interface NewParagraph {
  /** The block it goes after, or null for the end of the text. */
  after: string | null;
  /** What the small editor starts with; it is saved only when the author wrote something beyond it. */
  start: Block;
}
