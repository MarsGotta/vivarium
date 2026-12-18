// Notion's handle for the editor's blocks: the state of the blocks the author selected whole, the keys that move, copy and
// take them away, and the plugin that draws the handle at the left of the block under the pointer (see block-handle-view).
import { Extension } from '@tiptap/core';
import { Plugin, Selection, type EditorState } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import { type BlockRange, currentIndex, duplicateBlocks, isPinned, moveBlocks, placed, rangeAfterMove, removeBlocks } from './block-ops';
import { BLOCKS_KEY, type BlockState, EMPTY, type Patch, actingRange, liftedRange, patchBlocks, selectedRange } from './block-state';
import { type HandleHooks, HandleView } from './block-handle-view';
import { slashAt } from './slash-menu';

/** The first block the author can select: the marker of the first scene stays out of reach. */
function firstSelectable(state: EditorState): number {
  const first = state.doc.firstChild;
  return first && isPinned(first, 0) ? 1 : 0;
}

/** The range the keys act on: the blocks selected whole, or the block the caret is in. */
function acting(state: EditorState): BlockRange {
  return selectedRange(state) ?? { from: currentIndex(state), to: currentIndex(state) };
}

/** Moves the blocks one place up or down, and goes on holding them selected when they were. */
function moveBy(view: EditorView, direction: -1 | 1): boolean {
  const range = acting(view.state);
  const to = direction < 0 ? range.from - 1 : range.to + 2;
  const tr = moveBlocks(view.state, range, to);
  if (!tr) return true;
  if (selectedRange(view.state)) {
    const next = rangeAfterMove(range, to);
    tr.setMeta(BLOCKS_KEY, { anchor: next.from, head: next.to, selected: true } satisfies Patch);
  }
  view.dispatch(tr);
  return true;
}

/** Puts a copy of the blocks after them, and holds the copy selected when the blocks were. */
function duplicate(view: EditorView): boolean {
  const copy = duplicateBlocks(view.state, acting(view.state));
  if (!copy) return true;
  if (selectedRange(view.state)) copy.tr.setMeta(BLOCKS_KEY, { anchor: copy.range.from, head: copy.range.to, selected: true } satisfies Patch);
  view.dispatch(copy.tr);
  return true;
}

/** Esc: selects the block the caret is in; another Esc lets go. */
function escape(view: EditorView): boolean {
  if (slashAt(view.state)) return false;
  if (selectedRange(view.state)) {
    patchBlocks(view, { selected: false });
    return true;
  }
  const at = currentIndex(view.state);
  if (at < firstSelectable(view.state)) return false;
  patchBlocks(view, { anchor: at, head: at, selected: true });
  return true;
}

/** An arrow with blocks selected: Shift extends the selection, the plain arrow moves it. */
function arrow(view: EditorView, direction: -1 | 1, extend: boolean): boolean {
  const found = BLOCKS_KEY.getState(view.state) ?? EMPTY;
  const head = Math.max(firstSelectable(view.state), Math.min(view.state.doc.childCount - 1, found.head + direction));
  patchBlocks(view, { head, anchor: extend ? found.anchor : head });
  return true;
}

/** Enter with blocks selected goes back to the text, at the start of the first one. */
function leave(view: EditorView, range: BlockRange): boolean {
  const block = placed(view.state.doc)[range.from];
  if (!block) return false;
  const tr = view.state.tr.setSelection(Selection.near(view.state.doc.resolve(block.pos + 1)));
  view.dispatch(tr.scrollIntoView());
  return true;
}

/** The keys that mean something while whole blocks are selected. */
function selectedKeys(view: EditorView, event: KeyboardEvent, range: BlockRange): boolean {
  switch (event.key) {
    case 'ArrowUp': return arrow(view, -1, event.shiftKey);
    case 'ArrowDown': return arrow(view, 1, event.shiftKey);
    case 'Backspace':
    case 'Delete': {
      const tr = removeBlocks(view.state, range);
      if (tr) view.dispatch(tr);
      return true;
    }
    case 'Enter': return leave(view, range);
    default:
      // Typing lets go of the blocks and goes on in the text.
      if (event.key.length === 1 && !event.metaKey && !event.ctrlKey) patchBlocks(view, { selected: false });
      return false;
  }
}

/** Whether the key is the one that moves a block: Cmd+Shift with an up or down arrow. */
function isMove(event: KeyboardEvent): boolean {
  return (event.metaKey || event.ctrlKey) && event.shiftKey && !event.altKey && (event.key === 'ArrowUp' || event.key === 'ArrowDown');
}

/** Whether the key is Cmd+D, which copies. */
function isCopy(event: KeyboardEvent): boolean {
  return (event.metaKey || event.ctrlKey) && !event.shiftKey && !event.altKey && event.key.toLowerCase() === 'd';
}

function onKeyDown(view: EditorView, event: KeyboardEvent): boolean {
  if (!view.editable || event.isComposing) return false;
  if (isMove(event)) return moveBy(view, event.key === 'ArrowUp' ? -1 : 1);
  if (isCopy(event)) return duplicate(view);
  if (event.key === 'Escape') return escape(view);
  const range = selectedRange(view.state);
  return range ? selectedKeys(view, event, range) : false;
}

/** The marks the blocks wear: the ones selected whole and the ones lifted by a drag. */
function decorations(state: EditorState): DecorationSet {
  const range = selectedRange(state);
  const lifted = liftedRange(state);
  const acting = actingRange(state);
  if (!range && !lifted && !acting) return DecorationSet.empty;
  const marks: Decoration[] = [];
  state.doc.forEach((node, pos, index) => {
    const end = pos + node.nodeSize;
    if (range && index >= range.from && index <= range.to) marks.push(Decoration.node(pos, end, { class: 'vv-block-selected' }));
    if (acting && index >= acting.from && index <= acting.to) marks.push(Decoration.node(pos, end, { class: 'vv-block-acting' }));
    if (lifted && index >= lifted.from && index <= lifted.to) marks.push(Decoration.node(pos, end, { class: 'vv-block-lifted' }));
  });
  return DecorationSet.create(state.doc, marks);
}

export interface BlockHandlesOptions extends HandleHooks {
  /** Whether the handle is drawn at all: a draft's few paragraphs have none. */
  enabled: boolean;
}

export const BlockHandles = Extension.create<BlockHandlesOptions>({
  name: 'blockHandles',
  priority: 1100,
  addOptions() {
    return { enabled: true, lockedWhy: () => null, convertKinds: () => [] };
  },
  addProseMirrorPlugins() {
    const { enabled, ...hooks } = this.options;
    if (!enabled) return [];
    const editor = this.editor;
    return [
      new Plugin<BlockState>({
        key: BLOCKS_KEY,
        state: {
          init: () => EMPTY,
          apply: (tr, previous) => {
            const patch = tr.getMeta(BLOCKS_KEY) as Patch | undefined;
            if (patch) return { ...previous, ...patch };
            return tr.docChanged || tr.selectionSet ? EMPTY : previous;
          },
        },
        props: { handleKeyDown: onKeyDown, decorations },
        view: (view) => new HandleView(view, hooks, editor),
      }),
    ];
  },
});
