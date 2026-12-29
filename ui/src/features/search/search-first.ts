import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { introWords } from '../../rules/search-faces';
import { SearchStore } from '../../state/search.store';
import { WorkViewsStore } from '../../state/work-views.store';

/** Before she searches: what is looked at, and the last words she looked for (BuscarInicio). */
@Component({
  selector: 'vv-search-first',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  template: `
    <div class="first">
      <p class="intro">{{ intro() }}</p>
      @if (store.recent().length) {
        <div class="recent-head">
          <b>{{ copy.recent }}</b>
          <ki-button variant="quaternary" size="xs" (click)="forget()">{{ copy.forget }}</ki-button>
        </div>
        @for (words of store.recent(); track words) {
          <button type="button" class="vv-plain recent" (click)="searchFor(words)"><ki-icon name="history" aria-hidden="true" />{{ words }}</button>
        }
      }
    </div>
  `,
  styleUrl: './search-first.css',
})
export class SearchFirst {
  /** She used one of its buttons: the keyboard goes back to the field. */
  readonly used = output<void>();
  protected readonly store = inject(SearchStore);
  protected readonly copy = es.search;
  private readonly views = inject(WorkViewsStore);
  protected readonly intro = computed(() => introWords(this.views.shown().includes('material') ? this.views.materialName() : null));

  protected searchFor(words: string): void {
    this.store.words.set(words);
    void this.store.enter();
    this.used.emit();
  }

  protected forget(): void {
    void this.store.forget();
    this.used.emit();
  }
}
