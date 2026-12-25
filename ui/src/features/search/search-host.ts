import { ChangeDetectionStrategy, Component, inject, output } from '@angular/core';
import { WorkspaceViews } from '../../state/workspace-views';
import type { SearchResult } from '../../engine/bindings';
import { SearchPage } from './search-page';

/** Draws the search page while it is the view of the centre: each time it opens it arrives anew. */
@Component({
  selector: 'vv-search-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [SearchPage],
  template: `@if (views.searchOpen()) { <vv-search-page (opened)="opened.emit($event)" /> }`,
  styles: `:host { display: contents; }`,
})
export class SearchView {
  readonly opened = output<SearchResult>();
  protected readonly views = inject(WorkspaceViews);
}
