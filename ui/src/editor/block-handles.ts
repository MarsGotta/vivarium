// Notion's handle for the editor's blocks: the state of the blocks the author selected whole, the keys that move, copy and
// take them away, and the plugin that draws the handle at the left of the block under the pointer (see block-handle-view).
import { Extension } from '@tiptap/core';
import { Plugin, Selection, type EditorState } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import { type BlockRange, currentIndex, duplicateBlocks, hasBreak, isPinned, moveBlocks, placeAbove, placed, rangeAfterMove, removeBlocks } from './block-ops';
import { BLOCKS_KEY, type BlockState, EMPTY, type Marked, type Patch, actingRange, liftedRange, patchBlocks, selectedRange } from './block-state';
import { type HandleHooks, HandleView } from './block-handle-view';
import { currentItem, itemScope } from './item-ops';
import { menuPossible } from './insert-menu';

/** The first block the author can select: the marker of the first scene stays out of reach. */
function firstSelectable(state: EditorState): number {
  const first = state.doc.firstChild;
  return first && isPinned(first, 0) ? 1 : 0;
}

/** The range the keys act on: the blocks selected whole, or the block the caret is in. */
function acting(state: EditorState): BlockRange {
  return selectedRange(state) ?? { from: currentIndex(state), to: currentIndex(state) };
}

/** Moves the list item or table row the caret is in one place up or down within its list or table. */
function moveItem(view: EditorView, at: { block: number; item: number }, direction: -1 | 1): boolean {
  const tr = itemScope(view.state.doc, at.block)?.move(view.state, { from: at.item, to: at.item }, direction < 0 ? at.item - 1 : at.item + 2);
  if (tr) view.dispatch(tr);
  return true;
}

/** Moves the blocks one place up or down, and goes on holding them selected when they were. */
function moveBy(view: EditorView, direction: -1 | 1): boolean {
  const inItem = selectedRange(view.state) ? null : currentItem(view.state);
  if (inItem) return moveItem(view, inItem, direction);
  const range = acting(view.state);
  const to = direction < 0 ? placeAbove(view.state.doc, range) : range.to + 2;
  const tr = moveBlocks(view.state, range, to);
  if (!tr) return true;
  if (selectedRange(view.state)) {
    const next = rangeAfterMove(view.state.doc, range, to);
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

/** Whether a menu, a popover or a dialog is on screen: Esc is theirs to close, and no block is selected by it. */
function overlayOpen(): boolean {
  const found = document.querySelectorAll('ki-menu[open], dialog[open], [role="dialog"], [role="menu"], [role="listbox"], [popover]:popover-open');
  return [...found].some((element) => element.getClientRects().length > 0);
}

/** Esc: selects the block the caret is in; another Esc lets go. */
function escape(view: EditorView, hooks: HandleHooks): boolean {
  if (menuPossible(view.state) || hooks.escapeBusy() || overlayOpen()) return false;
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

/** Backspace or Delete with blocks selected: a scene break is taken away on its own, by joining its scenes, so a selection that holds one leaves it alone. */
function removeSelected(view: EditorView, range: BlockRange, hooks: HandleHooks): boolean {
  const tr = hasBreak(view.state.doc, range) && hooks.hasScenes() ? null : removeBlocks(view.state, range);
  if (tr) view.dispatch(tr);
  return true;
}

/** Typing lets go of the blocks and goes on in the text. */
function typed(view: EditorView, event: KeyboardEvent): boolean {
  if (event.key.length === 1 && !event.metaKey && !event.ctrlKey) patchBlocks(view, { selected: false });
  return false;
}

/** The keys that mean something while whole blocks are selected. */
function selectedKeys(view: EditorView, event: KeyboardEvent, range: BlockRange, hooks: HandleHooks): boolean {
  switch (event.key) {
    case 'ArrowUp': return arrow(view, -1, event.shiftKey);
    case 'ArrowDown': return arrow(view, 1, event.shiftKey);
    case 'Backspace':
    case 'Delete': return removeSelected(view, range, hooks);
    case 'Enter': return leave(view, range);
    default: return typed(view, event);
  }
}

/** Whether the key is the one that moves a block: Option with an up or down arrow. */
function isMove(event: KeyboardEvent): boolean {
  return event.altKey && !event.metaKey && !event.shiftKey && !event.ctrlKey && (event.key === 'ArrowUp' || event.key === 'ArrowDown');
}

/** Whether the key is Cmd+D, which copies. */
function isCopy(event: KeyboardEvent): boolean {
  // Only Cmd+D: Ctrl+D is the Mac's delete of the next character.
  return event.metaKey && !event.shiftKey && !event.altKey && event.key.toLowerCase() === 'd';
}

function onKeyDown(view: EditorView, event: KeyboardEvent, hooks: HandleHooks): boolean {
  if (!view.editable || event.isComposing) return false;
  if (isMove(event)) return moveBy(view, event.key === 'ArrowUp' ? -1 : 1);
  if (isCopy(event)) return duplicate(view);
  if (event.key === 'Escape') return escape(view, hooks);
  const range = selectedRange(view.state);
  return range ? selectedKeys(view, event, range, hooks) : false;
}

/** Marks the blocks of a level, or the items inside one block, that a mark names. */
function mark(marks: Decoration[], doc: EditorState['doc'], named: Marked | null, className: string): void {
  if (!named) return;
  const apply = (parent: typeof doc, base: number, skip: number): void => {
    parent.forEach((node, offset, index) => {
      if (index - skip >= named.from && index - skip <= named.to) marks.push(Decoration.node(base + offset, base + offset + node.nodeSize, { class: className }));
    });
  };
  if (named.inside === undefined) {
    apply(doc, 0, 0);
    return;
  }
  const block = placed(doc)[named.inside];
  if (block) apply(block.node, block.pos + 1, block.node.type.name === 'table' ? 1 : 0);
}

/** The marks the blocks wear: the ones selected whole, the ones the open menu acts on and the ones lifted by a drag. */
function decorations(state: EditorState): DecorationSet {
  const selected = selectedRange(state);
  const lifted = liftedRange(state);
  const acting = actingRange(state);
  if (!selected && !lifted && !acting) return DecorationSet.empty;
  const marks: Decoration[] = [];
  mark(marks, state.doc, selected, 'vv-block-selected');
  mark(marks, state.doc, acting, 'vv-block-acting');
  mark(marks, state.doc, lifted, 'vv-block-lifted');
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
    return { enabled: true, lockedWhy: () => null, hasScenes: () => false, removeBreak: () => undefined, escapeBusy: () => false };
  },
  addProseMirrorPlugins() {
    const { enabled, ...hooks } = this.options;
    if (!enabled) return [];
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
        props: { handleKeyDown: (view, event) => onKeyDown(view, event, hooks), decorations },
        view: (view) => new HandleView(view, hooks),
      }),
    ];
  },
});
