import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { es } from '../../copy/es';
import type { BranchView, ReviewStage } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { ListenStore } from '../../state/listen.store';
import { ReviewStore } from '../../state/review.store';
import { WorkStore } from '../../state/work.store';
import { RootPane } from '../roots';
import { CycleCloseScreen } from './cycle-close';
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
  imports: [TitleBar, Navigator, EditorPane, Panel, StatusBar, ConflictDialog, PublishDialog, RootPane, ReviewDialog, CycleCloseScreen],
  templateUrl: './workspace.html',
  styleUrl: './workspace.css',
})
export class Workspace {
  private readonly engine = inject(Engine);
  private readonly closeRuns = new Map<string, Promise<ReviewStage>>();

  protected readonly runClose = async (workId: string, branchId: string, prepared: boolean): Promise<ReviewStage> => {
    const run = this.closeRuns.get(branchId);
    if (run) return run;
    if (prepared) return 'done';
    const started = this.engine.runCycleClose(workId, branchId).finally(() => this.closeRuns.delete(branchId));
    this.closeRuns.set(branchId, started);
    return started;
  };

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
  protected readonly cycleClose = signal<{ workId: string; branch: BranchView; justPublished: boolean } | null>(null);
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

  protected async openCycleClose(justPublished = false): Promise<void> {
    const target = this.closeTarget();
    if (!target) return;
    if (!justPublished && !await this.store.flushPending()) return;
    const current = this.closeTarget();
    if (!current || current.workId !== target.workId || current.branch.id !== target.branch.id) return;
    this.listen.stop();
    this.cycleClose.set({ ...current, justPublished });
  }

  private closeTarget(): { workId: string; branch: BranchView } | null {
    const workId = this.store.work()?.id;
    const branch = this.store.current();
    return workId && branch?.status === 'published' && !this.cycleClose() ? { workId, branch } : null;
  }

  protected closePublish(): void {
    this.publication.set(null);
    this.store.releasePublish();
  }
}
