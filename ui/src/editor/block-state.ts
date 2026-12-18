// The state of the blocks the author selected whole or lifted with a drag, kept in the editor's state.
import { PluginKey, type EditorState } from '@tiptap/pm/state';
import type { EditorView } from '@tiptap/pm/view';
import type { BlockRange } from './block-ops';

/** The blocks selected whole: from where the selection began to where it reaches now; and the ones lifted by a drag. */
/** Blocks, or the items of the list or the rows of the table that is block `inside`, that wear a mark. */
export type Marked = BlockRange & { inside?: number };

export interface BlockState {
  anchor: number;
  head: number;
  selected: boolean;
  lifted: Marked | null;
  /** The blocks the open menu acts on. */
  acting: Marked | null;
}

export const EMPTY: BlockState = { anchor: 0, head: 0, selected: false, lifted: null, acting: null };

/** What a transaction says about the selection of blocks. */
export type Patch = Partial<BlockState>;

export const BLOCKS_KEY = new PluginKey<BlockState>('vivarium-blocks');

/** The blocks selected whole, when the author selected some. */
export function selectedRange(state: EditorState): BlockRange | null {
  const found = BLOCKS_KEY.getState(state);
  if (!found?.selected) return null;
  return { from: Math.min(found.anchor, found.head), to: Math.max(found.anchor, found.head) };
}

/** The blocks lifted by a drag now. */
export function liftedRange(state: EditorState): Marked | null {
  return BLOCKS_KEY.getState(state)?.lifted ?? null;
}

/** The blocks the open menu acts on. */
export function actingRange(state: EditorState): Marked | null {
  return BLOCKS_KEY.getState(state)?.acting ?? null;
}

/** Says which blocks are selected whole or lifted; the document stays as it is. */
export function patchBlocks(view: EditorView, patch: Patch): void {
  view.dispatch(view.state.tr.setMeta(BLOCKS_KEY, patch));
}

