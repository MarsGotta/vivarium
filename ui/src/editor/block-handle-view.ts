// The handle of a block as the author sees it: «+» and «⋮⋮» at the left of the block under the pointer, shown only when the
// pointer moves (never while she types), the grip that drags the block to another place with a drop line, and the menu the
// grip opens. It draws and listens; every change it asks for is a transaction built by block-ops.
import { type RootSelection, wholeBlock } from './root-marks';
import type { EditorView } from '@tiptap/pm/view';
import { Selection, TextSelection, type Transaction } from '@tiptap/pm/state';
import { es } from '../copy/es';
import { type BlockRange, hasBreak, isPinned, placeAbove, placed, rangeAfterMove, removeBlocks, slashBelow } from './block-ops';
import { type Scope, blockScope, itemScope } from './item-ops';
import { BLOCK_ID, FIXED } from '../rules/writing/blocks';
import { isSceneMarker } from '../rules/writing/scenes';
import { BLOCKS_KEY, patchBlocks, selectedRange } from './block-state';
import { HandleMenu, formOf } from './block-handle-menu';
import { type Form, convertBlock } from './block-convert';
import { toggleRelease } from './work-marks';

/** What the screen that holds the editor says about its blocks. */
export interface HandleHooks {
  /** Why the blocks cannot be touched now (the text is protected), or null when they can. */
  lockedWhy: () => string | null;
  /** Comments on the words that are selected, where the text takes comments. */
  comment?: () => void;
  /** Whether only the text goes out, in a text whose blocks say what is released; null elsewhere. */
  release?: () => boolean | null;
  /** Whether the screen that holds the editor has something that uses Esc now (focus mode, a popover of its own). */
  escapeBusy: () => boolean;
  /** Whether the part holds scenes: a scene break is then taken away by joining its scenes, not by deleting a block. */
  hasScenes: () => boolean;
  /** Takes away the scene break with this id by joining its two scenes. */
  removeBreak: (blockId: string) => void;
  /** «Añadir a una raíz» with the words of the blocks, or the whole block. */
  addToRoot?: (selection: RootSelection) => void;
  /** A block dragged onto a row of the navigator: whether the part or document `to` takes it, and what is done when it is dropped there. */
  across?: { accepts: (to: string) => boolean; move: (to: string, blockIds: string[]) => void };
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
  /** The row of the navigator the pointer is over, when the blocks would go to that part or document. */
  across: HTMLElement | null;
}

export class HandleView {
  private readonly host: HTMLElement;
  private readonly box = document.createElement('div');
  private readonly add = button('vv-handle-add', es.blocks.add, 'plus');
  private readonly grip = button('vv-handle-grip', es.blocks.grip, 'grip-vertical');
  private readonly lock = document.createElement('span');
  private readonly line = document.createElement('div');
  private readonly menu: HandleMenu;
  private readonly scroller: HTMLElement | null;
  private index: number | null = null;
  /** The item of the list, or the row of the table, the handle is for; null when it is for the whole block. */
  private item: number | null = null;
  /** A drag from the left margin that is selecting blocks. */
  private marquee: { anchor: number } | null = null;
  private typing = false;
  private last = { x: -1, y: -1 };
  private press: Press | null = null;
  private frame = 0;
  private readonly off: (() => void)[] = [];

  constructor(
    private readonly view: EditorView,
    private readonly hooks: HandleHooks,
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
    on<PointerEvent>(area, 'pointerdown', (event) => this.marginPressed(event));
    on<KeyboardEvent>(this.view.dom, 'keydown', (event) => this.keyed(event));
    on<InputEvent>(this.view.dom, 'beforeinput', () => this.writing());
    on<PointerEvent>(this.add, 'pointerdown', (event) => event.preventDefault());
    on(this.add, 'click', () => this.insertBelow());
    on<PointerEvent>(this.grip, 'pointerdown', (event) => this.pressed(event));
    // The grip is the menu's anchor: the menu opens by its own click or key, and the blocks it acts on are set just before, by whichever opens it.
    window.addEventListener('keydown', this.onGripKey, true);
    this.off.push(() => window.removeEventListener('keydown', this.onGripKey, true));
    on(this.host, 'vv-editor-load', () => this.closeMenu());
  }

  /** Whether the pointer or the keyboard is on the handle or its menu: it stays where it is. */
  private held(): boolean {
    return this.menu.isOpen() || this.press !== null || this.box.matches(':focus-within');
  }

  private moved(event: PointerEvent): void {
    const far = Math.abs(event.clientX - this.last.x) + Math.abs(event.clientY - this.last.y) > 1;
    this.last = { x: event.clientX, y: event.clientY };
    if (this.press || this.marquee || this.menu.isOpen()) return;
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
    this.show(this.blockAt(event.clientY), event.clientY);
  }

  /** A press in the margin left of the text selects the block beside it; dragging down or up selects every block in between. */
  private marginPressed(event: PointerEvent): void {
    if (event.button !== 0 || !this.view.editable || this.press) return;
    if (event.target instanceof Element && event.target.closest('.vv-handle, .vv-root-mark, ki-menu')) return;
    if (event.clientX >= this.view.dom.getBoundingClientRect().left - 2) return;
    const at = this.blockAt(event.clientY);
    if (at === null) return;
    event.preventDefault();
    const anchor = Math.max(at, blockScope(this.view.state.doc).floor);
    this.marquee = { anchor };
    this.hide();
    patchBlocks(this.view, { anchor, head: anchor, selected: true });
    window.addEventListener('pointermove', this.onMarquee);
    window.addEventListener('pointerup', this.onMarqueeEnd);
    this.view.focus();
  }

  private readonly onMarquee = (event: PointerEvent): void => {
    if (!this.marquee) return;
    const { siblings, floor } = blockScope(this.view.state.doc);
    let head = siblings.length - 1;
    for (const [index, { pos }] of siblings.entries()) {
      const element = this.view.nodeDOM(pos);
      if (element instanceof HTMLElement && event.clientY < element.getBoundingClientRect().bottom) {
        head = index;
        break;
      }
    }
    patchBlocks(this.view, { anchor: this.marquee.anchor, head: Math.max(floor, head), selected: true });
  };

  private readonly onMarqueeEnd = (): void => {
    window.removeEventListener('pointermove', this.onMarquee);
    window.removeEventListener('pointerup', this.onMarqueeEnd);
    this.marquee = null;
    this.view.focus();
    this.update();
  };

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
      // A block with a line above it is drawn inside a card: the line is part of the block it speaks of.
      const box = (element.closest('.vv-work') ?? element).getBoundingClientRect();
      const distance = y < box.top ? box.top - y : y > box.bottom ? y - box.bottom : 0;
      if (distance < nearest) {
        nearest = distance;
        best = index;
      }
      if (distance === 0) break;
    }
    return nearest <= 24 ? best : null;
  }

  private show(index: number | null, y?: number): void {
    if (index === null || index >= this.view.state.doc.childCount) {
      if (!this.held()) this.hide();
      return;
    }
    const why = this.view.editable ? null : this.hooks.lockedWhy();
    if (!this.handled(index, why)) {
      this.hide();
      return;
    }
    this.item = this.itemFor(index, y);
    this.index = index;
    this.box.dataset['mode'] = this.view.editable ? 'edit' : 'locked';
    this.lock.title = why ?? '';
    this.box.hidden = false;
    this.place(index);
  }

  /** Over a list or a table the handle is for the item or the row under the pointer; it keeps its item when the text moves. */
  private itemFor(index: number, y?: number): number | null {
    if (y !== undefined) return this.itemAt(index, y);
    return this.index === index && !selectedRange(this.view.state) ? this.item : null;
  }

  /** The item or row of block `index` the height reaches, when the block has items and the handle is to move them. */
  private itemAt(index: number, y: number): number | null {
    if (!this.view.editable || selectedRange(this.view.state)) return null;
    const scope = itemScope(this.view.state.doc, index);
    if (!scope || scope.siblings.length < 2) return null;
    for (const [at, { pos }] of scope.siblings.entries()) {
      const element = this.view.nodeDOM(pos);
      if (!(element instanceof HTMLElement)) continue;
      const box = element.getBoundingClientRect();
      if (y >= box.top - 6 && y <= box.bottom + 6) return at;
    }
    return null;
  }

  /** What the handle acts on: the blocks of the text, or the items of the list or rows of the table it is on. */
  private scope(): Scope {
    const inside = this.item !== null && this.index !== null ? itemScope(this.view.state.doc, this.index) : null;
    return inside ?? blockScope(this.view.state.doc);
  }

  /** Whether the block has anything to show: the handle in text that can be changed, the lock in text that is protected. */
  private handled(index: number, why: string | null): boolean {
    if (!this.view.editable) return why !== null;
    return !isPinned(this.view.state.doc.child(index), index);
  }

  /** Left of the text, and left of the mark a root keeps beside the block when the margin has room for both. */
  private leftOf(element: HTMLElement, text: DOMRect): number {
    const beside = text.left - HANDLE_GAP - HANDLE_WIDTH;
    const mark = element.querySelector('.vv-root-mark')?.getBoundingClientRect();
    if (!mark) return beside;
    const past = Math.min(beside, mark.left - 2 - HANDLE_WIDTH);
    return past >= (scrollBox(this.host)?.getBoundingClientRect().left ?? 0) ? past : beside;
  }

  /** The handle's place: left of the block, level with its first line. */
  private place(index: number): void {
    const block = this.item === null ? placed(this.view.state.doc)[index] : this.scope().siblings[this.item];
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
    this.box.style.left = `${Math.round(this.leftOf(element, text) - frame.left)}px`;
    this.box.style.top = `${Math.round(box.top - frame.top + (first - HANDLE_HEIGHT) / 2)}px`;
  }

  hide(): void {
    this.box.hidden = true;
    this.index = null;
    this.item = null;
  }

  /** Called with every state of the editor: the handle follows its block when the text moves, and shows for the blocks selected whole. */
  update(): void {
    if (this.press?.dragging || this.menu.isOpen()) return;
    const range = selectedRange(this.view.state);
    if (range && this.view.editable) {
      this.show(range.from);
      return;
    }
    if (this.index !== null && !this.box.hidden && !this.press && !this.marquee) this.show(this.index);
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
    if (this.item !== null) return { from: this.item, to: this.item };
    const range = selectedRange(this.view.state);
    return range && this.index >= range.from && this.index <= range.to ? range : { from: this.index, to: this.index };
  }

  private pressed(event: PointerEvent): void {
    if (event.button !== 0 || !this.view.editable) return;
    event.preventDefault();
    const range = this.rangeOfPress();
    if (!range) return;
    this.press = { x: event.clientX, y: event.clientY, range, dragging: false, to: null, across: null };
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
      patchBlocks(this.view, { lifted: this.marked(press.range) });
      window.addEventListener('keydown', this.onEscape, true);
    }
    this.over(event, press);
    press.to = press.across ? null : this.dropAt(event.clientY, press.range);
    this.drawLine(press.to);
    this.autoScroll(event.clientY);
  }

  /** The row of the navigator under the pointer, when the blocks dragged may go to its part or document; it wears a mark while they would. */
  private over(event: PointerEvent, press: Press): void {
    const row = this.item === null ? this.rowAt(event, press.range) : null;
    if (row === press.across) return;
    press.across?.removeAttribute('data-block-drop');
    press.across = row;
    row?.setAttribute('data-block-drop', '');
  }

  private rowAt(event: PointerEvent, range: BlockRange): HTMLElement | null {
    const accepts = this.hooks.across?.accepts;
    if (!accepts || !this.draggable(range)) return null;
    const row = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>('[data-takes-blocks]');
    const id = row?.dataset['branch'];
    return row && id && accepts(id) ? row : null;
  }

  /** Whether the blocks may leave the part: a scene break and the marker of the first scene stay in it. */
  private draggable(range: BlockRange): boolean {
    const { doc } = this.view.state;
    for (let at = range.from; at <= range.to; at += 1) {
      const node = doc.child(at);
      if (isPinned(node, at) || (node.type.name === FIXED && (node.attrs['rule'] === true || isSceneMarker(String(node.attrs['text'] ?? ''))))) return false;
    }
    return true;
  }

  private readonly onEscape = (event: KeyboardEvent): void => {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    this.cancel();
  };

  /** What the blocks or items of `range` are marked as, to wear a mark. */
  private marked(range: BlockRange): { from: number; to: number; inside?: number } {
    return this.item !== null && this.index !== null ? { ...range, inside: this.index } : range;
  }

  /** Before which sibling a sibling dropped at this height goes (the count: after the last one); null where it cannot go. */
  private dropAt(y: number, range: BlockRange): number | null {
    const scope = this.scope();
    let to = scope.siblings.length;
    for (const [index, { pos }] of scope.siblings.entries()) {
      const element = this.view.nodeDOM(pos);
      if (!(element instanceof HTMLElement)) continue;
      const box = element.getBoundingClientRect();
      if (y < box.top + box.height / 2) {
        to = index;
        break;
      }
    }
    return scope.drop(range, to);
  }

  /** The moss line between two siblings, where the dragged one would land. */
  private drawLine(to: number | null): void {
    if (to === null) {
      this.line.hidden = true;
      return;
    }
    const { siblings } = this.scope();
    const before = siblings[to - 1];
    const after = siblings[to];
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
        this.press.to = this.press.across ? null : this.dropAt(this.last.y, this.press.range);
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
      this.prepareMenu();
      return;
    }
    if (press.across) this.dropAcross(press.across, press.range);
    else if (press.to !== null) this.drop(press.range, press.to);
  }

  /** The blocks go to the part or document of the row they were dropped on: both files change in one step, or none. */
  private dropAcross(row: HTMLElement, range: BlockRange): void {
    row.removeAttribute('data-block-drop');
    const to = row.dataset['branch'];
    const ids = placed(this.view.state.doc).slice(range.from, range.to + 1).map(({ node }) => String(node.attrs[BLOCK_ID]));
    if (to) this.hooks.across?.move(to, ids);
  }

  /** Puts the blocks where they were dropped and holds them selected, as Notion does; items and rows just move. */
  private drop(range: BlockRange, to: number): void {
    const tr = this.scope().move(this.view.state, range, to);
    if (!tr) return;
    if (this.item === null) {
      const { from: anchor, to: head } = rangeAfterMove(this.view.state.doc, range, to);
      tr.setMeta(BLOCKS_KEY, { anchor, head, selected: true, lifted: null });
    }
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
    window.removeEventListener('pointermove', this.onMarquee);
    window.removeEventListener('pointerup', this.onMarqueeEnd);
    cancelAnimationFrame(this.frame);
    const dragged = this.press?.dragging === true;
    this.press?.across?.removeAttribute('data-block-drop');
    this.press = null;
    this.line.hidden = true;
    this.host.classList.remove('vv-block-dragging');
    if (dragged) patchBlocks(this.view, { lifted: null });
  }

  /** Enter, Space or an arrow on the focused grip: the menu is made for this grip's block before the menu opens itself. */
  private readonly onGripKey = (event: KeyboardEvent): void => {
    if (event.target !== this.grip) return;
    if (['Enter', ' ', 'ArrowDown', 'ArrowUp'].includes(event.key)) this.prepareMenu();
    else if (event.key === 'Escape' && !this.menu.isOpen()) this.view.focus();
  };

  /** Fills the menu for the block the grip stands at, and marks the grip and the block, until the menu closes. */
  private prepareMenu(): void {
    const range = this.rangeOfPress();
    if (!range || !this.view.editable) return;
    this.menu.fill(this.scope(), range, this.index === null ? null : this.view.state.doc.child(this.index));
    this.grip.dataset['open'] = '';
    patchBlocks(this.view, { acting: this.marked(range) });
    // The menu opens by the click or key that follows; when none does, the marks go.
    window.setTimeout(() => {
      if (!this.menu.isOpen()) this.menuClosed();
    }, 400);
  }

  /** Shuts the menu and lets go of what it was for, as when the document changes. */
  private closeMenu(): void {
    this.menu.close();
    this.menuClosed();
  }

  /** The menu is shut: the grip and the block go back to rest. */
  private menuClosed(): void {
    delete this.grip.dataset['open'];
    if (BLOCKS_KEY.getState(this.view.state)?.acting) patchBlocks(this.view, { acting: null });
  }

  /** What the menu chose, done to the blocks or items it was opened for. */
  private choose(action: string): void {
    const range = this.menu.range;
    if (!range || !this.view.editable) return;
    this.menu.range = null;
    this.view.focus();
    const state = this.view.state;
    const scope = this.scope();
    const form = formOf(action);
    const changes: Record<string, () => Transaction | null | undefined> = {
      comment: () => this.comment(range),
      up: () => scope.move(state, range, scope.inside ? range.from - 1 : placeAbove(state.doc, range)),
      down: () => scope.move(state, range, range.to + 2),
      duplicate: () => scope.duplicate(state, range)?.tr,
      remove: () => this.remove(range, scope),
      root: () => this.keepInRoot(range),
      release: () => toggleRelease(this.view.state, scope.inside ? this.index! : range.from, this.hooks.release?.() ?? true),
    };
    const tr = form ? this.convert(range, form) : changes[action]?.();
    if (tr) this.view.dispatch(tr);
  }

  /** The blocks go to «Añadir a una raíz»: one that is no paragraph of text goes whole. */
  private keepInRoot(range: BlockRange): null {
    const blocks = placed(this.view.state.doc).slice(range.from, range.to + 1);
    const [first] = blocks;
    if (!first) return null;
    const whole = blocks.length === 1 && !first.node.isTextblock && first.node.type.name !== 'blockquote' ? wholeBlock(first.node, BLOCK_ID) : null;
    const words = blocks.map((block) => block.node.textContent).join(' ').trim();
    const box = (this.view.nodeDOM(first.pos) as HTMLElement | null)?.getBoundingClientRect() ?? this.grip.getBoundingClientRect();
    this.hooks.addToRoot?.({ ...(whole ?? { words, block: null, image: false }), anchor: { top: box.top, left: box.left, bottom: box.bottom } });
    return null;
  }

  /** Taking blocks away: a scene break goes by the editor's own way of joining scenes, any other block is deleted. */
  private remove(range: BlockRange, scope: Scope): Transaction | null | undefined {
    const doc = this.view.state.doc;
    if (scope.inside) return scope.remove(this.view.state, range);
    if (hasBreak(doc, range) && this.hooks.hasScenes()) {
      const node = doc.child(range.from);
      if (range.from === range.to) this.hooks.removeBreak(String(node.attrs[BLOCK_ID]));
      return undefined;
    }
    return removeBlocks(this.view.state, range);
  }

  /** Turns the block into another kind, and leaves the caret in its first line. */
  private convert(range: BlockRange, form: Form): Transaction | null {
    const { state } = this.view;
    const target = placed(state.doc)[range.from];
    const tr = target ? convertBlock(state, target.pos, form) : null;
    return tr && target ? tr.setSelection(Selection.near(tr.doc.resolve(target.pos + 1))) : tr;
  }

  /** A comment on the whole block: its words are selected, and the comment is about them. */
  private comment(range: BlockRange): undefined {
    const { state } = this.view;
    const target = placed(state.doc)[range.from];
    if (!target) return undefined;
    const from = Selection.near(state.doc.resolve(target.pos + 1));
    const to = Selection.near(state.doc.resolve(target.pos + target.node.nodeSize - 1), -1);
    this.view.dispatch(state.tr.setSelection(TextSelection.between(from.$from, to.$to)));
    this.hooks.comment?.();
    return undefined;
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
