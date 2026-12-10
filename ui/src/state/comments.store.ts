import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { CommentAction, CommentCard, CommentLabel, CommentRange, CommentReason } from '../engine/bindings';
import { newUuid } from '../rules/ids';
import { type Loaded, WorkStore } from './work.store';

const LABELS: readonly CommentLabel[] = ['continuidad', 'norma', 'voz', 'oficio', 'gusto'];

interface Draft {
  id: string;
  loaded: Loaded;
  stamp: number;
  quote: string;
  ranges: CommentRange[];
}

@Injectable({ providedIn: 'root' })
export class CommentsStore {
  private readonly work = inject(WorkStore);
  private branch: string | null = null;
  private workId: string | null = null;
  readonly tab = signal<'chat' | 'comentarios' | 'versiones'>('chat');
  readonly label = signal<CommentLabel | null>(null);
  readonly resolved = signal(false);
  readonly showDetached = signal(false);
  readonly confirming = signal<string | null>(null);
  readonly busy = signal<string | null>(null);
  readonly failure = signal<{ id: string; kind: 'stale' | 'failed' | 'pending' } | null>(null);
  readonly draft = signal<Draft | null>(null);
  readonly cards = this.work.commentCards;
  readonly active = this.work.activeComment;
  readonly openCount = computed(() => this.cards()?.filter(({ comment, ranges }) => comment.status === 'open' && ranges.length > 0).length ?? 0);
  readonly labels = computed(() => LABELS.filter((label) => this.cards()?.some(({ comment }) => comment.label === label)));
  private readonly filtered = computed(() =>
    (this.cards() ?? []).filter(({ comment }) => this.label() === null || comment.label === this.label()));
  readonly visible = computed(() => this.filtered().filter(({ comment, ranges }) =>
    this.resolved() ? comment.status !== 'open' : comment.status === 'open' && ranges.length > 0));
  readonly detached = computed(() => this.filtered().filter(({ comment, ranges }) =>
    comment.status === 'open' && ranges.length === 0));

  constructor() {
    effect(() => {
      const loaded = this.work.loaded();
      const workId = this.work.work()?.id ?? null;
      untracked(() => this.onLoaded(workId, loaded));
    });
  }

  private onLoaded(workId: string | null, loaded: Loaded | null): void {
    const id = loaded?.view.id ?? null;
    if (id === this.branch && workId === this.workId) return;
    this.workId = workId;
    this.branch = id;
    this.draft.set(null);
    this.confirming.set(null);
    this.label.set(null);
    this.resolved.set(false);
    this.showDetached.set(false);
    this.failure.set(null);
  }

  select(id: string): void {
    this.tab.set('comentarios');
    this.resolved.set(false);
    this.label.set(null);
    this.work.selectComment(id);
  }

  begin(quote: string, ranges: CommentRange[]): void {
    const loaded = this.work.loaded();
    if (!loaded) return;
    this.tab.set('comentarios');
    this.draft.set({ id: newUuid(), loaded, quote, ranges, stamp: this.work.editSerial() });
  }

  async keep(text: string): Promise<void> {
    const draft = this.draft();
    if (!draft || !text.trim()) return;
    if (draft.stamp !== this.work.editSerial() || draft.loaded !== this.work.loaded()) {
      this.failure.set({ id: draft.id, kind: 'stale' });
      return;
    }
    const result = await this.perform({ kind: 'note', id: draft.id, ranges: draft.ranges, text });
    if (result === 'done') {
      this.draft.set(null);
      this.select(draft.id);
    }
  }

  accept({ comment: { id, quote, proposal }, ranges }: CommentCard): void {
    if (proposal !== null) void this.perform({ kind: 'accept', id, ranges, quote, proposal });
  }

  reject(id: string, reason: CommentReason | null): void {
    this.confirming.set(null);
    void this.perform({ kind: 'reject', id, reason });
  }

  private async perform(action: CommentAction): Promise<string> {
    if (this.busy()) return 'failed';
    this.failure.set(null);
    this.busy.set(action.id);
    try {
      const outcome = await this.work.review(action);
      if (outcome !== 'done') this.failure.set({ id: action.id, kind: outcome });
      if (outcome === 'stale') this.showDetached.set(true);
      return outcome;
    } finally {
      this.busy.set(null);
    }
  }
}
