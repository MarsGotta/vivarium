import { ChangeDetectionStrategy, Component, computed, inject, output, resource, viewChild } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import type { ViewName } from '../../rules/history';
import { WorkStore } from '../../state/work.store';
import { WorkspaceViews } from '../../state/workspace-views';
import { RootNavigator } from '../roots';

/**
 * The tab Raíces of the lateral, as PropLateral draws it: the search of the roots, the views of the work's world, and the
 * roots by type, which are the source of the truth.
 */
@Component({
  selector: 'vv-navigator-roots',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, RootNavigator],
  templateUrl: './navigator-roots.html',
  styleUrl: './navigator-mode.css',
})
export class NavigatorRoots {
  protected readonly store = inject(WorkStore);
  protected readonly views = inject(WorkspaceViews);
  protected readonly copy = es.navigator;
  protected readonly timelineCopy = es.timeline;
  protected readonly canonCopy = es.canon;
  /** Whether the work's kit tells the story's own time: a work that does not has no timeline to open. */
  protected readonly storyTime = computed(() => this.store.work()?.storyTime ?? true);
  /** A view of the work the lateral asks the workspace to open in the centre. */
  readonly view = output<ViewName>();
  /** A place the lateral opened, so that any view standing in the centre gives way to it. */
  readonly opened = output<void>();

  private readonly list = viewChild(RootNavigator);
  private readonly engine = inject(Engine);
  /** How many transcripts the canon keeps, beside its row (PropLateral, «Canon · 8 episodios»); nothing when it has none. */
  private readonly canon = resource({
    params: () => {
      const work = this.store.work()?.id;
      return work ? { work, open: this.views.canonOpen() } : undefined;
    },
    loader: ({ params }) => this.engine.canonDocuments(params.work),
  });
  protected readonly canonCount = computed(() => {
    const count = this.canon.hasValue() ? this.canon.value().length : 0;
    if (count === 0) return null;
    return count === 1 ? this.canonCopy.count.one : fill(this.canonCopy.count.many, { count: String(count) });
  });

  /** Opens the menu of new roots from outside, as «Nueva raíz…» of the macOS menu asks. */
  openAddMenu(): void {
    this.list()?.openAddMenu();
  }
}
