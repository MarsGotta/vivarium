import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { es } from '../../copy/es';
import type { BranchView } from '../../engine/bindings';
import { ListenStore } from '../../state/listen.store';
import { ReviewStore } from '../../state/review.store';
import { WorkStore } from '../../state/work.store';
import { RootPane } from '../roots';
import { ConflictDialog } from './conflict-dialog';
import { EditorPane } from './editor-pane';
import { Navigator } from './navigator';
import { Panel } from './panel';
import { PublishDialog } from './publish-dialog';
import { ReviewDialog } from './review-dialog';
import { StatusBar } from './status-bar';
import { TitleBar } from './title-bar';

/** The workspace of an open work, as SinIA draws it: title bar, navigator, editor, panel and status bar. */
@Component({
  selector: 'vv-workspace',
  changeDetection: ChangeDetectionStrategy.OnPush,
  providers: [ListenStore],
  imports: [TitleBar, Navigator, EditorPane, Panel, StatusBar, ConflictDialog, PublishDialog, RootPane, ReviewDialog],
  templateUrl: './workspace.html',
  styleUrl: './workspace.css',
})
export class Workspace {
  protected readonly listen = inject(ListenStore);
  protected readonly store = inject(WorkStore);
  protected readonly review = inject(ReviewStore);
  protected readonly title = computed(() => this.store.work()?.title ?? '');
  protected readonly crumb = computed(() => {
    const roots = this.store.roots;
    const view = roots.view();
    const draft = roots.draft();
    const trail = view || draft
      ? [es.roots.tab, roots.type()?.plural ?? view?.summary.typeId, view?.summary.name ?? es.roots.menu]
      : this.store.current()?.trail ?? [];
    return trail.filter(Boolean).join(es.titleBar.crumbSeparator);
  });
  protected readonly publication = signal<{ workId: string; branch: BranchView } | null>(null);

  protected close(): void {
    void this.store.closeWork();
  }

  protected openPublish(): void {
    const workId = this.store.work()?.id;
    const branch = this.store.current();
    if (!workId || !branch?.publishable || this.publication()) return;
    this.listen.stop();
    this.store.holdForPublish();
    this.publication.set({ workId, branch });
  }

  protected closePublish(): void {
    this.publication.set(null);
    this.store.releasePublish();
  }
}
