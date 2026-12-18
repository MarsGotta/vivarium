// The handle of a block as the author sees it: «+» and «⋮⋮» at the left of the block under the pointer, shown only when the
// pointer moves (never while she types), the grip that drags the block to another place with a drop line, and the menu the
// grip opens. It draws and listens; every change it asks for is a transaction built by block-ops.
import type { Editor } from '@tiptap/core';
import type { EditorView } from '@tiptap/pm/view';
import { Selection, type Transaction } from '@tiptap/pm/state';
import { es } from '../copy/es';
import { type BlockRange, dropIndex, duplicateBlocks, isPinned, moveBlocks, placed, removeBlocks, slashBelow } from './block-ops';
import { BLOCKS_KEY, patchBlocks, selectedRange } from './block-state';
import { HandleMenu, KINDS } from './block-handle-menu';
import { type ConvertAction, convertTo } from './slash-menu';

/** What the screen that holds the editor says about its blocks. */
export interface HandleHooks {
  /** Why the blocks cannot be touched now (the text is protected), or null when they can. */
  lockedWhy: () => string | null;
  /** The kinds a block can be turned into from its menu: a part's prose keeps its own (text, quote), a document or a root every one. */
  convertKinds: () => ConvertAction[];
}

/** How far the pointer must go before a press on the grip is a drag and not a click. */
const DRAG_FROM = 4;
/** How far from the edge of the text's area the pointer starts to scroll it, and how much it scrolls each frame. */
const SCROLL_EDGE = 48;
const SCROLL_STEP = 14;
/** Where the handle sits, to the left of the text. */
const HANDLE_WIDTH = 52;
const HANDLE_GAP = 8;
const HANDLE_HEIGHT = 24;

let counter = 0;

/** The nearest box around `element` that scrolls the text. */
function scrollBox(element: HTMLElement): HTMLElement | null {
  for (let box = element.parentElement; box; box = box.parentElement) {
    const { overflowY } = getComputedStyle(box);
    if (overflowY === 'auto' || overflowY === 'scroll') return box;
  }
  return null;
}

function icon(name: string): HTMLElement {
  const glyph = document.createElement('ki-icon');
  glyph.setAttribute('name', name);
  glyph.setAttribute('size', 'sm');
  return glyph;
}

function button(className: string, label: string, name: string): HTMLButtonElement {
  const made = document.createElement('button');
  made.type = 'button';
  made.className = className;
  made.setAttribute('aria-label', label);
  made.title = label;
  made.append(icon(name));
  return made;
}

/** A press on the grip that may become a drag. */
interface Press {
  x: number;
  y: number;
  range: BlockRange;
  dragging: boolean;
  /** Where the block would land: the index of the block it goes before. */
  to: number | null;
}

export class HandleView {
  private readonly copy = es.blocks;
  private readonly host: HTMLElement;
  private readonly box = document.createElement('div');
  private readonly add = button('vv-handle-add', es.blocks.add, 'plus');
  private readonly grip = button('vv-handle-grip', es.blocks.grip, 'grip-vertical');
  private readonly lock = document.createElement('span');
  private readonly line = document.createElement('div');
  private readonly menu: HandleMenu;
  private readonly scroller: HTMLElement | null;
  private index: number | null = null;
  private typing = false;
  private last = { x: -1, y: -1 };
  private press: Press | null = null;
  private frame = 0;
  private readonly off: (() => void)[] = [];

  constructor(
    private readonly view: EditorView,
    private readonly hooks: HandleHooks,
    private readonly editor: Editor,
  ) {
    this.host = view.dom.parentElement ?? view.dom;
    this.scroller = scrollBox(view.dom);
    counter += 1;
    this.grip.id = `vv-block-grip-${counter}`;
    this.grip.setAttribute('aria-haspopup', 'menu');
    this.box.className = 'vv-handle';
    this.box.hidden = true;
    this.lock.className = 'vv-handle-lock';
    this.lock.append(icon('lock'));
    this.box.append(this.add, this.grip, this.lock);
    this.line.className = 'vv-block-drop';
    this.line.hidden = true;
    this.menu = new HandleMenu(this.grip.id, this.hooks, (action) => this.choose(action), () => this.menuClosed());
    this.host.classList.add('vv-blocks-host');
    this.host.append(this.box, this.line, this.menu.element);
    this.listen();
  }

  private listen(): void {
    const on = <E extends Event>(target: EventTarget, type: string, handler: (event: E) => void): void => {
      target.addEventListener(type, handler as EventListener);
      this.off.push(() => target.removeEventListener(type, handler as EventListener));
    };
    const area = this.scroller ?? this.host;
    on<PointerEvent>(area, 'pointermove', (event) => this.moved(event));
    on(area, 'pointerleave', () => this.left());
    on<KeyboardEvent>(this.view.dom, 'keydown', (event) => this.keyed(event));
    on<InputEvent>(this.view.dom, 'beforeinput', () => this.writing());
    on<PointerEvent>(this.add, 'pointerdown', (event) => event.preventDefault());
    on(this.add, 'click', () => this.insertBelow());
    on<PointerEvent>(this.grip, 'pointerdown', (event) => this.pressed(event));
    on<KeyboardEvent>(this.grip, 'keydown', (event) => this.gripKey(event));
    on(this.grip, 'click', (event) => {
      // A click from the keyboard opens the menu; a pointer's click was already handled when the press ended.
      if ((event as MouseEvent).detail === 0) this.openMenu();
    });
  }

  /** Whether the pointer or the keyboard is on the handle or its menu: it stays where it is. */
  private held(): boolean {
    return this.menu.isOpen() || this.press !== null || this.box.matches(':focus-within');
  }

  private moved(event: PointerEvent): void {
    const far = Math.abs(event.clientX - this.last.x) + Math.abs(event.clientY - this.last.y) > 1;
    this.last = { x: event.clientX, y: event.clientY };
    if (this.press || this.menu.isOpen()) return;
    if (this.typing) {
      if (!far) return;
      this.typing = false;
      this.host.classList.remove('vv-block-typing');
    }
    const frame = this.host.getBoundingClientRect();
    const near = event.clientX >= frame.left - 90 && event.clientX <= frame.right + 12;
    if (!near && !this.box.matches(':focus-within')) {
      this.hide();
      return;
    }
    this.show(this.blockAt(event.clientY));
  }

  private left(): void {
    if (!this.held()) this.hide();
  }

  /** What the author types hides the handle until the pointer moves again. */
  private keyed(event: KeyboardEvent): void {
    const writes = (event.key.length === 1 && !event.metaKey && !event.ctrlKey) || ['Enter', 'Backspace', 'Delete'].includes(event.key);
    if (writes) this.writing();
  }

  /** The author is writing: the handle goes until the pointer moves again. */
  private writing(): void {
    if (this.press) return;
    this.typing = true;
    this.host.classList.add('vv-block-typing');
    this.hide();
  }

  /** The block whose box the height reaches or lies nearest to, when it is near enough. */
  private blockAt(y: number): number | null {
    let best: number | null = null;
    let nearest = Infinity;
    for (const [index, { node, pos }] of placed(this.view.state.doc).entries()) {
      const element = this.view.nodeDOM(pos);
      if (!(element instanceof HTMLElement) || node.nodeSize === 0) continue;
      const box = element.getBoundingClientRect();
      const distance = y < box.top ? box.top - y : y > box.bottom ? y - box.bottom : 0;
      if (distance < nearest) {
        nearest = distance;
        best = index;
      }
      if (distance === 0) break;
    }
    return nearest <= 24 ? best : null;
  }

  private show(index: number | null): void {
    if (index === null || index >= this.view.state.doc.childCount) {
      if (!this.held()) this.hide();
      return;
    }
    const why = this.view.editable ? null : this.hooks.lockedWhy();
    if (!this.handled(index, why)) {
      this.hide();
      return;
    }
    this.index = index;
    this.box.dataset['mode'] = this.view.editable ? 'edit' : 'locked';
    this.lock.title = why ?? '';
    this.box.hidden = false;
    this.place(index);
  }

  /** Whether the block has anything to show: the handle in text that can be changed, the lock in text that is protected. */
  private handled(index: number, why: string | null): boolean {
    if (!this.view.editable) return why !== null;
    return !isPinned(this.view.state.doc.child(index), index);
  }

  /** The handle's place: left of the block, level with its first line. */
  private place(index: number): void {
    const block = placed(this.view.state.doc)[index];
    const element = block ? this.view.nodeDOM(block.pos) : null;
    if (!(element instanceof HTMLElement)) {
      this.hide();
      return;
    }
    const frame = this.host.getBoundingClientRect();
    const text = this.view.dom.getBoundingClientRect();
    const box = element.getBoundingClientRect();
    const lineHeight = parseFloat(getComputedStyle(element).lineHeight);
    const first = Number.isFinite(lineHeight) ? Math.min(lineHeight, box.height) : Math.min(24, box.height);
    this.box.style.left = `${Math.round(text.left - frame.left - HANDLE_WIDTH - HANDLE_GAP)}px`;
    this.box.style.top = `${Math.round(box.top - frame.top + (first - HANDLE_HEIGHT) / 2)}px`;
  }

  hide(): void {
    this.box.hidden = true;
    this.index = null;
  }

  /** Called with every state of the editor: the handle follows its block when the text moves, and shows for the blocks selected whole. */
  update(): void {
    if (this.press?.dragging || this.menu.isOpen()) return;
    const range = selectedRange(this.view.state);
    if (range && this.view.editable) {
      this.show(range.from);
      return;
    }
    if (this.index !== null && !this.box.hidden && !this.press) this.show(this.index);
  }

  /** «+»: opens the «/» menu in a new line under the block. */
  private insertBelow(): void {
    if (this.index === null) return;
    const tr = slashBelow(this.view.state, this.index);
    if (!tr) return;
    this.view.dispatch(tr);
    this.view.focus();
  }

  /** The blocks a press on the grip acts on: the ones selected whole when the block is among them, else the block alone. */
  private rangeOfPress(): BlockRange | null {
    if (this.index === null) return null;
    const range = selectedRange(this.view.state);
    return range && this.index >= range.from && this.index <= range.to ? range : { from: this.index, to: this.index };
  }

  private pressed(event: PointerEvent): void {
    if (event.button !== 0 || !this.view.editable) return;
    event.preventDefault();
    const range = this.rangeOfPress();
    if (!range) return;
    this.press = { x: event.clientX, y: event.clientY, range, dragging: false, to: null };
    window.addEventListener('pointermove', this.onMove);
    window.addEventListener('pointerup', this.onUp);
    window.addEventListener('pointercancel', this.onCancel);
  }

  private readonly onMove = (event: PointerEvent): void => this.dragged(event);
  private readonly onUp = (): void => this.released();
  private readonly onCancel = (): void => this.cancel();

  private dragged(event: PointerEvent): void {
    const press = this.press;
    if (!press) return;
    this.last = { x: event.clientX, y: event.clientY };
    if (!press.dragging) {
      if (Math.abs(event.clientX - press.x) + Math.abs(event.clientY - press.y) < DRAG_FROM) return;
      press.dragging = true;
      this.host.classList.add('vv-block-dragging');
      this.box.hidden = true;
      patchBlocks(this.view, { lifted: press.range });
      window.addEventListener('keydown', this.onEscape, true);
    }
    press.to = this.dropAt(event.clientY, press.range);
    this.drawLine(press.to);
    this.autoScroll(event.clientY);
  }

  private readonly onEscape = (event: KeyboardEvent): void => {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    this.cancel();
  };

  /** Before which block a block dropped at this height goes (the count: after the last one); null where it cannot go. */
  private dropAt(y: number, range: BlockRange): number | null {
    const blocks = placed(this.view.state.doc);
    let to = blocks.length;
    for (const [index, { pos }] of blocks.entries()) {
      const element = this.view.nodeDOM(pos);
      if (!(element instanceof HTMLElement)) continue;
      const box = element.getBoundingClientRect();
      if (y < box.top + box.height / 2) {
        to = index;
        break;
      }
    }
    return dropIndex(this.view.state.doc, range, to);
  }

  /** The moss line between two blocks, where the dragged block would land. */
  private drawLine(to: number | null): void {
    if (to === null) {
      this.line.hidden = true;
      return;
    }
    const blocks = placed(this.view.state.doc);
    const before = blocks[to - 1];
    const after = blocks[to];
    const edge = (item: typeof before, side: 'top' | 'bottom'): number | null => {
      const element = item ? this.view.nodeDOM(item.pos) : null;
      return element instanceof HTMLElement ? element.getBoundingClientRect()[side] : null;
    };
    const top = edge(after, 'top');
    const above = edge(before, 'bottom');
    const y = top !== null && above !== null ? (top + above) / 2 : (top ?? above);
    if (y === null) return;
    const frame = this.host.getBoundingClientRect();
    const text = this.view.dom.getBoundingClientRect();
    this.line.style.top = `${Math.round(y - frame.top - 1)}px`;
    this.line.style.left = `${Math.round(text.left - frame.left)}px`;
    this.line.style.width = `${Math.round(text.width)}px`;
    this.line.hidden = false;
  }

  /** The text scrolls under a block dragged to the top or the bottom of its area. */
  private autoScroll(y: number): void {
    cancelAnimationFrame(this.frame);
    const area = this.scroller;
    if (!area || !this.press?.dragging) return;
    const box = area.getBoundingClientRect();
    const step = y < box.top + SCROLL_EDGE ? -SCROLL_STEP : y > box.bottom - SCROLL_EDGE ? SCROLL_STEP : 0;
    if (step === 0) return;
    area.scrollTop += step;
    this.frame = requestAnimationFrame(() => {
      if (this.press?.dragging) {
        this.press.to = this.dropAt(this.last.y, this.press.range);
        this.drawLine(this.press.to);
        this.autoScroll(this.last.y);
      }
    });
  }

  private released(): void {
    const press = this.press;
    if (!press) return;
    this.end();
    if (!press.dragging) {
      this.openMenu();
      return;
    }
    if (press.to !== null) this.drop(press.range, press.to);
  }

  /** Puts the blocks where they were dropped and holds them selected, as Notion does. */
  private drop(range: BlockRange, to: number): void {
    const tr = moveBlocks(this.view.state, range, to);
    if (!tr) return;
    const count = range.to - range.from + 1;
    const from = to > range.to ? to - count : to;
    tr.setMeta(BLOCKS_KEY, { anchor: from, head: from + count - 1, selected: true, lifted: null });
    this.view.dispatch(tr);
    this.view.focus();
  }

  private cancel(): void {
    if (!this.press) return;
    this.end();
  }

  /** Back to resting after a press or a drag. */
  private end(): void {
    window.removeEventListener('keydown', this.onEscape, true);
    window.removeEventListener('pointermove', this.onMove);
    window.removeEventListener('pointerup', this.onUp);
    window.removeEventListener('pointercancel', this.onCancel);
    cancelAnimationFrame(this.frame);
    const dragged = this.press?.dragging === true;
    this.press = null;
    this.line.hidden = true;
    this.host.classList.remove('vv-block-dragging');
    if (dragged) patchBlocks(this.view, { lifted: null });
  }

  /** Enter or Space on the grip open the menu; the arrows with Cmd and Shift move the block. */
  private gripKey(event: KeyboardEvent): void {
    if (event.key === 'Escape') this.view.focus();
  }

  private openMenu(): void {
    const range = this.rangeOfPress();
    if (!range) return;
    this.menu.open(this.view.state.doc, range);
    this.grip.dataset['open'] = '';
    patchBlocks(this.view, { acting: range });
  }

  /** The menu is shut: the grip and the block go back to rest. */
  private menuClosed(): void {
    delete this.grip.dataset['open'];
    if (BLOCKS_KEY.getState(this.view.state)?.acting) patchBlocks(this.view, { acting: null });
  }

  /** What the menu chose, done to the blocks it was opened for. */
  private choose(action: string): void {
    const range = this.menu.range;
    if (!range) return;
    this.menu.range = null;
    this.view.focus();
    const state = this.view.state;
    const changes: Record<string, () => Transaction | null | undefined> = {
      up: () => moveBlocks(state, range, range.from - 1),
      down: () => moveBlocks(state, range, range.to + 2),
      duplicate: () => duplicateBlocks(state, range)?.tr,
      remove: () => removeBlocks(state, range),
    };
    const tr = changes[action]?.();
    if (tr) this.view.dispatch(tr);
    else if (action in KINDS) this.convert(range, KINDS[action] as ConvertAction);
  }

  /** Turns the block into another kind, as the «/» menu does with the block the caret is in. */
  private convert(range: BlockRange, kind: ConvertAction): void {
    const target = placed(this.view.state.doc)[range.from];
    if (!target) return;
    this.view.dispatch(this.view.state.tr.setSelection(Selection.near(this.view.state.doc.resolve(target.pos + 1))));
    convertTo(this.editor, kind);
  }

  destroy(): void {
    this.end();
    for (const stop of this.off) stop();
    this.box.remove();
    this.line.remove();
    this.menu.element.remove();
    this.host.classList.remove('vv-blocks-host', 'vv-block-typing', 'vv-block-dragging');
  }
}
