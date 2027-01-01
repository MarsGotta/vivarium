// The menu that inserts a block (P20): «/» at the start of a line or after a space lists the blocks, «@» the roots and «[[» the
// parts. It filters as the author types, takes the arrow keys, Enter and Escape, and the mouse, and the editor keeps the focus.
import { type Editor, Extension } from '@tiptap/core';
import { type EditorState, Plugin } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { rootsView } from '../rules/documents/drawn';
import { DOCUMENT, type InsertId, type InsertRow, rowsOf } from '../rules/writing/insert';
import { type InsertHooks, commentLine, insertDrawn, runInsert } from './insert-run';
import { CLOSED, type InsertSource, MENU, type MenuMeta, type MenuState, type RootsStep, type Trigger, nextState, openMenu, triggerAt } from './insert-state';
import { FORMS, InsertView, OPTION_ID } from './insert-view';

export interface InsertOptions extends InsertSource, InsertHooks {
  /** The address the text writes to link to a branch. */
  linkTo: (branchId: string) => string;
}

const nothing = (): void => undefined;

const DEFAULTS: InsertOptions = {
  context: () => DOCUMENT,
  roots: () => [],
  parts: () => [],
  kinds: () => [],
  linkTo: (id) => id,
  scene: nothing,
  comment: nothing,
  draft: nothing,
  ask: nothing,
  dictate: nothing,
  createRoot: nothing,
  connect: nothing,
  used: nothing,
};

/** Whether what the author is typing has a menu open, or could: Esc is the menu's then. */
export function menuPossible(state: EditorState): boolean {
  return triggerAt(state) !== null;
}

/** What the author typed stands out while its menu is open, with what to do next when it is only the slash. */
function decorations(state: EditorState, options: InsertOptions): DecorationSet {
  const open = openMenu(state, options);
  if (!open || open.at.trigger.kind !== 'block') return DecorationSet.empty;
  const { from, to, query } = open.at.trigger;
  const marks = [Decoration.inline(from, to, { class: query ? 'vv-ins-query' : 'vv-ins-query vv-ins-empty' })];
  if (!query) {
    const hint = (): HTMLElement => {
      const element = document.createElement('span');
      const words = document.createElement('span');
      element.className = 'vv-ins-hint';
      words.textContent = es.insert.placeholder;
      element.append(words);
      return element;
    };
    marks.push(Decoration.widget(to, hint, { side: 1, key: 'vv-ins-hint', ignoreSelection: true }));
  }
  return DecorationSet.create(state.doc, marks);
}

/** Carries out what the menu of `editor` was asked. */
class Choices {
  constructor(
    private readonly editor: Editor,
    private readonly options: InsertOptions,
  ) {}

  /** Chooses the row at `index` of the menu that is open. */
  pick(index: number): boolean {
    const open = openMenu(this.editor.state, this.options);
    const row = open ? rowsOf(open.menu)[index] : undefined;
    if (!open || !row) return false;
    if (!row.off) this.choose(row, open.at.trigger);
    return true;
  }

  private choose(row: InsertRow, trigger: Trigger): void {
    if (row.id === 'leave') {
      this.tell({ dismiss: true });
      return;
    }
    if (row.id === 'view') {
      this.tell({ step: { kind: 0, form: 0, on: 'kinds' } });
      return;
    }
    this.clear(trigger);
    if (row.id === 'createRoot') this.options.createRoot(trigger.query);
    else if (row.id.startsWith('pick:')) this.name(row, trigger.kind);
    else runInsert(this.editor, row.id as InsertId, this.options);
  }

  /** The name of a root goes in as it is, and the index makes the link; a part is a link of the text. */
  private name(row: InsertRow, kind: Trigger['kind']): void {
    const id = row.id.slice('pick:'.length);
    const chain = this.editor.chain().focus();
    if (kind === 'root') chain.insertContent({ type: 'text', text: row.label }).run();
    else chain.insertContent({ type: 'text', text: row.label, marks: [{ type: 'link', attrs: { href: this.options.linkTo(id) } }] }).unsetMark('link').run();
  }

  /** Puts in the view the two lists have chosen. */
  view(step: RootsStep): void {
    const kind = this.options.kinds()[step.kind];
    const trigger = MENU.getState(this.editor.state)?.trigger;
    if (!kind || !trigger) return;
    this.clear(trigger);
    insertDrawn(this.editor, rootsView(kind.label, FORMS[step.form] ?? 'tabla'));
    this.options.used('view');
  }

  private clear({ from, to }: Trigger): void {
    this.editor.view.dispatch(this.editor.state.tr.delete(from, to));
  }

  tell(meta: MenuMeta): void {
    this.editor.view.dispatch(this.editor.state.tr.setMeta(MENU, meta));
  }

  /** A key while the list of blocks is open. */
  listKey(key: string, index: number): boolean {
    switch (key) {
      case 'ArrowDown': this.tell({ move: 1 }); return true;
      case 'ArrowUp': this.tell({ move: -1 }); return true;
      case 'Enter':
      case 'Tab': return this.pick(index);
      case 'Escape': this.tell({ dismiss: true }); return true;
      default: return false;
    }
  }

  /** A key while the two lists of a view of the roots are open. */
  stepKey(key: string, step: RootsStep): boolean {
    const kinds = this.options.kinds().length;
    const turn = (at: number, by: number, of: number): number => (of === 0 ? 0 : (at + by + of) % of);
    const move = (by: number): RootsStep => (step.on === 'kinds' ? { ...step, kind: turn(step.kind, by, kinds) } : { ...step, form: turn(step.form, by, FORMS.length) });
    switch (key) {
      case 'ArrowDown': this.tell({ step: move(1) }); return true;
      case 'ArrowUp': this.tell({ step: move(-1) }); return true;
      case 'ArrowRight': this.tell({ step: { ...step, on: 'forms' } }); return true;
      case 'ArrowLeft': this.tell({ step: { ...step, on: 'kinds' } }); return true;
      case 'Enter':
      case 'Tab':
        if (step.on === 'kinds') this.tell({ step: { ...step, on: 'forms' } });
        else this.view(step);
        return true;
      case 'Escape': this.tell({ step: null }); return true;
      default: return false;
    }
  }
}

export const InsertBlocks = Extension.create<InsertOptions>({
  name: 'insertBlocks',
  priority: 900,
  addOptions() {
    return DEFAULTS;
  },
  addKeyboardShortcuts() {
    const { editor, options } = this;
    const press = (id: InsertId, run: () => void) => () => {
      const { without, connected } = options.context();
      if (without.has(id) || (id === 'draft' && !connected)) return false;
      run();
      return true;
    };
    return {
      'Mod-Shift-m': press('comment', () => commentLine(editor, options)),
      'Mod-Alt-b': press('draft', () => options.draft()),
    };
  },
  addProseMirrorPlugins() {
    const { editor, options } = this;
    const choices = new Choices(editor, options);
    return [
      new Plugin<MenuState>({
        key: MENU,
        state: {
          init: () => CLOSED,
          apply: (tr, previous, _before, state) => nextState(previous, state, tr.getMeta(MENU) as MenuMeta | undefined, options),
        },
        view: (view) => {
          const drawn = new InsertView(view, {
            pick: (index) => void choices.pick(index),
            connect: () => options.connect(),
            step: (step) => choices.tell({ step }),
            pickView: (step) => choices.view(step),
          });
          return {
            update: ({ state }) => {
              const open = openMenu(state, options);
              if (!open) drawn.hide();
              else if (open.at.step) drawn.showViews(open.at.trigger.to, options.kinds(), open.at.step);
              else drawn.show(open.at.trigger.to, open.menu, open.at.index);
            },
            destroy: () => drawn.destroy(),
          };
        },
        props: {
          decorations: (state) => decorations(state, options),
          attributes: (state): Record<string, string> => {
            const open = openMenu(state, options);
            return open ? { 'aria-activedescendant': `${OPTION_ID}-${open.at.index}` } : {};
          },
          handleKeyDown: (view, event) => {
            const open = event.isComposing ? null : openMenu(view.state, options);
            if (!open) return false;
            return open.at.step ? choices.stepKey(event.key, open.at.step) : choices.listKey(event.key, open.at.index);
          },
        },
      }),
    ];
  },
});
