import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { es, fill } from '../copy/es';
import type { Model, ReviewProgress, ReviewStage, SecondReadingSkip, SecondReadingState, SecondReadingTrigger } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { ReviewStore } from './review.store';
import { WorkStore } from './work.store';

const ACTIVE = new Set<ReviewStage | 'starting'>(['starting', 'readingBranch', 'readingContext', 'reviewing']);
const SETTLE_MS = 3_000;

/**
 * The independent second reading of the open part: another model reads it in a fresh context and leaves
 * comments only. The engine decides which model and writes what happened to the part's history; this
 * store asks for it, follows it and tells the author whether it ran.
 */
@Injectable({ providedIn: 'root' })
export class SecondReadingStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly review = inject(ReviewStore);
  private readonly copy = es.secondReading;
  /** What the open part offers: the model that would read, and what its history says. */
  readonly state = signal<SecondReadingState | null>(null);
  /** «Segunda lectura antes de aprobar». On until the author turns it off. */
  readonly enabled = signal(true);
  readonly settingFailed = signal(false);
  private readonly progress = signal<ReviewProgress | null>(null);
  private readonly starting = signal(false);
  readonly failed = signal(false);
  private readonly listener = this.engine
    .onReviewProgress((progress) => this.receive(progress))
    .catch(() => null);

  /** The reading of the open part is going on. */
  readonly running = computed(() => {
    const progress = this.progress();
    const here = progress?.workId === this.work.work()?.id && progress?.branchId === this.work.current()?.id;
    return this.starting() || (here && ACTIVE.has(progress?.stage ?? 'done'));
  });
  /** The model reading now, or the one that would. */
  readonly reader = computed<Model | null>(() => this.state()?.record?.reader ?? this.state()?.reader ?? null);

  /** One line for the review panel: what the reading is doing or did on this part. */
  readonly line = computed(() => {
    const state = this.state();
    if (this.running()) return fill(this.copy.panelRunning, { model: this.name(state?.reader) });
    const record = state?.record;
    if (record?.outcome !== 'ran') return null;
    return fill(this.copy.panelRan, { model: this.name(record.reader), found: this.found(record.comments) });
  });

  constructor() {
    effect(() => {
      const key = `${this.work.work()?.id}/${this.work.current()?.id}`;
      untracked(() => {
        this.progress.set(null);
        this.failed.set(false);
        if (key.includes('undefined')) this.state.set(null);
        else void this.load();
      });
    });
    void this.loadSetting();
  }

  name(model: Model | null | undefined): string {
    return es.settings.modelNames[model ?? 'claude'];
  }

  found(count: number): string {
    return count === 0 ? this.copy.foundNone : count === 1 ? this.copy.foundOne : fill(this.copy.foundMany, { count: String(count) });
  }

  async loadSetting(): Promise<void> {
    try {
      this.enabled.set(await this.engine.secondReadingSetting());
    } catch {
      // The reading stays as it was: on.
    }
  }

  async setEnabled(next: boolean): Promise<void> {
    this.settingFailed.set(false);
    try {
      this.enabled.set(await this.engine.secondReadingSetting(next));
    } catch {
      this.settingFailed.set(true);
    }
    await this.load();
  }

  /** Reads what the history says of the open part's present text. */
  async load(): Promise<void> {
    const workId = this.work.work()?.id;
    const part = this.work.current();
    if (!workId || !part?.publishable) {
      this.state.set(null);
      return;
    }
    try {
      const state = await this.engine.secondReadingState(workId, part.id);
      if (workId === this.work.work()?.id && part.id === this.work.current()?.id) this.state.set(state);
    } catch {
      this.state.set(null);
    }
  }

  /** Whether the app can start a reading now: the setting is on, a model is there, nothing has read this text. */
  readonly due = computed(() => {
    const state = this.state();
    return Boolean(state?.enabled && state.reader && !state.record) && !this.running() && !this.review.busy();
  });

  async start(trigger: SecondReadingTrigger): Promise<void> {
    const workId = this.work.work()?.id;
    const part = this.work.current();
    if (!workId || !part || this.running() || this.review.busy()) return;
    this.failed.set(false);
    this.starting.set(true);
    try {
      if (!(await this.listener) || !(await this.work.flushPending())) throw new Error('A second reading cannot start');
      this.progress.set(null);
      this.state.set(await this.engine.startSecondReading(workId, part.id, trigger));
    } catch {
      this.failed.set(true);
    } finally {
      this.starting.set(false);
    }
  }

  /** After the author accepts a draft: the reading starts by itself when the setting is on. */
  async afterDraft(): Promise<void> {
    await this.load();
    if (this.state()?.enabled) await this.start('draftAccepted');
  }

  /** Goes on without the reading: stops it when it is running and writes why it was not made. */
  async decline(trigger: SecondReadingTrigger): Promise<void> {
    const workId = this.work.work()?.id;
    const part = this.work.current();
    if (!workId || !part) return;
    if (this.running()) {
      await this.engine.cancelReview().catch(() => undefined);
      await this.settled();
    } else {
      const state = this.state() ?? (await this.engine.secondReadingState(workId, part.id).catch(() => null));
      if (state?.record) return;
      await this.engine.skipSecondReading(workId, part.id, this.reasonFor(state), trigger).catch(() => undefined);
    }
    await this.load();
  }

  private reasonFor(state: SecondReadingState | null): SecondReadingSkip {
    if (!state?.enabled) return 'off';
    return state.reader ? 'declined' : 'noModel';
  }

  /** Waits for the stopped reading to say it ended, so that its line in the history is the last. */
  private async settled(): Promise<void> {
    const until = Date.now() + SETTLE_MS;
    while (this.running() && Date.now() < until) await new Promise((resolve) => setTimeout(resolve, 50));
  }

  private receive(progress: ReviewProgress): void {
    if (!progress.secondReading) return;
    this.starting.set(false);
    this.progress.set(progress);
    if (!ACTIVE.has(progress.stage)) void this.load();
  }
}
