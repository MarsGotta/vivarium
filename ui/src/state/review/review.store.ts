import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { Model, ReviewProgress, ReviewStage } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { ConnectionsStore } from '../team/connections.store';
import { ModelsStore } from '../team/models.store';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

const ACTIVE = new Set<ReviewStage | 'starting'>(['starting', 'readingBranch', 'readingContext', 'reviewing']);
const DISCONNECTED = new Set<ReviewStage | 'starting'>(['missing', 'outdated', 'signedOut']);

interface Discussion {
  workId: string;
  branchId: string;
  commentId: string;
  stage: ReviewStage | 'starting';
  /** The model that answers, once the engine says. */
  model: Model | null;
  /** The author's choice was Codex, which is not connected: Claude answers. */
  fellBack?: boolean;
}

/** The comments discussed with the AI: one answer at a time, which arrives in the comment's thread. */
@Injectable({ providedIn: 'root' })
export class ReviewStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  readonly connections = inject(ConnectionsStore);
  private readonly models = inject(ModelsStore);
  private readonly listener = this.engine.onReviewProgress((progress) => this.receive(progress)).catch(() => null);
  private readonly discussion = signal<Discussion | null>(null);
  private readonly launching = signal(false);
  readonly cancelling = signal(false);
  /** Whether an answer is being prepared. */
  readonly busy = computed(() => ACTIVE.has(this.discussion()?.stage ?? 'done'));
  readonly canDiscuss = computed(() => this.connections.anyConnected() && !this.session.reading());
  readonly canCancel = computed(() => this.busy() && !this.launching() && !this.cancelling());
  /** «Claude está preparando una respuesta…», from any view. */
  readonly activity = computed(() => (this.busy() ? fill(es.comments.waiting, { model: this.name() }) : null));

  constructor() {
    effect(() => {
      const workId = this.openWork.id();
      untracked(() => {
        if (workId) {
          this.connections.refresh();
          this.connections.refreshCodex();
        }
        if (this.discussion()?.workId !== workId) this.discussion.set(null);
      });
    });
  }

  /** Who answers, or would: the model the engine says, or the one the author gave the task. */
  name(): string {
    return es.settings.modelNames[this.discussion()?.model ?? this.models.modelOf('review') ?? 'claude'];
  }

  discussionStage(id: string): Discussion['stage'] | null {
    const current = this.discussion();
    return current?.commentId === id && current.branchId === this.session.loaded()?.view.id
      && current.workId === this.openWork.id() ? current.stage : null;
  }

  /** Whether the answer being prepared for this comment is Claude's because Codex, which the author chose, is not connected: said
   *  only while that discussion runs, in its work and branch, and gone once it ends. */
  discussionFellBack(id: string): boolean {
    const current = this.discussion();
    return current?.fellBack === true && ACTIVE.has(current.stage) && this.discussionStage(id) === current.stage;
  }

  async discuss(commentId: string, text: string | null): Promise<boolean> {
    const workId = this.openWork.id();
    const loaded = this.session.loaded();
    if (!workId || !loaded || !this.canDiscuss() || this.busy()) return false;
    const branchId = loaded.view.id;
    this.discussion.set({ workId, branchId, commentId, stage: 'starting', model: null });
    this.launching.set(true);
    try {
      if (!(await this.listener) || !(await this.session.flushPending()) || this.session.loaded() !== loaded) {
        throw new Error('Discussion branch changed');
      }
      await this.engine.discussComment(workId, branchId, { id: commentId, revision: loaded.revision, text });
      return true;
    } catch {
      this.receiveDiscussion({ workId, branchId, commentId, stage: 'error', model: null });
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

  private receive({ workId, branchId, commentId, stage, fallback, provider }: ReviewProgress): void {
    if (commentId !== null) this.receiveDiscussion({ workId, branchId, commentId, stage, model: provider, fellBack: fallback });
  }

  private receiveDiscussion(next: Discussion): void {
    const run = this.discussion();
    if (run?.workId !== next.workId || run.branchId !== next.branchId || run.commentId !== next.commentId) return;
    if (DISCONNECTED.has(next.stage)) this.connections.refresh();
    this.discussion.set({ ...next, model: next.model ?? run.model, fellBack: run.fellBack || next.fellBack });
  }
}
