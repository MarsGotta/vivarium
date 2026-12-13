// The «/» menu: typing a slash at the start of a block, or after a space, lists the formats and the
// elements that can be put in the text. It filters as the author types, takes the arrow keys, Enter and
// Escape, and the mouse, and the editor keeps the focus the whole time.
import { type Editor, Extension } from '@tiptap/core';
import { Plugin, PluginKey, type EditorState } from '@tiptap/pm/state';
import type { EditorView } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { BLOCK_ID, FIXED, PARAGRAPH } from '../rules/blocks';
import { newBlockId } from '../rules/ids';

export type SlashAction = 'text' | 'h1' | 'h2' | 'h3' | 'bullet' | 'ordered' | 'task' | 'quote' | 'table' | 'code' | 'rule' | 'scene';

export interface SlashItem {
  action: SlashAction;
  label: string;
  icon: string;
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
  { action: 'scene', label: copy.sceneChange, icon: 'split' },
];

/** The text without accents or case, to compare what the author typed with a label. */
export function folded(text: string): string {
  return text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
}

/**
 * The items whose label holds what the author typed after the slash. Where the kit's scene break is a thematic
 * rule (`withScenes`), «Separador» would insert the very same `---`: «Cambio de escena» is the one offered. Where the
 * part holds no scenes, as a poem, there is no scene to change and only «Separador» is offered.
 */
export function matching(query: string, withScenes = false): SlashItem[] {
  const wanted = folded(query);
  const offered = (item: SlashItem) => (withScenes ? item.action !== 'rule' : item.action !== 'scene');
  return SLASH_ITEMS.filter((item) => offered(item) && folded(item.label).includes(wanted));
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

function nextState(previous: SlashState, state: EditorState, meta: Meta | undefined, withScenes: boolean): SlashState {
  const at = slashAt(state);
  if (!at) return { dismissed: null, index: 0, query: null };
  const dismissed = meta && 'dismiss' in meta ? at.from : previous.dismissed === at.from ? at.from : null;
  const same = previous.query === at.query;
  const shown = matching(at.query, withScenes).length;
  const moved = same ? previous.index + (meta && 'move' in meta ? meta.move : 0) : 0;
  const index = shown === 0 ? 0 : (moved + shown) % shown;
  return { dismissed, index, query: at.query };
}

const turn = (editor: Editor) => editor.chain().focus().clearNodes();

/** What each item does to the block the cursor is in, after the slash and what follows it are gone. */
const RUN: Record<SlashAction, (editor: Editor, scene: () => void) => void> = {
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
  scene: (_editor, scene) => scene(),
};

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

/** The menu's own box on the screen, and the rows in it. */
class SlashView {
  private readonly box = document.createElement('div');

  constructor(
    private readonly view: EditorView,
    private readonly pick: (index: number) => void,
    private readonly withScenes: () => boolean,
  ) {
    this.box.className = 'vv-menu slash-menu';
    this.box.setAttribute('role', 'listbox');
    this.box.setAttribute('aria-label', copy.slashLabel);
    this.box.hidden = true;
    this.box.addEventListener('mousedown', (event) => event.preventDefault());
    document.body.append(this.box);
  }

  update(view: EditorView): void {
    const state = KEY.getState(view.state);
    const at = slashAt(view.state);
    if (!state || !at || state.dismissed === at.from || state.query === null) {
      this.box.hidden = true;
      return;
    }
    this.show(at.to, matching(state.query, this.withScenes()), state.index);
  }

  private show(pos: number, items: readonly SlashItem[], active: number): void {
    const caret = this.view.coordsAtPos(pos);
    this.box.hidden = false;
    this.box.style.cssText = `position: fixed; z-index: 30; left: ${Math.round(caret.left)}px; top: ${Math.round(caret.bottom + 6)}px; max-height: 320px; overflow-y: auto;`;
    this.box.replaceChildren(...(items.length ? items.map((item, at) => this.row(item, at, at === active)) : [this.empty()]));
    this.box.querySelector('[data-active]')?.scrollIntoView({ block: 'nearest' });
  }

  private row(item: SlashItem, at: number, active: boolean): HTMLElement {
    const row = document.createElement('button');
    row.type = 'button';
    row.className = 'vv-mi';
    row.setAttribute('role', 'option');
    row.setAttribute('aria-selected', String(active));
    row.dataset['action'] = item.action;
    if (active) row.dataset['active'] = '';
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
  /** Whether the part in the editor holds scenes, so that its kit breaks them with a rule. */
  scenes: () => boolean;
}

export const SlashMenu = Extension.create<SlashOptions>({
  name: 'slashMenu',
  priority: 900,
  addOptions() {
    return { scene: () => undefined, scenes: () => false };
  },
  addProseMirrorPlugins() {
    const editor = this.editor;
    const scene = this.options.scene;
    const scenes = this.options.scenes;
    /** Chooses the item at `index`: the slash and what the author typed after it go, then the item runs. */
    const choose = (index: number): boolean => {
      const at = slashAt(editor.state);
      const item = at ? matching(at.query, scenes())[index] : undefined;
      if (!at || !item) return false;
      editor.view.dispatch(editor.state.tr.delete(at.from, at.to));
      RUN[item.action](editor, scene);
      return true;
    };
    return [
      new Plugin<SlashState>({
        key: KEY,
        state: {
          init: () => ({ dismissed: null, index: 0, query: null }),
          apply: (tr, previous, _before, state) => nextState(previous, state, tr.getMeta(KEY) as Meta | undefined, scenes()),
        },
        view: (view) => new SlashView(view, choose, scenes),
        props: {
          handleKeyDown: (view, event) => {
            const state = KEY.getState(view.state);
            const at = slashAt(view.state);
            if (!state || !at || state.dismissed === at.from || !matching(at.query, scenes()).length) return false;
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
