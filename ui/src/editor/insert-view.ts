// The menu that inserts a block, as it is drawn (Insertar, InsertarEstados): its groups, the block the keys are on with a
// preview beside it, and the two lists of a view of the roots. It draws and reports; the editor keeps the focus all the time.
import type { EditorView } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { type InsertMenu, type InsertRow, type InsertSection } from '../rules/writing/insert';
import type { RootKind, RootsStep } from './insert-state';

const copy = es.insert;

/** The space between the line the author types on and the menu, above or below it. */
const GAP = 12;
/** The least room the menu leaves to the edges of the text's scroll area. */
const EDGE = 8;
/** How tall the list is drawn, and the least it shrinks to before it goes above the line. */
const LIST_HEIGHT = 366;
const LIST_LEAST = 160;
/** What the foot takes under the list, with the room around the list. */
const FOOT = 46;

export const OPTION_ID = 'vv-insert-option';
export const FORMS = ['tabla', 'tablero', 'galeria', 'calendario'] as const;
const FORM_ICONS: Readonly<Record<(typeof FORMS)[number], string>> = { tabla: 'table', tablero: 'columns-3', galeria: 'layout-grid', calendario: 'calendar-days' };

export interface MenuEvents {
  pick: (index: number) => void;
  connect: () => void;
  step: (step: RootsStep) => void;
  pickView: (step: RootsStep) => void;
}

function make<K extends keyof HTMLElementTagNameMap>(tag: K, className: string, ...children: (Node | string)[]): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  element.className = className;
  element.append(...children);
  return element;
}

function icon(name: string): HTMLElement {
  const glyph = document.createElement('ki-icon');
  glyph.setAttribute('name', name);
  glyph.setAttribute('aria-hidden', 'true');
  return glyph;
}

/** The nearest box around `element` that scrolls the text: the menu lives inside it, so it scrolls with the line. */
export function scrollArea(element: HTMLElement): HTMLElement | null {
  for (let box = element.parentElement; box; box = box.parentElement) {
    const { overflowY } = getComputedStyle(box);
    if (overflowY === 'auto' || overflowY === 'scroll') return box;
  }
  return null;
}

export class InsertView {
  private readonly box = make('div', 'vv-insert slash-menu');
  private readonly list = make('div', 'vv-ins-list');
  private readonly card = make('div', 'vv-ins');
  private readonly preview = make('div', 'vv-ins-p');
  /** Where the caret was when the menu was put under it. */
  private at = 0;

  constructor(
    private readonly view: EditorView,
    private readonly events: MenuEvents,
  ) {
    this.card.setAttribute('role', 'listbox');
    this.card.setAttribute('aria-label', copy.menu);
    this.card.append(this.list, foot());
    this.box.hidden = true;
    this.box.addEventListener('mousedown', (event) => event.preventDefault());
    this.list.addEventListener('scroll', () => this.fade(), { passive: true });
  }

  hide(): void {
    this.box.hidden = true;
  }

  /** The blocks, with the one at `active` chosen. */
  show(pos: number, menu: InsertMenu, active: number): void {
    let at = 0;
    const row = (item: InsertRow): HTMLElement => {
      const index = at++;
      return this.row(item, index, index === active);
    };
    const section = ({ title, rows }: InsertSection): HTMLElement[] => [...(title ? [make('div', 'vv-ins-h', title)] : []), ...rows.map(row)];
    this.list.replaceChildren(...(menu.none ? [make('div', 'vv-ins-none', menu.none)] : []), ...menu.sections.flatMap(section), ...(menu.needsAi ? [this.connect(menu.needsAi)] : []));
    const chosen = menu.sections.flatMap(({ rows }) => rows)[active];
    if (chosen?.about) this.preview.replaceChildren(sketch(chosen.icon), chosen.about);
    this.box.replaceChildren(this.card, ...(chosen?.about ? [this.preview] : []));
    this.place(pos);
    this.keepInSight();
    this.fade();
  }

  /** The two lists of a view of the roots. */
  showViews(pos: number, kinds: readonly RootKind[], step: RootsStep): void {
    const kindRow = (kind: RootKind, index: number): HTMLElement =>
      choice({ icon: kind.icon, label: kind.label, key: String(kind.count), on: index === step.kind, held: step.on === 'kinds' }, () => this.events.step({ ...step, kind: index, on: 'forms' }));
    const formRow = (form: (typeof FORMS)[number], index: number): HTMLElement =>
      choice({ icon: FORM_ICONS[form], label: copy.forms[form], on: index === step.form, held: step.on === 'forms' }, () => this.events.pickView({ ...step, form: index }));
    this.box.replaceChildren(
      column(copy.whichRoots, 'vv-ins-kinds', kinds.map(kindRow)),
      column(copy.whichForm, 'vv-ins-forms', FORMS.map(formRow)),
    );
    this.place(pos);
  }

  private connect(line: string): HTMLElement {
    const button = document.createElement('ki-button');
    button.setAttribute('variant', 'ghost');
    button.setAttribute('size', 'xs');
    button.textContent = copy.connect;
    button.addEventListener('click', () => this.events.connect());
    return make('div', 'vv-ins-ai', make('span', '', line), button);
  }

  private row(item: InsertRow, at: number, active: boolean): HTMLElement {
    const label = make('span', '');
    if (item.hit) {
      const [from, to] = item.hit;
      label.append(item.label.slice(0, from), make('mark', '', item.label.slice(from, to)), item.label.slice(to));
    } else {
      label.append(item.label);
    }
    const row = make('button', 'vv-ins-i', icon(item.icon), label, ...(item.key ? [make('span', 'vv-ins-k', item.key)] : []));
    row.type = 'button';
    row.id = `${OPTION_ID}-${at}`;
    row.tabIndex = -1;
    row.setAttribute('role', 'option');
    row.setAttribute('aria-selected', String(active));
    row.dataset['action'] = item.id;
    if (active) row.dataset['active'] = '';
    if (item.off) row.setAttribute('aria-disabled', 'true');
    row.addEventListener('click', () => this.events.pick(at));
    return row;
  }

  /**
   * Under the line the author is typing on, and above it when the text's area has no room below. Showing it can give the area
   * a scroll bar, which moves the text: it is then placed again.
   */
  private place(pos: number): void {
    this.settle(pos);
    if (this.view.coordsAtPos(pos).left !== this.at) this.settle(pos);
  }

  private settle(pos: number): void {
    const area = scrollArea(this.view.dom);
    if (!area) return;
    if (this.box.parentElement !== area) area.append(this.box);
    this.box.hidden = false;
    const caret = this.view.coordsAtPos(pos);
    const frame = area.getBoundingClientRect();
    const below = frame.top + area.clientHeight - caret.bottom - GAP - EDGE;
    const above = caret.top - frame.top - GAP - EDGE;
    this.list.style.maxHeight = `${LIST_HEIGHT}px`;
    const flip = below < this.box.offsetHeight && below < LIST_LEAST + FOOT && above > below;
    this.list.style.maxHeight = `${Math.max(LIST_LEAST, Math.min(LIST_HEIGHT, Math.floor((flip ? above : below) - FOOT)))}px`;
    const origin = this.box.offsetParent instanceof HTMLElement ? this.box.offsetParent : area;
    const base = origin.getBoundingClientRect();
    const right = frame.left + area.clientWidth - EDGE;
    // What is typed is marked in the text: the menu starts where the mark does.
    const line = this.view.dom.querySelector('.vv-ins-query')?.getBoundingClientRect().left ?? caret.left;
    const left = Math.max(frame.left + EDGE, Math.min(line, right - this.card.offsetWidth));
    this.preview.hidden = left + this.box.scrollWidth > right;
    const top = flip ? caret.top - GAP - this.box.offsetHeight : caret.bottom + GAP;
    this.at = this.view.coordsAtPos(pos).left;
    this.box.style.left = `${Math.round(left - base.left + origin.scrollLeft)}px`;
    this.box.style.top = `${Math.round(top - base.top + origin.scrollTop)}px`;
  }

  /** Keeps the chosen row in sight by moving the menu's own list, never the window or the text. */
  private keepInSight(): void {
    const item = this.list.querySelector<HTMLElement>('[data-active]');
    if (!item) return;
    const first = this.list.querySelector('.vv-ins-i') === item;
    const top = first ? 0 : item.offsetTop - this.list.offsetTop;
    const bottom = item.offsetTop - this.list.offsetTop + item.offsetHeight;
    if (top < this.list.scrollTop) this.list.scrollTop = top;
    else if (bottom > this.list.scrollTop + this.list.clientHeight) this.list.scrollTop = bottom - this.list.clientHeight + 6;
  }

  /** The list fades at its foot while there is more under it. */
  private fade(): void {
    const { list } = this;
    list.toggleAttribute('data-more', list.scrollTop + list.clientHeight < list.scrollHeight - 1);
  }

  destroy(): void {
    this.box.remove();
  }
}

/** What the keys do, under the list. */
function foot(): HTMLElement {
  const key = (name: string, does: string): HTMLElement => make('span', '', make('span', 'vv-kbd', name), does);
  return make('div', 'vv-ins-f', key('↑↓', copy.move), key('↵', copy.choose), key('esc', copy.close));
}

/** The block between two lines of text, as the drawing of the scene break has it. */
function sketch(name: string): HTMLElement {
  const line = (): HTMLElement => make('span', 'vv-ins-line');
  const mark = name === 'asterisk' ? make('span', 'vv-ins-stars', '***') : icon(name);
  return make('div', 'vv-ins-pv', line(), line(), mark, line());
}

interface Choice {
  icon: string;
  label: string;
  key?: string;
  on: boolean;
  /** Whether the keys are on this list. */
  held: boolean;
}

function choice(item: Choice, pick: () => void): HTMLElement {
  const row = make('button', 'vv-mi', icon(item.icon), item.label, ...(item.key ? [make('span', 'vv-mi-key', item.key)] : []));
  row.type = 'button';
  row.tabIndex = -1;
  row.setAttribute('role', 'option');
  row.setAttribute('aria-selected', String(item.on));
  if (item.on) row.dataset['active'] = '';
  if (item.on && item.held) row.dataset['held'] = '';
  row.addEventListener('click', pick);
  return row;
}

function column(title: string, className: string, rows: HTMLElement[]): HTMLElement {
  const menu = make('div', `vv-menu ${className}`, make('div', 'vv-menu-label', title), ...rows);
  menu.setAttribute('role', 'listbox');
  menu.setAttribute('aria-label', title);
  return menu;
}
