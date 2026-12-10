import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { es } from '../../copy/es';
import type { BranchView } from '../../engine/bindings';
import { WorkStore } from '../../state/work.store';
import { ConflictDialog } from './conflict-dialog';
import { EditorPane } from './editor-pane';
import { Navigator } from './navigator';
import { Panel } from './panel';
import { PublishDialog } from './publish-dialog';
import { StatusBar } from './status-bar';
import { TitleBar } from './title-bar';

/** The workspace of an open work, as SinIA draws it: title bar, navigator, editor, panel and status bar. */
@Component({
  selector: 'vv-workspace',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [TitleBar, Navigator, EditorPane, Panel, StatusBar, ConflictDialog, PublishDialog],
  templateUrl: './workspace.html',
  styleUrl: './workspace.css',
})
export class Workspace {
  protected readonly store = inject(WorkStore);
  protected readonly title = computed(() => this.store.work()?.title ?? '');
  protected readonly crumb = computed(() => this.store.current()?.trail.join(es.titleBar.crumbSeparator) ?? '');
  protected readonly publication = signal<{ workId: string; branch: BranchView } | null>(null);

  protected close(): void {
    void this.store.closeWork();
  }

  protected openPublish(): void {
    const workId = this.store.work()?.id;
    const branch = this.store.current();
    if (!workId || !branch?.publishable || this.publication()) return;
    this.store.holdForPublish();
    this.publication.set({ workId, branch });
  }

  protected closePublish(): void {
    this.publication.set(null);
    this.store.releasePublish();
  }
}
