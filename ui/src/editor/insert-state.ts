// What the author is typing after «/», «@» or «[[», and the menu it calls for: which rows, which one is chosen, and the second
// step of a view of the roots. Plain state over ProseMirror's; insert-menu.ts wires it to the keys and the screen.
import { type EditorState, PluginKey } from '@tiptap/pm/state';
import { PARAGRAPH } from '../rules/writing/blocks';
import { type InsertContext, type InsertMenu, type Named, inOneLine, insertMenu, namesMenu, rowsOf } from '../rules/writing/insert';
import { TABLE_CELL, TABLE_HEADER } from '../rules/writing/rich';

export interface Trigger {
  readonly kind: 'block' | 'root' | 'part';
  readonly from: number;
  readonly to: number;
  readonly query: string;
  /** Whether it is typed in a cell of a table, which is one line. */
  readonly cell: boolean;
}

/** A type of root the author can see in a view: its name, how many there are and its icon. */
export interface RootKind {
  readonly id: string;
  readonly label: string;
  readonly count: number;
  readonly icon: string;
}

/** What the text in the editor offers, as the screen that holds it says. */
export interface InsertSource {
  context: () => InsertContext;
  /** The roots that can be named after «@». */
  roots: () => readonly Named[];
  /** The branches that can be linked after «[[». */
  parts: () => readonly Named[];
  /** The types of root a view can show. */
  kinds: () => readonly RootKind[];
}

const PATTERNS: readonly (readonly [Trigger['kind'], RegExp, number])[] = [
  ['block', /(?:^|\s)\/((?:[^\s/][^/\n]{0,40})?)$/, 1],
  ['root', /(?:^|[\s(—«"¿¡])@([^\s@]{0,30})$/, 1],
  ['part', /\[\[([^[\]\n]{0,40})$/, 2],
];

/** What the author is typing now that opens a menu, when the cursor is right after it. */
export function triggerAt(state: EditorState): Trigger | null {
  const { selection } = state;
  const { $from } = selection;
  if (!selection.empty || $from.parent.type.name !== PARAGRAPH) return null;
  const before = $from.parent.textBetween(0, $from.parentOffset, undefined, '￼');
  for (const [kind, pattern, mark] of PATTERNS) {
    const found = pattern.exec(before);
    if (!found) continue;
    const query = found[1] ?? '';
    const around = $from.depth > 1 ? $from.node(-1).type.name : '';
    return { kind, from: $from.pos - query.length - mark, to: $from.pos, query, cell: around === TABLE_CELL || around === TABLE_HEADER };
  }
  return null;
}

/** The second step of a view of the roots: which type and in which form, and the list the keys are on. */
export interface RootsStep {
  readonly kind: number;
  readonly form: number;
  readonly on: 'kinds' | 'forms';
}

export interface MenuState {
  /** Where the trigger the author closed the menu on starts, until it goes. */
  readonly dismissed: number | null;
  readonly index: number;
  readonly trigger: Trigger | null;
  readonly step: RootsStep | null;
}

export const CLOSED: MenuState = { dismissed: null, index: 0, trigger: null, step: null };
export const MENU = new PluginKey<MenuState>('vivarium-insert');
export type MenuMeta = { readonly move: number } | { readonly dismiss: true } | { readonly step: RootsStep | null };

/** The rows for a trigger, or null when it opens nothing here. */
export function menuFor(trigger: Trigger, source: InsertSource): InsertMenu | null {
  const context = source.context();
  if (trigger.kind === 'block') return insertMenu(trigger.query, trigger.cell ? inOneLine(context) : context);
  if (trigger.kind === 'root') return context.without.has('mention') ? null : namesMenu(trigger.query, source.roots(), !context.without.has('root'));
  return context.without.has('part') ? null : namesMenu(trigger.query, source.parts(), false);
}

/** The menu that is open, or null. */
export function openMenu(state: EditorState, source: InsertSource): { menu: InsertMenu; at: MenuState & { trigger: Trigger } } | null {
  const at = MENU.getState(state);
  if (!at?.trigger || at.dismissed === at.trigger.from) return null;
  const menu = menuFor(at.trigger, source);
  return menu ? { menu, at: { ...at, trigger: at.trigger } } : null;
}

/** Whether two states of what is typed are one search: the row the keys are on and the open step stay. */
function sameSearch(previous: Trigger | null, trigger: Trigger): boolean {
  return previous?.query === trigger.query && previous.kind === trigger.kind;
}

/** The row the keys are on after a move, going round at the ends. */
function movedTo(index: number, trigger: Trigger, source: InsertSource): number {
  if (index === 0) return 0;
  const menu = menuFor(trigger, source);
  const shown = menu ? rowsOf(menu).length : 0;
  return shown === 0 ? 0 : (index + shown) % shown;
}

export function nextState(previous: MenuState, state: EditorState, meta: MenuMeta | undefined, source: InsertSource): MenuState {
  const trigger = triggerAt(state);
  if (!trigger) return previous === CLOSED ? previous : CLOSED;
  const asked = { move: 0, dismiss: false, step: undefined as RootsStep | null | undefined, ...meta };
  const same = sameSearch(previous.trigger, trigger);
  const dismissed = asked.dismiss || previous.dismissed === trigger.from ? trigger.from : null;
  const step = asked.step === undefined ? (same ? previous.step : null) : asked.step;
  // Only a move needs to know how many rows there are: the others are counted when the menu is drawn.
  const index = same && dismissed === null ? movedTo(previous.index + asked.move, trigger, source) : 0;
  return { dismissed, index, trigger, step };
}
