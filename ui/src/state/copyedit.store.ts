import { Injectable, computed, inject, signal } from '@angular/core';
import type { ReviewProgress, ReviewStage } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { ConsistencyStore } from './consistency.store';
import { ReviewStore } from './review.store';
import { type Loaded, WorkStore } from './work.store';

const ACTIVE = new Set<ReviewStage>(['readingBranch', 'readingContext', 'reviewing']);

/** What the copy-editing pass of the check is doing: the third phase of "Comprobar". */
export type CopyeditPhase = 'waiting' | 'running' | 'done' | 'noAi' | 'limit' | 'error';

/**
 * The check's third phase: an AI pass on fine punctuation and style, as norm comments. The author starts it from
 * the check, after the consistency pass; its comments are ordinary comments of the part, labelled «norma».
 */
@Injectable({ providedIn: 'root' })
export class CopyeditStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly review = inject(ReviewStore);
  private readonly consistency = inject(ConsistencyStore);
  private readonly run = signal<ReviewProgress | null>(null);
  private readonly target = signal<Loaded | null>(null);
  private readonly starting = signal(false);
  private readonly made = signal<ReadonlySet<string>>(new Set());
  private readonly listener = Promise.all([
    this.engine.onReviewProgress((progress) => this.receive(progress)),
    this.engine.onCommentCreated(({ branchId, comment }) => {
      if (this.busy() && branchId === this.target()?.view.id) this.made.update((ids) => new Set(ids).add(comment.id));
    }),
  ]).catch(() => null);

  readonly busy = computed(() => this.starting() || ACTIVE.has(this.run()?.stage ?? 'done'));
  /** The progress of the pass on the part that is open, or none when it has not run on it. */
  readonly result = computed(() => {
    const run = this.run();
    return run?.workId === this.work.work()?.id && run?.branchId === this.work.current()?.id && this.target() === this.work.loaded()
      ? run : null;
  });
  /** How many comments the pass made on this part. */
  readonly count = computed(() => this.made().size);
  readonly phase = computed<CopyeditPhase>(() => {
    if (this.busy()) return 'running';
    switch (this.result()?.stage) {
      case undefined: return 'waiting';
      case 'done': return 'done';
      case 'missing': case 'signedOut': case 'outdated': return 'noAi';
      case 'usageLimit': return 'limit';
      default: return 'error';
    }
  });
  /** Whether the author can start the pass now: a check finished and no other AI run is going. */
  readonly canStart = computed(() => !this.busy() && !this.review.busy() && !this.consistency.busy());

  async start(workId: string, loaded: Loaded): Promise<void> {
    if (!this.canStart()) return;
    this.target.set(loaded);
    this.run.set(null);
    this.made.set(new Set());
    this.starting.set(true);
    const { id: branchId } = loaded.view;
    try {
      if (!(await this.listener) || this.work.loaded() !== loaded) {
        this.starting.set(false);
        return;
      }
      await this.engine.startCopyedit(workId, branchId, loaded.revision);
    } catch {
      this.receive({
        workId, branchId, commentId: null, stage: 'error', provider: null, fallback: false, copyedit: true, secondReading: false, sameModelReason: null,
        consistency: false, lens: null, commentsByLens: [], resetAt: null,
      });
    }
  }

  private receive(progress: ReviewProgress): void {
    if (!progress.copyedit || progress.branchId !== this.target()?.view.id) return;
    this.starting.set(false);
    this.run.set(progress);
  }
}
