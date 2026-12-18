// The «/» menu: typing a slash at the start of a block, or after a space, lists the formats and the
// elements that can be put in the text. It filters as the author types, takes the arrow keys, Enter and
// Escape, and the mouse, and the editor keeps the focus the whole time.
import { type Editor, Extension } from '@tiptap/core';
import { Plugin, PluginKey, type EditorState } from '@tiptap/pm/state';
import type { EditorView } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { BLOCK_ID, FIXED, PARAGRAPH } from '../rules/blocks';
import { newBlockId } from '../rules/ids';
import { pickMedia } from './media-files';

export type SlashAction = 'text' | 'h1' | 'h2' | 'h3' | 'bullet' | 'ordered' | 'task' | 'quote' | 'table' | 'code' | 'rule' | 'scene' | 'media' | 'comment' | 'draft';

export interface SlashItem {
  action: SlashAction;
  label: string;
  icon: string;
  /** Offered but not possible now; the row says why when the pointer rests on it. */
  disabled?: string;
}

/** What the text in the editor offers in its menu, as the screen that holds it says. */
export interface SlashContext {
  /** Whether the part's kit breaks its scenes with a rule: «Cambio de escena» is offered instead of «Separador». */
  scenes: boolean;
  /** A part's prose (PropEstados, 13 December): text, quote, scene, comment and a draft. A document keeps every block. */
  prose: boolean;
  /** Whether the text takes comments. */
  comment: boolean;
  /** Whether a draft can be asked for here: null where the text takes none, false while no AI is connected. */
  draft: boolean | null;
  /** Whether a picture, sound or film can be put in the text: a document of the work or a root, never a part of the novel. */
  media: boolean;
}

const copy = es.formatting;

/** The items of the menu, in the order they are offered. */
export const SLASH_ITEMS: readonly SlashItem[] = [
  { action: 'text', label: copy.text, icon: 'type' },
  { action: 'h1', label: copy.heading1, icon: 'heading-1' },
  { action: 'h2', label: copy.heading2, icon: 'heading-2' },
  { action: 'h3', label: copy.heading3, icon: 'heading-3' },
  { action: 'bullet', label: copy.bulletList, icon: 'list' },
  { action: 'ordered', label: copy.orderedList, icon: 'list-ordered' },
  { action: 'task', label: copy.taskList, icon: 'list-todo' },
  { action: 'quote', label: copy.quote, icon: 'quote' },
  { action: 'table', label: copy.table, icon: 'table' },
  { action: 'code', label: copy.codeBlock, icon: 'code' },
  { action: 'rule', label: copy.separator, icon: 'separator-horizontal' },
  { action: 'scene', label: copy.sceneChange, icon: 'ellipsis' },
  { action: 'media', label: es.media.slashItem, icon: 'image' },
  { action: 'comment', label: copy.comment, icon: 'message-square' },
  { action: 'draft', label: copy.draftHere, icon: 'pen-line' },
];

/** What the menu of a part's prose offers, besides a comment and a draft: the blocks prose is made of. */
const PROSE: ReadonlySet<SlashAction> = new Set(['text', 'quote', 'rule', 'scene', 'comment', 'draft']);

/** Whether `item` belongs to the menu of this text. */
function offered(item: SlashItem, context: SlashContext): boolean {
  if (item.action === 'rule' || item.action === 'scene') return context.scenes ? item.action === 'scene' : item.action === 'rule';
  if (item.action === 'comment') return context.comment;
  if (item.action === 'media') return context.media;
  if (item.action === 'draft') return context.prose && context.draft !== null;
  return !context.prose || PROSE.has(item.action);
}

/** The text without accents or case, to compare what the author typed with a label. */
export function folded(text: string): string {
  return text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
}

/** A context with every block of a document, no comment and no draft: what a text that says nothing more offers. */
export const DOCUMENT: SlashContext = { scenes: false, prose: false, comment: false, draft: null, media: false };

/**
 * The items whose label holds what the author typed after the slash. Where the kit's scene break is a thematic
 * rule, «Separador» would insert the very same `---`: «Cambio de escena» is the one offered. Where the part holds no
 * scenes, as a poem, there is no scene to change and only «Separador» is offered. A part's prose offers only its own
 * blocks, a comment and a draft (PropEstados); a document of the work keeps every block, and a comment.
 */
export function matching(query: string, context: SlashContext = DOCUMENT): SlashItem[] {
  const wanted = folded(query);
  return SLASH_ITEMS.filter((item) => offered(item, context) && folded(item.label).includes(wanted))
    .map((item) => (item.action === 'draft' && !context.draft ? { ...item, disabled: copy.draftNeedsAi } : item));
}

/** Where the slash and what follows it stand, when the cursor is right after one. */
export function slashAt(state: EditorState): { from: number; to: number; query: string } | null {
  const { selection } = state;
  const { $from } = selection;
  if (!selection.empty || $from.parent.type.name !== PARAGRAPH) return null;
  const before = $from.parent.textBetween(0, $from.parentOffset, undefined, '￼');
  const found = /(?:^|\s)\/([^\s/]*)$/.exec(before);
  if (!found) return null;
  const query = found[1] ?? '';
  return { from: $from.pos - query.length - 1, to: $from.pos, query };
}

interface SlashState {
  /** The position of the slash the author closed the menu on, until it goes. */
  dismissed: number | null;
  index: number;
  query: string | null;
}

const KEY = new PluginKey<SlashState>('vivarium-slash');

type Meta = { move: number } | { dismiss: true };

function nextState(previous: SlashState, state: EditorState, meta: Meta | undefined, context: SlashContext): SlashState {
  const at = slashAt(state);
  if (!at) return { dismissed: null, index: 0, query: null };
  const dismissed = meta && 'dismiss' in meta ? at.from : previous.dismissed === at.from ? at.from : null;
  const same = previous.query === at.query;
  const shown = matching(at.query, context).length;
  const moved = same ? previous.index + (meta && 'move' in meta ? meta.move : 0) : 0;
  const index = shown === 0 ? 0 : (moved + shown) % shown;
  return { dismissed, index, query: at.query };
}

const turn = (editor: Editor) => editor.chain().focus().clearNodes();

/** What the screen that holds the text does for the items that reach past the editor. */
interface SlashHooks {
  scene: () => void;
  comment: () => void;
  draft: () => void;
}

/** What each item does to the block the cursor is in, after the slash and what follows it are gone. */
const RUN: Record<SlashAction, (editor: Editor, hooks: SlashHooks) => void> = {
  text: (editor) => void turn(editor).run(),
  h1: (editor) => void turn(editor).setHeading({ level: 1 }).run(),
  h2: (editor) => void turn(editor).setHeading({ level: 2 }).run(),
  h3: (editor) => void turn(editor).setHeading({ level: 3 }).run(),
  bullet: (editor) => void turn(editor).toggleBulletList().run(),
  ordered: (editor) => void turn(editor).toggleOrderedList().run(),
  task: (editor) => void turn(editor).toggleTaskList().run(),
  quote: (editor) => void turn(editor).toggleBlockquote().run(),
  code: (editor) => void turn(editor).setCodeBlock().run(),
  table: (editor) => void editor.chain().focus().insertTable({ rows: 3, cols: 3, withHeaderRow: true }).run(),
  rule: (editor) => insertRule(editor),
  scene: (_editor, hooks) => hooks.scene(),
  media: (editor) => pickMedia(editor),
  comment: (editor, hooks) => {
    selectLine(editor);
    hooks.comment();
  },
  draft: (_editor, hooks) => hooks.draft(),
};

/** The kinds a block can be turned into from its handle's menu. */
export type ConvertAction = 'text' | 'h1' | 'bullet' | 'quote';

const NO_HOOKS: SlashHooks = { scene: () => undefined, comment: () => undefined, draft: () => undefined };

/** Turns the block the cursor is in into one of those kinds, as the «/» menu does. */
export function convertTo(editor: Editor, action: ConvertAction): void {
  RUN[action](editor, NO_HOOKS);
}

/** The words a comment from the menu is about: the line the slash was on, or the line before it when that one is empty. */
function selectLine(editor: Editor): void {
  const { state } = editor;
  const $from = state.selection.$from;
  let block = $from.parent;
  let start = $from.start();
  if (!block.textContent.trim() && $from.depth > 0) {
    const before = state.doc.resolve($from.before()).nodeBefore;
    if (before?.isTextblock) {
      block = before;
      start = $from.before() - before.nodeSize + 1;
    }
  }
  if (block.textContent.trim()) editor.commands.setTextSelection({ from: start, to: start + block.content.size });
}

/** A separator goes after the block, with a paragraph below it to carry on writing in. */
function insertRule(editor: Editor): void {
  const { state, view } = editor;
  const $from = state.selection.$from;
  const at = $from.depth ? $from.after(1) : $from.pos;
  const { nodes } = state.schema;
  const rule = nodes[FIXED]?.create({ [BLOCK_ID]: newBlockId(), text: '---', rule: true });
  const next = nodes[PARAGRAPH]?.create({ [BLOCK_ID]: newBlockId() });
  if (!rule || !next) return;
  view.dispatch(state.tr.insert(at, [rule, next]));
  editor.commands.focus(at + rule.nodeSize + 1);
}

/** The space between the line the author types on and the menu, above or below it. */
const GAP = 6;
/** The least room the menu leaves to the edges of the text's scroll area. */
const EDGE = 8;

/** The nearest box around `element` that scrolls the text: the menu lives inside it, so it scrolls with the line. */
function scrollArea(element: HTMLElement): HTMLElement | null {
  for (let box = element.parentElement; box; box = box.parentElement) {
    const { overflowY } = getComputedStyle(box);
    if (overflowY === 'auto' || overflowY === 'scroll') return box;
  }
  return null;
}

/** Keeps the chosen row of the menu in sight by moving the menu's own list, never the window or the text. */
function keepInSight(box: HTMLElement): void {
  const item = box.querySelector<HTMLElement>('[data-active]');
  if (!item) return;
  const top = item.offsetTop;
  const bottom = top + item.offsetHeight;
  if (top < box.scrollTop) box.scrollTop = top;
  else if (bottom > box.scrollTop + box.clientHeight) box.scrollTop = bottom - box.clientHeight;
}

/** The menu's own box, inside the text's scroll area, and the rows in it. */
class SlashView {
  private readonly box = document.createElement('div');

  constructor(
    private readonly view: EditorView,
    private readonly pick: (index: number) => void,
    private readonly context: () => SlashContext,
  ) {
    this.box.className = 'vv-menu slash-menu';
    this.box.setAttribute('role', 'listbox');
    this.box.setAttribute('aria-label', copy.slashLabel);
    this.box.hidden = true;
    this.box.addEventListener('mousedown', (event) => event.preventDefault());
  }

  update(view: EditorView): void {
    const state = KEY.getState(view.state);
    const at = slashAt(view.state);
    if (!state || !at || state.dismissed === at.from || state.query === null) {
      this.box.hidden = true;
      return;
    }
    this.show(at.to, matching(state.query, this.context()), state.index);
  }

  /** Under the line the author is typing on, and above it when the text's area has no room below: never at the foot of the window. */
  private show(pos: number, items: readonly SlashItem[], active: number): void {
    const area = scrollArea(this.view.dom);
    if (!area) return;
    if (this.box.parentElement !== area) area.append(this.box);
    this.box.replaceChildren(...(items.length ? items.map((item, at) => this.row(item, at, at === active)) : [this.empty()]));
    this.box.hidden = false;
    const caret = this.view.coordsAtPos(pos);
    const frame = area.getBoundingClientRect();
    const height = this.box.offsetHeight;
    const width = this.box.offsetWidth;
    // Where the box is measured from: the scroll area itself, which the editor's pane positions.
    const origin = this.box.offsetParent instanceof HTMLElement ? this.box.offsetParent : area;
    const base = origin.getBoundingClientRect();
    const roomBelow = frame.top + area.clientHeight - caret.bottom - GAP - EDGE;
    const roomAbove = caret.top - frame.top - GAP - EDGE;
    const flip = roomBelow < height && roomAbove >= height;
    const top = flip ? caret.top - GAP - height : caret.bottom + GAP;
    const left = Math.max(frame.left + EDGE, Math.min(caret.left, frame.left + area.clientWidth - width - EDGE));
    this.box.style.left = `${Math.round(left - base.left + origin.scrollLeft)}px`;
    this.box.style.top = `${Math.round(top - base.top + origin.scrollTop)}px`;
    keepInSight(this.box);
  }

  private row(item: SlashItem, at: number, active: boolean): HTMLElement {
    const row = document.createElement('button');
    row.type = 'button';
    row.className = 'vv-mi';
    row.setAttribute('role', 'option');
    row.setAttribute('aria-selected', String(active));
    row.dataset['action'] = item.action;
    if (active) row.dataset['active'] = '';
    if (item.disabled) {
      row.setAttribute('aria-disabled', 'true');
      row.title = item.disabled;
    }
    const icon = document.createElement('ki-icon');
    icon.setAttribute('name', item.icon);
    icon.setAttribute('size', 'sm');
    row.append(icon, item.label);
    row.addEventListener('click', () => this.pick(at));
    return row;
  }

  private empty(): HTMLElement {
    const note = document.createElement('span');
    note.className = 'vv-menu-label';
    note.textContent = copy.slashEmpty;
    return note;
  }

  destroy(): void {
    this.box.remove();
  }
}

export interface SlashOptions {
  /** «Cambio de escena»: starts a scene after the block the cursor is in. */
  scene: () => void;
  /** What the menu of this text offers now. */
  context: () => SlashContext;
  /** «Comentario»: comments the words selected on the line. */
  comment: () => void;
  /** «Pedir un borrador aquí». */
  draft: () => void;
}

export const SlashMenu = Extension.create<SlashOptions>({
  name: 'slashMenu',
  priority: 900,
  addOptions() {
    return { scene: () => undefined, context: () => DOCUMENT, comment: () => undefined, draft: () => undefined };
  },
  addProseMirrorPlugins() {
    const editor = this.editor;
    const { context, ...hooks } = this.options;
    /** Chooses the item at `index`: the slash and what the author typed after it go, then the item runs. */
    const choose = (index: number): boolean => {
      const at = slashAt(editor.state);
      const item = at ? matching(at.query, context())[index] : undefined;
      if (!at || !item) return false;
      if (item.disabled) return true;
      editor.view.dispatch(editor.state.tr.delete(at.from, at.to));
      RUN[item.action](editor, hooks);
      return true;
    };
    return [
      new Plugin<SlashState>({
        key: KEY,
        state: {
          init: () => ({ dismissed: null, index: 0, query: null }),
          apply: (tr, previous, _before, state) => nextState(previous, state, tr.getMeta(KEY) as Meta | undefined, context()),
        },
        view: (view) => new SlashView(view, choose, context),
        props: {
          handleKeyDown: (view, event) => {
            const state = KEY.getState(view.state);
            const at = slashAt(view.state);
            if (!state || !at || state.dismissed === at.from || !matching(at.query, context()).length) return false;
            const move = (by: number): boolean => {
              view.dispatch(view.state.tr.setMeta(KEY, { move: by }));
              return true;
            };
            switch (event.key) {
              case 'ArrowDown': return move(1);
              case 'ArrowUp': return move(-1);
              case 'Enter':
              case 'Tab': return choose(state.index);
              case 'Escape':
                view.dispatch(view.state.tr.setMeta(KEY, { dismiss: true }));
                return true;
              default: return false;
            }
          },
        },
      }),
    ];
  },
});
