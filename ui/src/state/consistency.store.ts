import { Injectable, computed, inject, signal } from '@angular/core';
import { es, fill } from '../copy/es';
import type { ReviewProgress, ReviewStage, SameModelReason } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { ModelsStore } from './models.store';
import { ReviewStore } from './review.store';
import { type Loaded, WorkStore } from './work.store';

const ACTIVE = new Set<ReviewStage>(['readingBranch', 'readingContext', 'reviewing']);

@Injectable({ providedIn: 'root' })
export class ConsistencyStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly review = inject(ReviewStore);
  private readonly models = inject(ModelsStore);
  private readonly run = signal<ReviewProgress | null>(null);
  private readonly target = signal<Loaded | null>(null);
  private readonly starting = signal(false);
  private readonly latest = signal<ReadonlySet<string>>(new Set());
  private readonly listener = Promise.all([
    this.engine.onReviewProgress((progress) => this.receive(progress)),
    this.engine.onCommentCreated(({ branchId, comment }) => {
      if (this.starting() || ACTIVE.has(this.run()?.stage ?? 'done')) this.keep(branchId, comment.id);
    }),
  ]).catch(() => null);
  /** The ids of the comments the latest run created on the checked branch. */
  readonly found = this.latest.asReadonly();
  readonly busy = computed(() => this.starting() || ACTIVE.has(this.run()?.stage ?? 'done'));
  readonly result = computed(() => {
    const run = this.run();
    if (run?.workId !== this.work.work()?.id || run?.branchId !== this.work.current()?.id) return null;
    return run?.stage === 'integrityError' || this.target() === this.work.loaded() ? run : null;
  });
  readonly provider = computed(() => {
    switch (this.run()?.provider) {
      case 'codex': return es.codex.name;
      case 'claude': return es.connections.claude;
      default: return null;
    }
  });
  /**
   * Why the model that checks is also one of the models that write, when it is: Claude checks and Claude drafts or
   * answers the chat (the pair "one writes, another reviews" is broken for this run).
   */
  readonly sameModel = computed<SameModelReason | null>(() => {
    const run = this.result();
    if (run?.provider !== 'claude') return null;
    const writers = [this.models.modelOf('draft') ?? 'claude', this.models.modelOf('chat') ?? 'claude'];
    return writers.includes('claude') ? run.sameModelReason ?? 'chosen' : null;
  });
  readonly activity = computed(() => {
    const provider = this.provider();
    return this.busy() && provider ? fill(es.consistency.activity, { provider }) : null;
  });

  async start(workId: string, loaded: Loaded): Promise<void> {
    if (this.busy() || this.review.busy()) return;
    this.target.set(loaded);
    this.run.set(null);
    this.latest.set(new Set());
    this.starting.set(true);
    const { id: branchId } = loaded.view;
    try {
      if (!(await this.listener) || this.work.loaded() !== loaded) {
        this.starting.set(false);
        return;
      }
      await this.engine.startConsistency(workId, branchId, loaded.revision);
    } catch {
      this.receive({
        workId, branchId, commentId: null, stage: 'error', provider: null, fallback: false, copyedit: false, secondReading: false, sameModelReason: null, consistency: true,
        lens: null, commentsByLens: [], resetAt: null,
      });
    }
  }

  private keep(branchId: string, id: string): void {
    if (branchId === this.target()?.view.id) this.latest.update((ids) => new Set(ids).add(id));
  }

  private receive(progress: ReviewProgress): void {
    if (!progress.consistency || progress.branchId !== this.target()?.view.id) return;
    this.starting.set(false);
    this.run.set(progress);
  }
}
