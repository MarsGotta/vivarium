// The menu a block's handle opens (P20): turn it into another kind, comment on it, copy it, move it and take it away. A Kimen
// menu anchored to the grip; it only lists what is possible for the blocks it was opened for and reports what was chosen.
import { addToRoot } from '../copy/add-to-root';
import { es } from '../copy/es';
import { FIXED, MEDIA } from '../rules/writing/blocks';
import { INSERT_ITEMS } from '../rules/writing/insert';
import { DRAWN, TABLE, TASK_LIST } from '../rules/writing/rich';
import { type Form, formsOf } from './block-convert';
import type { BlockRange } from './block-ops';
import type { Scope } from './item-ops';
import { isKept } from './work-marks';
import type { Node as ProseNode } from '@tiptap/pm/model';

const TURN = 'turnInto';
const FORM = 'form:';

interface Entry {
  value: string;
  label: string;
  icon: string;
  disabled?: boolean;
  shortcut?: string;
  danger?: boolean;
  /** Opens a list of its own. */
  opens?: boolean;
}

function glyph(name: string, slot: 'start' | 'end'): HTMLElement {
  const icon = document.createElement('ki-icon');
  icon.setAttribute('slot', slot);
  icon.setAttribute('name', name);
  icon.setAttribute('size', 'sm');
  return icon;
}

function item(entry: Entry): HTMLElement {
  const row = document.createElement('ki-menu-item');
  row.setAttribute('value', entry.value);
  if (entry.disabled) row.setAttribute('disabled', '');
  if (entry.shortcut) row.setAttribute('shortcut', entry.shortcut);
  if (entry.danger) row.setAttribute('tone', 'danger');
  row.append(glyph(entry.icon, 'start'), entry.label);
  if (entry.opens) row.append(glyph('chevron-right', 'end'));
  return row;
}

function formItem(form: Form): HTMLElement {
  const { icon, key } = INSERT_ITEMS.find(({ id }) => id === form)!;
  return item({ value: `${FORM}${form}`, label: es.insert.blocks[form].label, icon, shortcut: key });
}

/** The kind an action of the menu turns a block into, or null when it does something else. */
export function formOf(action: string): Form | null {
  return action.startsWith(FORM) ? (action.slice(FORM.length) as Form) : null;
}

/** The rows of a table and the tasks of a list cover the whole block: the menu of one of them says what goes out of the block. */
function rowsOf(scope: Scope, holder: ProseNode | null): ProseNode | null {
  return scope.inside && holder !== null && [TABLE, TASK_LIST].includes(holder.type.name) ? holder : null;
}

export class HandleMenu {
  readonly element = document.createElement('ki-menu') as HTMLElement & { open: boolean };
  /** The blocks the menu was opened for. */
  range: BlockRange | null = null;
  private forms: Form[] = [];
  /** The list of kinds is taking the place of the menu: it has not been closed. */
  private turning = false;

  constructor(
    anchor: string,
    private readonly hooks: { comment?: () => void; release?: () => boolean | null },
    private readonly choose: (action: string) => void,
    private readonly closed: () => void,
  ) {
    this.element.setAttribute('anchor', anchor);
    this.element.setAttribute('label', es.blocks.menuLabel);
    this.element.setAttribute('placement', 'bottom-start');
    this.element.addEventListener('ki-select', (event) => {
      const value = (event as CustomEvent<{ value: string }>).detail.value;
      if (value === TURN) {
        this.showForms();
        return;
      }
      this.element.removeAttribute('open');
      this.element.open = false;
      this.choose(value);
    });
    // The menu closes by itself on Esc or a click outside: nothing is chosen, and the block stops being marked.
    new MutationObserver(() => {
      if (this.isOpen() || this.turning) return;
      this.range = null;
      this.closed();
    }).observe(this.element, { attributes: true, attributeFilter: ['open'] });
  }

  isOpen(): boolean {
    return this.element.open === true;
  }

  /** Lists what the blocks of `range` allow, for the grip's own press or key to open under it. */
  fill(scope: Scope, range: BlockRange, holder: ProseNode | null): void {
    this.range = range;
    const copy = es.blocks;
    const all = range.to - range.from + 1 >= scope.siblings.length;
    const about = this.about(scope, range, holder);
    const place: Entry[] = [
      { value: 'duplicate', label: copy.duplicate, icon: 'copy', shortcut: scope.inside ? undefined : '⌘D' },
      { value: 'up', label: copy.moveUp, icon: 'arrow-up', disabled: range.from <= scope.floor, shortcut: '⌥↑' },
      { value: 'down', label: copy.moveDown, icon: 'arrow-down', disabled: range.to >= scope.siblings.length - 1, shortcut: '⌥↓' },
    ];
    const remove: Entry = { value: 'remove', label: copy.remove, icon: 'trash-2', disabled: scope.inside && all, danger: true, shortcut: '⌫' };
    const line = (): HTMLElement => document.createElement('ki-divider');
    this.element.replaceChildren(...about.map(item), ...(about.length > 0 ? [line()] : []), ...place.map(item), line(), item(remove));
  }

  /** What is done with one whole block, and not with several or with an item of a list. */
  private about(scope: Scope, range: BlockRange, holder: ProseNode | null): Entry[] {
    const copy = es.blocks;
    const alone = scope.inside || range.from !== range.to ? null : scope.siblings[range.from]?.node;
    this.forms = alone ? formsOf(alone) : [];
    const entries: Entry[] = [];
    if (this.forms.length > 0) entries.push({ value: TURN, label: copy.turnInto, icon: 'repeat', opens: true });
    entries.push(...this.wholeEntries(scope, alone));
    return entries.concat(this.releaseEntries(scope, holder, alone));
  }

  /** «Añadir a una raíz», which takes several blocks at once too but no item of a list and no row of a table, and «Comentar». */
  private wholeEntries(scope: Scope, alone: ProseNode | null | undefined): Entry[] {
    const entries: Entry[] = scope.inside ? [] : [{ value: 'root', label: addToRoot.menu, icon: 'network', shortcut: addToRoot.shortcut }];
    if (alone?.textContent.trim() && this.hooks.comment) entries.push({ value: 'comment', label: es.blocks.comment, icon: 'message-square-plus', shortcut: '⇧⌘M' });
    return entries;
  }

  /** «Solo para mí» on a block that goes out, «Que salga» on one that stays; a picture or a chart has no file to go out in. */
  private releaseEntries(scope: Scope, holder: ProseNode | null, block: ProseNode | null | undefined): Entry[] {
    const alone = rowsOf(scope, holder) ?? block;
    const textOnly = this.hooks.release?.() ?? null;
    if (textOnly === null || !alone || [FIXED, DRAWN, MEDIA].includes(alone.type.name)) return [];
    return [isKept(alone, textOnly)
      ? { value: 'release', label: es.blocks.goesOut, icon: 'send' }
      : { value: 'release', label: es.blocks.onlyMe, icon: 'lock' }];
  }

  /** «Convertir en»: the kinds the block can be, in the place of the menu and under the same grip. */
  private showForms(): void {
    const { range } = this;
    this.turning = true;
    const group = document.createElement('ki-menu-group');
    group.setAttribute('label', es.blocks.turnInto);
    group.append(...this.forms.map(formItem));
    this.element.replaceChildren(group);
    requestAnimationFrame(() => {
      this.range = range;
      this.element.open = true;
      this.turning = false;
    });
  }

  /** Shuts the menu and forgets the blocks it was filled for. */
  close(): void {
    this.range = null;
    this.element.open = false;
  }
}
