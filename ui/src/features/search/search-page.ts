import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, Injector, afterNextRender, computed, effect, inject, output, signal, untracked, viewChild } from '@angular/core';
import { KiIcon, KiIconButton, KiSpinner } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { SearchResult } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { listenTo } from '../../rules/listen-to';
import { filtersOf } from '../../rules/search/search';
import { escapedFromNowhere } from '../../shared/escape';
import { areaName } from '../../rules/search/search-faces';
import { OutsideStore } from '../../state/writing/outside.store';
import { SearchStore } from '../../state/search/search.store';
import { EditorSessionStore } from '../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { SearchDetail } from './search-detail';
import { faceWork } from './search-faces';
import { SearchResults } from './search-results';
import { SearchStates } from './search-states';

/** Below this the detail opens over the list, when she presses a result. */
const NARROW = '(max-width: 899px)';
/** How long after a change in the work the chosen result is asked about again. */
const RECHECK_MS = 120;

/**
 * «Buscar en toda la obra» (P24): the field, the places with their numbers, the results by place and the chosen one at the
 * right. What it holds is the search store's, so it comes back as she left it. Nothing here replaces text or asks the AI.
 */
@Component({
  selector: 'vv-search-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiSpinner, SearchDetail, SearchResults, SearchStates],
  templateUrl: './search-page.html',
  styleUrl: './search-page.css',
  host: { '(keydown.escape)': 'escape($event)', '(document:keydown.escape)': 'adrift($event)' },
})
export class SearchPage {
  readonly opened = output<SearchResult>();
  protected readonly store = inject(SearchStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly engine = inject(Engine);
  private readonly outside = inject(OutsideStore);
  private readonly injector = inject(Injector);
  private readonly destroy = inject(DestroyRef);
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly field = viewChild.required<ElementRef<HTMLInputElement>>('field');
  private readonly page = viewChild.required<ElementRef<HTMLElement>>('page');
  private readonly results = viewChild(SearchResults);
  protected readonly copy = es.search;
  protected readonly faces = faceWork();
  private readonly query = window.matchMedia(NARROW);
  protected readonly narrow = signal(this.query.matches);
  private readonly pressed = signal(false);
  /** Whether the detail is on screen: beside the list, or over it once she presses a result. */
  protected readonly detailShown = computed(() => this.store.chosen() !== null && (!this.narrow() || this.pressed()));
  private readonly chosenOrdinal = computed(() => this.store.chosen()?.ordinal ?? null);
  /** Counts the changes to the work while the page is open. */
  private readonly changes = signal(0);
  private rechecking: ReturnType<typeof setTimeout> | undefined;

  protected readonly words = computed(() => this.store.answer()?.words ?? '');
  protected readonly filters = computed(() => {
    const report = this.store.answer()?.report;
    if (!report || report.counts.total === 0 || this.store.failed()) return [];
    return filtersOf(report.counts, this.store.filter()).map(({ filter, count }) => ({
      filter, label: fill(this.copy.chip, { name: filter === null ? this.copy.all : areaName(filter, this.faces().materialName), count: String(count) }),
    }));
  });

  constructor() {
    const narrowed = (event: MediaQueryListEvent): void => this.narrow.set(event.matches);
    this.query.addEventListener('change', narrowed);
    this.destroy.onDestroy(() => this.query.removeEventListener('change', narrowed));
    void this.store.loadRecent();
    afterNextRender(() => this.arrive());
    this.followChanges();
    this.followChosen();
    const asked = this.store.selectAsked();
    effect(() => {
      if (this.store.selectAsked() !== asked) untracked(() => this.focusField());
    });
  }

  /** The keyboard goes to the field, with its words selected, and the list is where she left it. */
  private arrive(): void {
    const height = this.store.scroll;
    const page = this.page().nativeElement;
    page.scrollTop = height;
    this.focusField();
    // WebKit brings the field that took the keyboard into view a frame later, even asked not to: the list goes back after it.
    requestAnimationFrame(() => requestAnimationFrame(() => (page.scrollTop = height)));
  }

  protected focusField(): void {
    const field = this.field().nativeElement;
    field.focus({ preventScroll: true });
    field.select();
  }

  private followChanges(): void {
    const changed = (): void => this.changes.update((count) => count + 1);
    void listenTo(this.destroy, this.engine.onVersionsChanged, changed);
    void listenTo(this.destroy, this.engine.onBranchChangedOutside, changed);
    void listenTo(this.destroy, this.engine.onOutsideFiles, changed);
    effect(() => {
      this.openWork.work();
      this.session.savedSerial();
      this.outside.rows();
      untracked(changed);
    });
    window.addEventListener('focus', changed);
    this.destroy.onDestroy(() => window.removeEventListener('focus', changed));
  }

  /** The result at the right is asked about when it is shown, and again when the work changes (E97). */
  private followChosen(): void {
    effect(() => {
      const ordinal = this.chosenOrdinal();
      this.changes();
      clearTimeout(this.rechecking);
      if (ordinal === null) return;
      this.rechecking = setTimeout(() => {
        const result = this.store.chosen();
        if (result) void this.store.recheck(result);
      }, RECHECK_MS);
    });
    this.destroy.onDestroy(() => clearTimeout(this.rechecking));
  }

  protected pick(result: SearchResult): void {
    this.store.choose(result.ordinal);
    this.pressed.set(true);
    void this.store.remember();
  }

  protected open(result: SearchResult): void {
    this.store.choose(result.ordinal);
    if (!this.store.verdicts().has(result.ordinal)) this.opened.emit(result);
  }

  protected adrift(event: Event): void {
    if (escapedFromNowhere(event, this.element)) this.escape(event);
  }

  protected escape(event: Event): void {
    if (!this.narrow() || !this.pressed()) return;
    event.stopPropagation();
    this.closeDetail();
  }

  protected closeDetail(): void {
    this.pressed.set(false);
    this.results()?.row(this.chosenOrdinal())?.focus({ preventScroll: true });
  }

  /** ↑ ↓ choose the result before or after, from the field and from the list; the keyboard stays where it was. */
  private walk(delta: number, inList: boolean): void {
    const rows = this.store.listed();
    const next = rows[rows.findIndex((result) => result.ordinal === this.chosenOrdinal()) + delta];
    if (!next) return;
    this.store.choose(next.ordinal);
    const row = this.results()?.row(next.ordinal);
    row?.scrollIntoView({ block: 'nearest' });
    if (inList) row?.focus({ preventScroll: true });
  }

  protected keys(event: KeyboardEvent, inList: boolean): void {
    if (event.isComposing) return;
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      this.walk(event.key === 'ArrowDown' ? 1 : -1, inList);
    } else if (event.key === 'Enter') {
      this.entered(event, inList);
    }
  }

  /** ⌘↵ opens the chosen result; ↵ in the field searches, and on a row it is that row's press. */
  private entered(event: KeyboardEvent, inList: boolean): void {
    const chosen = this.store.chosen();
    if (event.metaKey) {
      event.preventDefault();
      if (chosen) this.open(chosen);
    } else if (!inList) {
      event.preventDefault();
      void this.store.enter();
    }
  }

  protected wrote(): void {
    this.store.type(this.field().nativeElement.value);
  }

  protected empty(): void {
    this.store.type('');
    this.field().nativeElement.focus();
  }

  protected removeChosen(): void {
    const ordinal = this.chosenOrdinal();
    if (ordinal === null) return;
    this.store.remove(ordinal);
    afterNextRender(() => this.results()?.row(this.chosenOrdinal())?.focus({ preventScroll: true }), { injector: this.injector });
  }
}
