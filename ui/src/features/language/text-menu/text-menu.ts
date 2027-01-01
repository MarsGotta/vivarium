import {
  ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterRenderEffect, computed, effect, inject, input, output, signal, untracked, viewChild,
} from '@angular/core';
import { es, fill } from '../../../copy/es';
import type { RootChoice } from '../../../editor/prose-menu';
import type { SpellingTarget } from '../../../editor/spelling-marks';
import type { EditAction, LookUpIn, PasteOffer, WordEntry } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { type TextAction, lookUpWord, textRows, textShortcut } from '../../../rules/language/text-menu';
import { SpellingStore } from '../../../state/language/spelling.store';
import { TextMenuStore } from '../../../state/language/text-menu.store';
import { type HeldSelection, type TextPlace, holdSelection, placeAt, placeAtCaret, placeOn, restoreSelection } from './text-place';
import { WordCard } from './word-card';

interface MenuRow {
  readonly label: string;
  readonly keys: string | null;
  readonly off: boolean;
  readonly run: () => void;
  /** Which of the five every text has, or the first root's «Abrir la raíz», for its shortcut. */
  readonly action?: TextAction | 'openRoot';
}

type Shown =
  | { readonly kind: 'menu'; readonly place: TextPlace; readonly groups: readonly (readonly MenuRow[])[] }
  | { readonly kind: 'card'; readonly place: TextPlace; readonly word: string; readonly entry: WordEntry | null };

/** Every kind, when the clipboard does not say what it holds: pasting nothing does nothing. */
const ANYTHING: PasteOffer = { words: true, files: true };
/** The air kept between the menu and the edge of the window. */
const EDGE = 8;

/**
 * The menu of the right button over a text, and the card of «Consultar» (ClicDerecho, ClicDerechoEstados, E81): one for the whole
 * window, in the editors, the chat and the fields. The menu macOS would open never does.
 */
@Component({
  selector: 'vv-text-menu',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [WordCard],
  templateUrl: './text-menu.html',
  styleUrl: './text-menu.css',
  host: { '(document:contextmenu)': 'pressed($event)', '(window:blur)': 'close()', '(window:resize)': 'close()' },
})
export class TextMenu {
  private readonly engine = inject(Engine);
  private readonly spelling = inject(SpellingStore);
  private readonly store = inject(TextMenuStore);
  private readonly home = inject<ElementRef<HTMLElement>>(ElementRef);
  /** The open tree, which says whether its misspellings are underlined; none in Ajustes or the library. */
  readonly work = input<string | null>(null);
  readonly createRoot = output<string>();
  protected readonly copy = es.textMenu;
  protected readonly shown = signal<Shown | null>(null);
  /** The row the keyboard is on. The keyboard itself stays in the text, which keeps its selection and is not taken for left. */
  protected readonly active = signal<number | null>(null);
  protected readonly rows = computed(() => {
    const shown = this.shown();
    return shown?.kind === 'menu' ? shown.groups.flat() : [];
  });
  protected readonly said = computed(() => {
    const at = this.active();
    return at === null ? '' : this.rows()[at]?.label ?? '';
  });
  private readonly layer = viewChild.required<ElementRef<HTMLElement>>('layer');
  private held: HeldSelection | null = null;
  private moved = false;
  private serial = 0;

  constructor() {
    this.listen('mousedown', (event) => this.hold(event as MouseEvent));
    this.listen('contextmenu', (event) => {
      this.moved = this.held !== null && restoreSelection(event, this.held);
    });
    this.listen('keydown', (event) => this.key(event as KeyboardEvent));
    this.listen('pointerdown', (event) => this.leave(event));
    this.listen('wheel', (event) => this.leave(event));
    effect(() => this.store.open.set(this.shown() !== null));
    effect(() => {
      const mark = this.store.asked();
      if (!mark) return;
      this.store.asked.set(null);
      const place = placeOn(mark);
      if (place) untracked(() => void this.open(place));
    });
    afterRenderEffect(() => {
      const shown = this.shown();
      if (shown) this.stand(shown.place);
    });
  }

  /** Hears it before the text does, wherever the press or the key goes. */
  private listen(event: string, heard: (event: Event) => void): void {
    const options = { capture: true, passive: event === 'wheel' };
    document.addEventListener(event, heard, options);
    inject(DestroyRef).onDestroy(() => document.removeEventListener(event, heard, options));
  }

  private hold(event: MouseEvent): void {
    const right = event.button === 2 || (event.button === 0 && event.ctrlKey);
    this.held = right ? holdSelection(event) : null;
  }

  protected pressed(event: MouseEvent): void {
    const held = this.held;
    this.held = null;
    // A row of the tree, a card or the map has its own menu.
    if (event.defaultPrevented) return;
    event.preventDefault();
    if (inside(event)) return;
    this.close();
    const place = placeAt(event, held, this.moved);
    if (place) void this.open(place);
  }

  private leave(event: Event): void {
    if (this.shown() && !inside(event)) this.close();
  }

  private async open(place: TextPlace): Promise<void> {
    const serial = ++this.serial;
    const work = this.work();
    // Everything comes before the menu does, so that no row moves under the pointer.
    const [offer, underlined, guesses, roots] = await Promise.all([
      this.engine.pasteOffer().catch(() => ANYTHING),
      work === null ? null : this.spelling.isUnderlined(work),
      place.spelled ? this.spelling.suggest(place.spelled.word) : [],
      place.roots(),
    ]);
    if (serial !== this.serial) return;
    const own = place.spelled ? [this.spelledRows(place, place.spelled, guesses)] : roots.map((root) => this.rootRows(root, roots.length > 1, root === roots[0]));
    const common = textRows({ ...place, offer, underlined }).map((group) =>
      group.map((row): MenuRow => ({ ...row, run: () => void this.act(row.action, place, underlined === false) })));
    this.active.set(own.length ? 0 : null);
    this.shown.set({ kind: 'menu', place, groups: [...own, ...common] });
  }

  private spelledRows(place: TextPlace, target: SpellingTarget, guesses: readonly string[]): MenuRow[] {
    const { word } = target;
    const work = this.work();
    return [
      ...guesses.map((guess) => plain(guess, () => place.replace(target, guess))),
      plain(es.spelling.addMarked, () => void this.spelling.change({ kind: 'add', word })),
      { ...plain(es.spelling.ignoreInTree, () => void (work && this.spelling.ignore(work, word))), off: work === null },
    ];
  }

  /** What is done with a name; which root it is said only when there are several to choose from. */
  private rootRows({ name, open, ask, dismiss }: RootChoice, several: boolean, first: boolean): MenuRow[] {
    const label = several ? fill(es.mentions.openNamed, { name }) : this.copy.openRoot;
    return [
      first ? { ...plain(label, open), keys: this.copy.openRootKeys, action: 'openRoot' } : plain(label, open),
      { ...plain(fill(es.mentions.askAbout, { name }), ask ?? (() => undefined)), off: ask === null },
      plain(fill(es.mentions.dismiss, { name }), dismiss),
    ];
  }

  protected choose(row: MenuRow | undefined): void {
    const shown = this.shown();
    if (!row || row.off || !shown) return;
    this.close();
    shown.place.focus();
    row.run();
  }

  private async act(action: TextAction, place: TextPlace, hidden: boolean): Promise<void> {
    if (action === 'lookUp') return this.lookUp(lookUpWord(place), place);
    if (action === 'spelling') return this.toggleSpelling(hidden);
    return this.edit(action);
  }

  private async edit(action: EditAction): Promise<void> {
    await this.store.edit(action).catch(() => undefined);
  }

  private async toggleSpelling(on: boolean): Promise<void> {
    const work = this.work();
    if (work !== null) await this.spelling.underline(work, on);
  }

  private async lookUp(word: string | null, place: TextPlace): Promise<void> {
    if (word === null) return;
    const serial = ++this.serial;
    const entry = await this.engine.lookUpWord(word).catch(() => null);
    if (serial === this.serial) this.shown.set({ kind: 'card', place, word, entry });
  }

  /** «Abrir en Diccionario» and «Buscar en la web» leave the card open when the Mac could not open them. */
  protected async openWord(word: string, where: LookUpIn): Promise<void> {
    const card = this.shown();
    // The Mac may take its time: a menu or a card asked for meanwhile is not this one to close.
    await this.engine.openWord(word, where).then(() => this.shown() === card && this.close(), () => undefined);
  }

  protected newRoot(word: string): void {
    this.close();
    this.createRoot.emit(word);
  }

  protected close(): void {
    this.serial += 1;
    if (!this.shown()) return;
    this.shown.set(null);
    const layer = this.layer().nativeElement;
    layer.hidePopover();
    // The dialog it was moved into may go before it opens again.
    this.home.nativeElement.append(layer);
  }

  private key(event: KeyboardEvent): void {
    const shown = this.shown();
    if (shown) {
      if (event.key === 'Escape') this.dismiss(event, shown.place);
      else if (shown.kind === 'menu') this.menuKey(event);
      return;
    }
    const asked = textShortcut(event);
    if (asked) void this.shortcut(asked, event);
  }

  private dismiss(event: KeyboardEvent, place: TextPlace): void {
    taken(event);
    this.close();
    place.focus();
  }

  private async shortcut(asked: 'menu' | 'lookUp' | 'spelling', event: KeyboardEvent): Promise<void> {
    if (asked === 'spelling') {
      const work = this.work();
      taken(event);
      if (work !== null) await this.toggleSpelling(!await this.spelling.isUnderlined(work));
      return;
    }
    const place = placeAtCaret(event);
    // Anywhere else the key belongs to the row or the card that has the keyboard.
    if (!place) return;
    taken(event);
    await (asked === 'menu' ? this.open(place) : this.lookUp(lookUpWord(place), place));
  }

  private menuKey(event: KeyboardEvent): void {
    const row = this.rowOf(event);
    if (row !== null) {
      taken(event);
      this.choose(row);
    } else if (event.metaKey || event.ctrlKey) {
      // Any other shortcut is the text's or the app's: the menu makes room for it.
      if (event.key !== 'Meta' && event.key !== 'Control') this.close();
    } else {
      taken(event);
      this.walk(event.key);
    }
  }

  /** The row a key press chooses: the one the keyboard is on, or the one whose shortcut it is. */
  private rowOf(event: KeyboardEvent): MenuRow | null {
    const rows = this.rows();
    const shortcut = event.metaKey && event.key === 'Enter' ? 'openRoot' : textShortcut(event);
    if (shortcut) return rows.find(({ action }) => action === shortcut) ?? null;
    const at = this.active();
    return at !== null && (event.key === 'Enter' || event.key === ' ') ? rows[at] ?? null : null;
  }

  /** Up and down go round the rows that can be used; the dimmed ones are passed by. */
  private walk(key: string): void {
    const usable = this.rows().flatMap(({ off }, index) => (off ? [] : [index]));
    const at = usable.indexOf(this.active() ?? -1);
    const to = { ArrowDown: at + 1, ArrowUp: at < 0 ? usable.length - 1 : at - 1, Home: 0, End: usable.length - 1 }[key];
    if (key === 'Tab') this.close();
    if (to !== undefined) this.active.set(usable[(to + usable.length) % usable.length] ?? null);
  }

  /** The place of a row among all of them, whatever its group. */
  protected indexOf(row: MenuRow): number {
    return this.rows().indexOf(row);
  }

  /** Draws the layer over everything, beside its word and within the window. */
  private stand({ point, dialog }: TextPlace): void {
    const layer = this.layer().nativeElement;
    // What is outside an open dialog cannot be pressed: the menu of a text in one stands in it.
    if (dialog && !dialog.contains(layer)) dialog.append(layer);
    if (!layer.matches(':popover-open')) layer.showPopover();
    const { offsetWidth: width, offsetHeight: height } = layer;
    const below = point.top + height + EDGE <= window.innerHeight;
    layer.style.left = `${Math.max(EDGE, Math.min(point.left, window.innerWidth - width - EDGE))}px`;
    layer.style.top = `${Math.max(EDGE, below ? point.top : point.above - height)}px`;
  }
}

const plain = (label: string, run: () => void): MenuRow => ({ label, keys: null, off: false, run });

const inside = (event: Event): boolean => event.target instanceof Element && event.target.closest('[data-text-menu]') !== null;

function taken(event: Event): void {
  event.preventDefault();
  event.stopImmediatePropagation();
}
