// Which block the author is writing in, past the empty lines that only the screen has.
import type { Node as ProseNode } from '@tiptap/pm/model';
import type { EditorState } from '@tiptap/pm/state';
import { PARAGRAPH } from '../rules/writing/blocks';

/** A paragraph with nothing in it: the file never holds one. */
export function emptyLine(node: ProseNode): boolean {
  return node.type.name === PARAGRAPH && node.content.size === 0;
}

/**
 * The block the caret is in or, from an empty line, the one above it. An empty line is never in the file: one the author just
 * opened has not reached it, and one that held words, as the ones the «/» menu takes, leaves it with the next save.
 */
export function writtenBlock({ doc, selection: { $head } }: EditorState): ProseNode | null {
  if (!$head.depth) return null;
  let at = $head.index(0);
  while (at > 0 && emptyLine(doc.child(at))) at -= 1;
  return doc.child(at);
}
