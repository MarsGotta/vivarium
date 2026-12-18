// The menu a block's handle opens: move it, copy it, take it away and, in a document, turn it into another kind. A Kimen
// menu anchored to the grip; it only lists what is possible for the blocks it was opened for and reports what was chosen.
import { es } from '../copy/es';
import { type BlockRange, isFixed } from './block-ops';
import type { Scope } from './item-ops';
import type { ConvertAction } from './slash-menu';

/** The kinds the menu turns a block into, by the value of their entry. */
export const KINDS: Readonly<Record<string, ConvertAction>> = { text: 'text', h1: 'h1', bullet: 'bullet', quote: 'quote' };

/** The kinds of block the editor turns into the others: a table, a code block or a read-only block stays as it is. */
const CONVERTIBLE = new Set(['paragraph', 'heading', 'bulletList', 'orderedList', 'taskList', 'blockquote']);

/** The entry of each kind; the plain block is «Texto» everywhere, as in the «/» menu. */
const KIND_ENTRIES: Record<ConvertAction, () => Entry> = {
  text: () => ({ value: 'text', label: es.formatting.text, icon: 'type' }),
  h1: () => ({ value: 'h1', label: es.blocks.toTitle, icon: 'heading-1' }),
  bullet: () => ({ value: 'bullet', label: es.blocks.toList, icon: 'list' }),
  quote: () => ({ value: 'quote', label: es.blocks.toQuote, icon: 'quote' }),
};

interface Entry {
  value: string;
  label: string;
  icon: string;
  disabled?: boolean;
  shortcut?: string;
  danger?: boolean;
}

function item(entry: Entry): HTMLElement {
  const row = document.createElement('ki-menu-item');
  row.setAttribute('value', entry.value);
  if (entry.disabled) row.setAttribute('disabled', '');
  if (entry.shortcut) row.setAttribute('shortcut', entry.shortcut);
  if (entry.danger) row.setAttribute('tone', 'danger');
  const glyph = document.createElement('ki-icon');
  glyph.setAttribute('slot', 'start');
  glyph.setAttribute('name', entry.icon);
  glyph.setAttribute('size', 'sm');
  row.append(glyph, entry.label);
  return row;
}

export class HandleMenu {
  readonly element = document.createElement('ki-menu');
  /** The blocks the menu was opened for. */
  range: BlockRange | null = null;

  constructor(
    anchor: string,
    private readonly hooks: { convertKinds: () => ConvertAction[] },
    private readonly choose: (action: string) => void,
    private readonly closed: () => void,
  ) {
    this.element.setAttribute('anchor', anchor);
    this.element.setAttribute('label', es.blocks.menuLabel);
    this.element.setAttribute('placement', 'bottom-start');
    this.element.addEventListener('ki-select', (event) => {
      const value = (event as CustomEvent<{ value: string }>).detail.value;
      this.element.removeAttribute('open');
      (this.element as HTMLElement & { open: boolean }).open = false;
      this.choose(value);
    });
    // The menu closes by itself on Esc or a click outside: nothing is chosen, and the block stops being marked.
    new MutationObserver(() => {
      if (this.isOpen()) return;
      this.range = null;
      this.closed();
    }).observe(this.element, { attributes: true, attributeFilter: ['open'] });
  }

  isOpen(): boolean {
    return (this.element as HTMLElement & { open?: boolean }).open === true;
  }

  /** Lists what the blocks of `range` allow, for the grip's own press or key to open under it. */
  fill(scope: Scope, range: BlockRange): void {
    this.range = range;
    const copy = es.blocks;
    const first = scope.siblings[range.from]?.node;
    const all = range.to - range.from + 1 >= scope.siblings.length;
    const entries: Entry[] = [
      { value: 'up', label: copy.moveUp, icon: 'arrow-up', disabled: range.from <= scope.floor, shortcut: '⌘⇧↑' },
      { value: 'down', label: copy.moveDown, icon: 'arrow-down', disabled: range.to >= scope.siblings.length - 1, shortcut: '⌘⇧↓' },
      { value: 'duplicate', label: copy.duplicate, icon: 'copy', shortcut: scope.inside ? undefined : '⌘D' },
      { value: 'remove', label: copy.remove, icon: 'trash-2', disabled: scope.inside && all, danger: true, shortcut: '⌫' },
    ];
    this.element.replaceChildren(...entries.map(item));
    const kinds = this.hooks.convertKinds();
    if (kinds.length > 0 && !scope.inside && range.from === range.to && first && !isFixed(first) && CONVERTIBLE.has(first.type.name)) {
      const group = document.createElement('ki-menu-group');
      group.setAttribute('label', copy.turnInto);
      group.append(...kinds.map((kind) => item(KIND_ENTRIES[kind]())));
      this.element.append(document.createElement('ki-divider'), group);
    }
  }

  /** Shuts the menu and forgets the blocks it was filled for. */
  close(): void {
    this.range = null;
    (this.element as HTMLElement & { open: boolean }).open = false;
  }
}
