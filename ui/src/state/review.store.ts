import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { agree, es, fill } from '../copy/es';
import type { BranchView, CommentRange, Model, ReviewLens, ReviewProgress, ReviewStage } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { clockOf } from '../rules/time';
import { CommentsStore } from './comments.store';
import { EditorBridge } from './editor-bridge';
import { ConnectionsStore } from './connections.store';
import { ModelsStore } from './models.store';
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
  reviewLenses: ReviewLens[];
  selection: { ranges: CommentRange[]; view: BranchView; revision: string; editSerial: number } | null;
}

interface Run extends Target {
  lenses: string[];
  stage: ReviewStage | 'starting';
  lens: string | null;
  commentsByLens: number[];
  resetAt: number | null;
  /** The model the review was asked of. */
  model?: Model;
  /** Codex was the model saved for the review but is not connected, so Claude does it. */
  codexOff?: boolean;
  /** Carrying on would have read other text than the selection did: the notice offers the whole part. */
  selectionChanged?: boolean;
}

interface Discussion {
  workId: string;
  branchId: string;
  commentId: string;
  stage: ReviewStage | 'starting';
  /** The author's choice was Codex, which is not connected: Claude answers. */
  fellBack?: boolean;
}

class SelectionChanged extends Error {
  constructor() {
    super('Review selection changed');
  }
}

@Injectable({ providedIn: 'root' })
export class ReviewStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly comments = inject(CommentsStore);
  readonly connections = inject(ConnectionsStore);
  private readonly models = inject(ModelsStore);
  private readonly listener = this.engine.onReviewProgress((progress) => this.receive(progress)).catch(() => null);
  readonly hasLenses = computed(() => (this.work.work()?.reviewLenses.length ?? 0) > 0);
  readonly dialog = signal<Target | null>(null);
  private readonly run = signal<Run | null>(null);
  private readonly discussion = signal<Discussion | null>(null);
  private readonly launching = signal(false);
  readonly cancelling = signal(false);
  private readonly hiddenNotice = signal(false);
  private readonly discussionActive = computed(() => ACTIVE.has(this.discussion()?.stage ?? 'done'));
  readonly busy = computed(() => {
    const run = this.discussion() ?? this.run();
    return run !== null && ACTIVE.has(run.stage);
  });
  readonly canDiscuss = computed(() => this.connections.connected() && !this.work.reading());
  readonly canCancel = computed(() => this.busy() && !this.launching() && !this.cancelling());
  private readonly current = computed(() => {
    const run = this.run();
    return run && run.workId === this.work.work()?.id && run.branch.id === this.work.current()?.id ? run : null;
  });
  readonly description = computed(() => {
    const run = this.current();
    return run && (ACTIVE.has(run.stage) || run.stage === 'done') ? this.describe(run) : null;
  });
  readonly notice = computed(() => {
    const run = this.current();
    if (!run || run.stage === 'done' || run.stage === 'cancelled' || ACTIVE.has(run.stage) || this.hiddenNotice()) return null;
    return this.stoppedNotice(run);
  });
  readonly status = computed(() => {
    const run = this.run();
    if (this.discussionActive()) return { text: es.comments.waiting, tone: 'info' } as const;
    if (run && ACTIVE.has(run.stage)) return { text: this.progressText(run), tone: 'info' } as const;
    switch (this.current()?.stage) {
      case 'done': return { text: es.review.done, tone: 'success' } as const;
      case 'cancelled': return { text: es.review.cancelled, tone: 'neutral' } as const;
    }
    if (this.notice()?.action === 'later') return { text: es.review.stopped, tone: 'warning' } as const;
    return this.connections.connected() ? { text: es.review.ready, tone: 'success' } as const : null;
  });

  private describe(run: Run): string {
    const name = run.model === 'codex' && !run.codexOff ? es.codex.name : es.chat.model;
    const model = fill(es.review.model, { model: name, count: String(run.lenses.length) });
    return run.codexOff ? `${model} · ${es.review.codexOff}` : model;
  }

  private progressText(run: Run): string {
    if (run.stage === 'readingBranch') return fill(es.review.readingBranch, { branch: run.branch.label });
    if (run.stage === 'reviewing' && run.lens && run.lenses.includes(run.lens)) return this.lensProgress(run, run.lens);
    if (run.stage === 'readingContext' || run.stage === 'reviewing') return es.review[run.stage];
    return es.review.starting;
  }

  /** «Codex revisando la parte (II) · 2 de 5 lentes»: the model, the part and how far the lenses have gone. */
  private lensProgress(run: Run, lens: string): string {
    const { level, reference: part } = run.branch;
    const model = es.settings.modelNames[run.model === 'codex' && !run.codexOff ? 'codex' : 'claude'];
    return fill(es.review.lensProgress, {
      model, article: agree({ masculine: 'el', feminine: 'la' }, level.gender), branch: part,
      at: String(run.lenses.indexOf(lens) + 1), total: String(run.lenses.length),
    });
  }

  private stoppedNotice(run: Run) {
    const { stage } = run;
    if (run.selectionChanged) return { heading: es.review.stopped, body: es.review.selectionChanged, action: 'whole' } as const;
    if (stage === 'usageLimit') return this.limitNotice(run);
    if (stage === 'mcpUnavailable' || stage === 'integrityError' || stage === 'unreadable') {
      return { heading: es.review.stopped, body: es.review[stage], action: 'retry' } as const;
    }
    const connection = CONNECTION_NOTICES[stage];
    if (connection) return { heading: es.review.stopped, body: connection, action: 'connect' } as const;
    return { heading: es.review.stopped, body: es.review.failed, action: 'retry' } as const;
  }

  private limitNotice(run: Run) {
    const lensName = (id: string) => run.reviewLenses.find((lens) => lens.id === id)?.label ?? id;
    const heading = run.lens ? fill(es.review.stoppedLens, { lens: lensName(run.lens) }) : es.review.stopped;
    const kept = run.commentsByLens.reduce((total, count) => total + count, 0);
    const retained = kept === 1 ? es.review.keptOne : fill(es.review.keptMany, { count: String(kept) });
    const lenses = run.lenses.map((lens, index) => ({ lens, label: lensName(lens), count: run.commentsByLens[index] ?? 0 }));
    const completed = lenses.filter(({ lens, count }) => lens !== run.lens && count > 0);
    const { limit, codex, returns } = this.limitWords(run);
    return {
      heading,
      body: `${limit}${kept ? ` ${retained}` : ''}${returns}`,
      codex,
      action: 'later',
      completed,
      unfinished: run.lens && lensName(run.lens),
    } as const;
  }

  /** Whose limit it was and how to go on. Codex's own limit leaves no Codex to carry on with. */
  private limitWords(run: Run) {
    if (run.model === 'codex' && !run.codexOff) return { limit: es.review.usageLimitCodex, codex: false, returns: '' };
    const codex = this.models.codexConnected();
    // With Codex to carry on, the notice is as drawn; without it, it says when Claude comes back.
    const returns = !codex && run.resetAt ? ` ${fill(es.review.returns, { time: clockOf(run.resetAt).time })}` : '';
    return { limit: es.review.usageLimit, codex, returns };
  }

  constructor() {
    effect(() => {
      const workId = this.work.work()?.id;
      untracked(() => {
        if (workId) {
          this.connections.refresh();
          this.connections.refreshCodex();
        }
        if (this.dialog()?.workId !== workId) this.dialog.set(null);
        if (this.run()?.workId !== workId) this.run.set(null);
        if (this.discussion()?.workId !== workId) this.discussion.set(null);
      });
    });
  }

  open(): void {
    const work = this.work.work();
    const branch = this.work.current();
    const loaded = this.work.loaded();
    if (!work?.reviewLenses.length || !branch?.publishable || !loaded || !this.connections.connected() || this.busy()) return;
    const ranges = this.bridge.editor?.reviewSelection();
    const selection = ranges ? { ranges, view: loaded.view, revision: loaded.revision, editSerial: this.work.editSerial() } : null;
    this.dialog.set({ workId: work.id, branch, selection, reviewLenses: work.reviewLenses });
  }

  async confirm(lenses: string[]): Promise<void> {
    const target = this.dialog();
    this.dialog.set(null);
    if (target) await this.start(target, lenses);
  }

  async retry(): Promise<void> {
    const run = this.current();
    if (run) await this.start(run, run.lenses);
  }

  discussionStage(id: string): Discussion['stage'] | null {
    const current = this.discussion();
    return current?.commentId === id && current.branchId === this.work.loaded()?.view.id
      && current.workId === this.work.work()?.id ? current.stage : null;
  }

  /** Whether the answer being prepared for this comment is Claude's because Codex, which the author chose, is not connected: said
   *  only while that discussion runs, in its work and branch, and gone once it ends. */
  discussionFellBack(id: string): boolean {
    const current = this.discussion();
    return current?.fellBack === true && ACTIVE.has(current.stage) && this.discussionStage(id) === current.stage;
  }

  async discuss(commentId: string, text: string | null): Promise<boolean> {
    const workId = this.work.work()?.id;
    const loaded = this.work.loaded();
    if (!workId || !loaded || !this.canDiscuss() || this.busy()) return false;
    const branchId = loaded.view.id;
    this.discussion.set({ workId, branchId, commentId, stage: 'starting' });
    this.launching.set(true);
    try {
      if (!(await this.listener) || !(await this.work.flushPending()) || this.work.loaded() !== loaded) {
        throw new Error('Discussion branch changed');
      }
      await this.engine.discussComment(workId, branchId, { id: commentId, revision: loaded.revision, text });
      return true;
    } catch {
      this.receiveDiscussion({ workId, branchId, commentId, stage: 'error' });
      return false;
    } finally {
      this.launching.set(false);
    }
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

  /** Carries on with Codex from the lens Claude stopped in: the comments already created stay. */
  async continueWithCodex(): Promise<void> {
    const run = this.current();
    if (!run || run.stage !== 'usageLimit' || !this.models.codexConnected()) return;
    const from = run.lens ? run.lenses.indexOf(run.lens) : 0;
    await this.start(run, run.lenses.slice(Math.max(from, 0)), 'codex', true);
  }

  /** The selection changed under a review that stopped: review the whole part, as the author is told. */
  async reviewWhole(): Promise<void> {
    const run = this.current();
    if (run) await this.start({ ...run, selection: null }, run.lenses);
  }

  private modelFor(asked: Model | null): Model {
    return asked ?? this.models.modelOf('review') ?? 'claude';
  }

  private async start(target: Target, lenses: string[], model: Model | null = null, resume = false): Promise<void> {
    if (this.busy()) return;
    this.discussion.set(null);
    this.hiddenNotice.set(false);
    this.launching.set(true);
    this.run.set({ ...target, lenses, stage: 'starting', lens: lenses[0] ?? null, commentsByLens: [], resetAt: null, model: this.modelFor(model) });
    this.comments.tab.set('comentarios');
    this.comments.label.set([]);
    this.comments.resolved.set(false);
    try {
      if (!(await this.listener) || !(await this.work.flushPending())) throw new Error('Review cannot start');
      await this.launch(target, lenses, model, resume);
    } catch (error) {
      if (error instanceof SelectionChanged) {
        this.run.update((run) => run && { ...run, stage: 'error', selectionChanged: true });
        return;
      }
      this.receive({ workId: target.workId, branchId: target.branch.id, commentId: null, stage: 'error', lens: null, commentsByLens: [], consistency: false, provider: null, fallback: false, copyedit: false, secondReading: false, sameModelReason: null, resetAt: null });
    } finally {
      this.launching.set(false);
    }
  }

  private launch(target: Target, lenses: string[], model: Model | null, resume: boolean): Promise<void> {
    const loaded = this.work.loaded();
    if (target.workId !== this.work.work()?.id || loaded?.view.id !== target.branch.id) throw new Error('Review branch changed');
    const selection = this.selectionOf(target.selection, loaded, resume);
    return this.engine.startReview({ workId: target.workId, branchId: target.branch.id }, lenses, selection, model);
  }

  /** What carrying on reads is the text the review read: comments change the view, only the author's edits change the text. */
  private selectionOf(capture: Target['selection'], loaded: NonNullable<ReturnType<WorkStore['loaded']>>, resume: boolean) {
    if (!capture) return null;
    if (this.work.editSerial() !== capture.editSerial || (!resume && loaded.view !== capture.view)) throw new SelectionChanged();
    return { revision: resume ? capture.revision : loaded.revision, ranges: capture.ranges };
  }

  private receive(progress: ReviewProgress): void {
    const { workId, branchId, commentId, stage, lens, commentsByLens, fallback, resetAt } = progress;
    if (commentId !== null) {
      this.receiveDiscussion({ workId, branchId, commentId, stage, fellBack: fallback });
      return;
    }
    const run = this.run();
    if (this.otherRun(progress) || !run || run.workId !== workId || run.branch.id !== branchId) return;
    if (CONNECTION_NOTICES[stage]) this.connections.refresh();
    if (stage === 'usageLimit') this.models.refresh();
    this.run.set({ ...run, stage, lens, commentsByLens, resetAt, codexOff: run.codexOff || fallback });
  }

  /** The check, its copy-editing pass and the second reading have stores of their own. */
  private otherRun({ consistency, copyedit, secondReading }: ReviewProgress): boolean {
    return consistency || copyedit || secondReading;
  }

  private receiveDiscussion(next: Discussion): void {
    const run = this.discussion();
    if (run?.workId !== next.workId || run.branchId !== next.branchId || run.commentId !== next.commentId) return;
    if (CONNECTION_NOTICES[next.stage]) this.connections.refresh();
    this.discussion.set({ ...next, fellBack: run.fellBack || next.fellBack });
  }

}
