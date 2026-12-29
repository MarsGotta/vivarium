import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { totalOf } from '../../rules/search';
import { areaName, unreadNames } from '../../rules/search-faces';
import { SearchStore } from '../../state/search.store';
import { WorkViewsStore } from '../../state/work-views.store';
import { SearchFirst } from './search-first';

/** Which of the things that are not results the page says. */
type State = 'failed' | 'phrase' | 'none' | 'elsewhere' | 'waiting' | 'first' | null;

/**
 * What the page says when it has no results to list: before a search, while the first one takes long, when nothing is found
 * and when the search does not answer (BuscarInicio, BuscarEstados). Over any of them, what could not be looked at.
 */
@Component({
  selector: 'vv-search-states',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, SearchFirst],
  templateUrl: './search-states.html',
  styleUrl: './search-states.css',
})
export class SearchStates {
  /** She used one of its buttons: the keyboard goes back to the field. */
  readonly used = output<void>();
  protected readonly store = inject(SearchStore);
  private readonly views = inject(WorkViewsStore);
  protected readonly copy = es.search;
  private readonly report = computed(() => this.store.answer()?.report ?? null);

  protected readonly state = computed<State>(() => {
    if (this.store.failed()) return 'failed';
    const report = this.report();
    if (!report) return this.store.searching() ? 'waiting' : 'first';
    if (report.counts.total === 0) return report.words.length ? 'phrase' : 'none';
    const filter = this.store.filter();
    return filter !== null && totalOf(report.counts, filter) === 0 ? 'elsewhere' : null;
  });
  protected readonly unread = computed(() => {
    const report = this.report();
    if (!report?.unread.length) return null;
    return fill(report.counts.total ? this.copy.unread : this.copy.unreadOne, { names: unreadNames(report.unread) });
  });
  protected readonly alone = computed(() => (this.report()?.words ?? []).map(({ word, count }) => ({ word, label: fill(this.copy.word, { word, count: String(count) }) })));
  protected readonly noneTitle = computed(() => fill(this.copy.none, { words: this.store.answer()?.words ?? '' }));
  protected readonly nothingIn = computed(() => {
    const filter = this.store.filter();
    return filter === null ? '' : fill(this.copy.nothingIn, { area: areaName(filter, this.views.materialName()) });
  });
  protected readonly seeAll = computed(() => {
    const total = this.report()?.counts.total ?? 0;
    return total === 1 ? this.copy.seeOne : fill(this.copy.seeAll, { count: String(total) });
  });

  protected searchFor(words: string): void {
    this.store.words.set(words);
    void this.store.enter();
    this.used.emit();
  }

  protected everywhere(): void {
    this.store.filter.set(null);
    this.used.emit();
  }

  protected retry(): void {
    void this.store.run();
    this.used.emit();
  }

  /** The status bar's «Salud», where what cannot be read is told. */
  protected health(): void {
    (document.getElementById('project-health-details') as (HTMLElement & { showPopover?: () => void }) | null)?.showPopover?.();
  }
}
