import { ChangeDetectionStrategy, Component, inject, output } from '@angular/core';
import { CentreStore } from '../../state/shell/centre.store';
import type { SearchResult } from '../../engine/bindings';
import { SearchPage } from './search-page';

/**
 * Draws the search page while it is the view of the centre: each time it opens it arrives anew. The page's code is no part of
 * the start: it is read once the app is idle.
 */
@Component({
  selector: 'vv-search-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [SearchPage],
  template: `
    @defer (when centre.view() === 'search'; prefetch on idle) {
      @if (centre.view() === 'search') { <vv-search-page (opened)="opened.emit($event)" /> }
    }
  `,
  styles: `:host { display: contents; }`,
})
export class SearchView {
  readonly opened = output<SearchResult>();
  protected readonly centre = inject(CentreStore);
}
