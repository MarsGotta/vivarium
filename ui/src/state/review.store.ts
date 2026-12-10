import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { es, fill } from '../copy/es';
import type { BranchView, CommentRange, ReviewLens, ReviewProgress, ReviewStage } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { CommentsStore } from './comments.store';
import { EditorBridge } from './editor-bridge';
import { ConnectionsStore } from './connections.store';
import { WorkStore } from './work.store';

const ACTIVE = new Set<ReviewStage | 'starting'>(['starting', 'readingBranch', 'readingContext', 'reviewing']);
const CONNECTION_NOTICES: Partial<Record<ReviewStage | 'starting', string>> = {
  missing: es.review.missing,
  outdated: es.review.outdated,
  signedOut: es.review.signedOut,
};

interface Target {
  workId: string;
  branch: BranchView;
  selection: { ranges: CommentRange[]; view: BranchView; editSerial: number } | null;
}

interface Run extends Target {
  lenses: ReviewLens[];
  stage: ReviewStage | 'starting';
  lens: ReviewLens | null;
  commentsByLens: number[];
}

@Injectable({ providedIn: 'root' })
export class ReviewStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly comments = inject(CommentsStore);
  readonly connections = inject(ConnectionsStore);
  private readonly listener = this.engine.onReviewProgress((progress) => this.receive(progress)).catch(() => null);
  readonly dialog = signal<Target | null>(null);
  private readonly run = signal<Run | null>(null);
  private readonly launching = signal(false);
  readonly cancelling = signal(false);
  private readonly hiddenNotice = signal(false);
  readonly busy = computed(() => {
    const run = this.run();
    return run !== null && ACTIVE.has(run.stage);
  });
  readonly canCancel = computed(() => this.busy() && !this.launching() && !this.cancelling());
  private readonly current = computed(() => {
    const run = this.run();
    return run && run.workId === this.work.work()?.id && run.branch.id === this.work.current()?.id ? run : null;
  });
  readonly description = computed(() => {
    const run = this.current();
    return run && (ACTIVE.has(run.stage) || run.stage === 'done') ? fill(es.review.model, { count: String(run.lenses.length) }) : null;
  });
  readonly notice = computed(() => {
    const run = this.current();
    if (!run || run.stage === 'done' || run.stage === 'cancelled' || ACTIVE.has(run.stage) || this.hiddenNotice()) return null;
    const { stage } = run;
    if (stage === 'usageLimit') return this.limitNotice(run);
    if (stage === 'mcpUnavailable' || stage === 'integrityError') return { heading: es.review.stopped, body: es.review[stage], action: 'retry' } as const;
    const connection = CONNECTION_NOTICES[stage];
    if (connection) return { heading: es.review.stopped, body: connection, action: 'connect' } as const;
    return { heading: es.review.stopped, body: es.review.failed, action: 'retry' } as const;
  });
  readonly status = computed(() => {
    const run = this.run();
    if (run && this.busy()) return { text: this.progressText(run), tone: 'info' } as const;
    switch (this.current()?.stage) {
      case 'done': return { text: es.review.done, tone: 'success' } as const;
      case 'cancelled': return { text: es.review.cancelled, tone: 'neutral' } as const;
    }
    if (this.notice()?.action === 'later') return { text: es.review.stopped, tone: 'warning' } as const;
    return this.connections.connected() ? { text: es.review.ready, tone: 'success' } as const : null;
  });

  private progressText(run: Run): string {
    if (run.stage === 'readingBranch') return fill(es.review.readingBranch, { branch: run.branch.label });
    if (run.stage === 'readingContext' || run.stage === 'reviewing') return es.review[run.stage];
    return es.review.starting;
  }

  private limitNotice(run: Run) {
    const heading = run.lens ? fill(es.review.stoppedLens, { lens: es.review.lensName[run.lens] }) : es.review.stopped;
    const kept = run.commentsByLens.reduce((total, count) => total + count, 0);
    const retained = kept === 1 ? es.review.keptOne : fill(es.review.keptMany, { count: String(kept) });
    const lenses = run.lenses.map((lens, index) => ({ lens, count: run.commentsByLens[index] ?? 0 }));
    const completed = lenses.filter(({ lens, count }) => lens !== run.lens && count > 0);
    return {
      heading,
      body: `${es.review.usageLimit}${kept ? ` ${retained}` : ''}`,
      action: 'later',
      completed,
      unfinished: run.lens,
    } as const;
  }

  constructor() {
    effect(() => {
      const workId = this.work.work()?.id;
      untracked(() => {
        if (workId) this.connections.refresh();
        if (this.dialog()?.workId !== workId) this.dialog.set(null);
        if (this.run()?.workId !== workId) this.run.set(null);
      });
    });
  }

  open(): void {
    const workId = this.work.work()?.id;
    const branch = this.work.current();
    const loaded = this.work.loaded();
    if (!workId || !branch?.publishable || !loaded || !this.connections.connected() || this.busy()) return;
    const ranges = this.bridge.editor?.reviewSelection();
    const selection = ranges ? { ranges, view: loaded.view, editSerial: this.work.editSerial() } : null;
    this.dialog.set({ workId, branch, selection });
  }

  async confirm(lenses: ReviewLens[]): Promise<void> {
    const target = this.dialog();
    this.dialog.set(null);
    if (target) await this.start(target, lenses);
  }

  async retry(): Promise<void> {
    const run = this.current();
    if (run) await this.start(run, run.lenses);
  }

  async cancel(): Promise<void> {
    if (!this.canCancel()) return;
    this.cancelling.set(true);
    try {
      await this.engine.cancelReview();
    } finally {
      this.cancelling.set(false);
    }
  }

  dismiss(): void {
    this.hiddenNotice.set(true);
  }

  private async start(target: Target, lenses: ReviewLens[]): Promise<void> {
    if (this.busy()) return;
    this.hiddenNotice.set(false);
    this.launching.set(true);
    this.run.set({ ...target, lenses, stage: 'starting', lens: lenses[0] ?? null, commentsByLens: [] });
    this.comments.tab.set('comentarios');
    this.comments.label.set(null);
    this.comments.resolved.set(false);
    try {
      if (!(await this.listener) || !(await this.work.flushPending())) throw new Error('Review cannot start');
      await this.launch(target, lenses);
    } catch {
      this.receive({ workId: target.workId, branchId: target.branch.id, stage: 'error', lens: null, commentsByLens: [] });
    } finally {
      this.launching.set(false);
    }
  }

  private launch(target: Target, lenses: ReviewLens[]): Promise<void> {
    const loaded = this.work.loaded();
    if (target.workId !== this.work.work()?.id || loaded?.view.id !== target.branch.id) throw new Error('Review branch changed');
    const capture = target.selection;
    if (capture && (loaded.view !== capture.view || this.work.editSerial() !== capture.editSerial)) throw new Error('Review selection changed');
    const selection = capture ? { revision: loaded.revision, ranges: capture.ranges } : null;
    return this.engine.startReview(target.workId, target.branch.id, lenses, selection);
  }

  private receive({ workId, branchId, stage, lens, commentsByLens }: ReviewProgress): void {
    const run = this.run();
    if (!run || run.workId !== workId || run.branch.id !== branchId) return;
    if (CONNECTION_NOTICES[stage]) this.connections.refresh();
    this.run.set({ ...run, stage, lens, commentsByLens });
  }
}
