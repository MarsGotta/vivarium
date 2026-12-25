import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { agree, es, fill } from '../copy/es';
import type { CommentRange, LastReading, Model, ReadingRequest, ReviewProgress, ReviewReading, ReviewStage, SameModelReason } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { ConnectionsStore } from './connections.store';
import { EditorBridge } from './editor-bridge';
import { ModelsStore } from './models.store';
import { ReviewStore } from './review.store';
import { type Loaded, WorkStore } from './work.store';

/** How a run stands: the engine's stages, the moment before them, and a passage that is no longer the one she chose. */
export type RunStage = ReviewStage | 'starting' | 'changed';

const ACTIVE = new Set<RunStage>(['starting', 'readingBranch', 'readingContext', 'reviewing']);
const DISCONNECTED = new Set<RunStage>(['missing', 'outdated', 'signedOut']);

/** The passage she asked to have read, and the text it was chosen in. */
interface Passage {
  readonly ranges: CommentRange[];
  readonly revision: string;
  readonly serial: number;
}

/** A reading that has been made or is under way: who reads, and how many comments it has left. */
interface Read {
  readonly reader: Model | null;
  readonly comments: number;
}

/** The readings she asked for, made one after another; the first that does not end well is the last. */
export interface Run {
  readonly workId: string;
  readonly branchId: string;
  readonly readings: readonly ReviewReading[];
  readonly passage: Passage | null;
  /** The reading under way, or the one it stopped in. */
  readonly at: number;
  readonly read: ReadonlyMap<string, Read>;
  readonly stage: RunStage;
  readonly sameModel: SameModelReason | null;
  readonly resetAt: number | null;
}

/** One line of the readings under way: «✓ Historia Codex · 1 comentario», «Escritura Claude · leyendo…», «Corrección · después». */
export interface ReadingRow extends Read {
  readonly id: string;
  readonly label: string;
  readonly state: 'done' | 'reading' | 'next';
}

/** What the open part's last reading was, and of which part: another part's is never shown for it. */
interface Last {
  readonly branchId: string;
  readonly reading: LastReading | null;
}

/**
 * «Que la lea la IA» (P8): the readings the kit offers, the ones the author chose last, the run under way and when the part was
 * last read. The engine makes the readings; what they find arrives as comments.
 */
@Injectable({ providedIn: 'root' })
export class ReadingStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly review = inject(ReviewStore);
  private readonly models = inject(ModelsStore);
  private readonly connections = inject(ConnectionsStore);
  private readonly listener = this.engine
    .onReviewProgress((progress) => (progress.secondReading ? this.followSecond(progress.stage) : this.receive(progress)))
    .catch(() => null);

  private readonly run = signal<Run | null>(null);
  private readonly launching = signal(false);
  private readonly stopping = signal(false);
  /** A part is being read again before it is approved: nothing else is read meanwhile. */
  private readonly secondReading = signal(false);
  private readonly remembered = signal<readonly string[] | null>(null);
  private readonly last = signal<Last | null>(null);
  private round = 0;

  /** The readings the work's kit offers. */
  readonly offered = computed<readonly ReviewReading[]>(() => this.work.work()?.readings ?? []);
  /** The ones marked: what she chose last, or what the kit proposes until she does. */
  readonly chosen = computed(() => {
    const kept = this.remembered();
    return this.offered().filter(({ id, chosen }) => (kept ? kept.includes(id) : chosen)).map(({ id }) => id);
  });
  /** Whether readings are being made, in any part. */
  readonly running = computed(() => ACTIVE.has(this.run()?.stage ?? 'done'));
  /** Whether the AI is reading or answering a comment: one thing at a time. */
  readonly busy = computed(() => this.running() || this.review.busy() || this.secondReading());
  readonly canStop = computed(() => this.running() && !this.launching() && !this.stopping());
  /** The run of the part that is open. */
  readonly here = computed(() => {
    const run = this.run();
    return run && run.workId === this.work.work()?.id && run.branchId === this.work.loaded()?.view.id ? run : null;
  });
  readonly active = computed(() => this.running() && this.here() !== null);
  readonly rows = computed<readonly ReadingRow[]>(() => {
    const run = this.here();
    return run ? run.readings.map(({ id, label }, index) => {
      const read = run.read.get(id) ?? { reader: null, comments: 0 };
      const done = index < run.at || run.stage === 'done';
      return { id, label, ...read, state: done ? 'done' : index === run.at && ACTIVE.has(run.stage) ? 'reading' : 'next' };
    }) : [];
  });
  /** The run stopped before its end, and she has not put that away: the reading it stopped in, and why. */
  readonly stopped = computed(() => {
    const run = this.here();
    if (!run || run.stage === 'done' || run.stage === 'cancelled' || ACTIVE.has(run.stage)) return null;
    return { stage: run.stage, reading: run.readings[run.at] ?? null, disconnected: DISCONNECTED.has(run.stage), resetAt: run.resetAt, reader: this.readerOf(run) };
  });
  /** When the open part was read whole for the last time; null when it never was. */
  readonly lastRead = computed(() => {
    const last = this.last();
    return last && last.branchId === this.work.loaded()?.view.id ? last.reading : null;
  });
  /** Whether what she chose has been read already and the text is still the same. */
  readonly upToDate = computed(() => {
    const last = this.lastRead();
    const read = new Set(last?.readings.map(({ id }) => id));
    return last?.changed === 0 && this.saved() && this.chosen().length > 0 && this.chosen().every((id) => read.has(id));
  });
  /**
   * Why the model that reads is also one of those that write, when it is: Claude reads, and Claude drafts or answers the chat.
   * The pair «one writes, another reviews» is broken for this run.
   */
  readonly sameModel = computed<{ reason: SameModelReason; reading: ReviewReading } | null>(() => {
    const run = this.here();
    const reading = run?.readings[run.at];
    if (!run || !reading || !run.sameModel || this.readerOf(run) !== 'claude') return null;
    const writers = [this.models.modelOf('draft') ?? 'claude', this.models.modelOf('chat') ?? 'claude'];
    return writers.includes('claude') ? { reason: run.sameModel, reading } : null;
  });
  /** «Claude leyendo la parte»: the status bar's line, from any view. */
  readonly activity = computed(() => {
    const run = this.run();
    if (!run || !this.running()) return null;
    const reader = this.readerOf(run) ?? this.asked(run);
    const level = this.work.work()?.nodes.find(({ id }) => id === run.branchId)?.level;
    return fill(run.passage ? es.review.activityPassage : es.review.activity, {
      model: es.settings.modelNames[reader], article: level ? agree(es.review.article, level.gender) : '', noun: level?.noun ?? '',
    });
  });

  constructor() {
    void this.engine.readingChoice().then((kept) => this.remembered.set(kept)).catch(() => undefined);
    effect(() => {
      const workId = this.work.work()?.id;
      untracked(() => { if (this.run()?.workId !== workId) this.run.set(null); });
    });
    // When the part was last read, and how much has changed since, follows each save of its text.
    effect(() => {
      const loaded = this.work.loaded();
      this.work.savedSerial();
      untracked(() => void this.readLast(loaded));
    });
  }

  /** Whether a reading is the one against the work's facts, whose comments are told apart by their tone. */
  isStory(id: string): boolean {
    return this.offered().find((reading) => reading.id === id)?.labels.includes('continuidad') === true;
  }

  /** Marks or unmarks a reading. Vivarium remembers it for the next time. */
  toggle(id: string): void {
    const chosen = this.chosen();
    const next = this.offered().map((reading) => reading.id).filter((other) => (other === id ? !chosen.includes(id) : chosen.includes(other)));
    this.remembered.set(next);
    void this.engine.readingChoice(next).catch(() => undefined);
  }

  /** «Leer la parte», or «Leer la selección» when words of it are selected. */
  async start(): Promise<void> {
    const chosen = this.chosen();
    await this.launch({ readings: this.offered().filter(({ id }) => chosen.includes(id)), passage: this.selected() });
  }

  /** Goes on from the reading it stopped in: with Codex when Claude's limit stopped it, or with whoever it was. */
  async goOn(model: Model | null = null): Promise<void> {
    const run = this.here();
    if (run && !ACTIVE.has(run.stage)) await this.launch(run, run.at, model);
  }

  /** The passage changed since it was chosen: the whole part is read instead. */
  async readWhole(): Promise<void> {
    const run = this.here();
    if (run) await this.launch({ readings: run.readings, passage: null });
  }

  async stop(): Promise<void> {
    if (!this.canStop()) return;
    this.stopping.set(true);
    try {
      await this.engine.cancelReview();
    } finally {
      this.stopping.set(false);
    }
  }

  /** «Más tarde»: the notice goes, and the comments already made stay. */
  dismiss(): void {
    if (!this.running()) this.run.set(null);
  }

  private saved(): boolean {
    return this.work.savedSerial() === this.work.editSerial();
  }

  private selected(): Passage | null {
    const [loaded, ranges] = [this.work.loaded(), this.bridge.editor?.reviewSelection()];
    return loaded && ranges ? { ranges, revision: loaded.revision, serial: this.work.editSerial() } : null;
  }

  private readerOf(run: Run): Model | null {
    return run.read.get(run.readings[run.at]?.id ?? '')?.reader ?? null;
  }

  /** The model the author gave the task, until the engine says who reads. */
  private asked(run: Run): Model {
    const labels = run.readings[run.at]?.labels ?? [];
    return this.models.modelOf(labels.includes('continuidad') ? 'consistency' : 'review') ?? 'claude';
  }

  private async launch({ readings, passage }: Pick<Run, 'readings' | 'passage'>, at = 0, model: Model | null = null): Promise<void> {
    const [workId, loaded] = [this.work.work()?.id, this.work.loaded()];
    if (this.busy() || !workId || !loaded || readings.length === 0) return;
    const read = this.readSoFar(at);
    const run: Run = { workId, branchId: loaded.view.id, readings, passage, at, read, stage: 'starting', sameModel: null, resetAt: null };
    this.run.set(run);
    this.launching.set(true);
    try {
      await this.saveFirst(loaded);
      if (this.moved(passage)) this.end('changed');
      else await this.engine.startReadings(workId, run.branchId, this.asks(run, loaded.revision, model));
    } catch {
      this.end('error');
    } finally {
      this.launching.set(false);
    }
  }

  /** What is asked of the engine: the readings left, over the part or the passage as it was when she chose it. */
  private asks({ readings, at, passage }: Run, revision: string, model: Model | null): ReadingRequest {
    const chosenIn = at > 0 || model ? passage?.revision : revision;
    return { readings: readings.slice(at).map(({ id }) => id), revision, selection: passage && { ranges: passage.ranges, revision: chosenIn ?? revision }, model };
  }

  /** Going on from a reading keeps what the ones before it left. */
  private readSoFar(at: number): ReadonlyMap<string, Read> {
    return (at > 0 ? this.here()?.read : null) ?? new Map<string, Read>();
  }

  /** Whether the passage is no longer the one she chose. */
  private moved(passage: Passage | null): boolean {
    return passage !== null && passage.serial !== this.work.editSerial();
  }

  /** What is read is what she sees: her typing is saved first, and the part is still the open one. */
  private async saveFirst(loaded: Loaded): Promise<void> {
    if (!(await this.listener) || !(await this.work.flushPending()) || this.work.loaded() !== loaded) throw new Error('The part cannot be read now');
  }

  private end(stage: RunStage): void {
    this.run.update((run) => run && { ...run, stage });
  }

  private receive(progress: ReviewProgress): void {
    const run = this.run();
    const index = run ? this.placeOf(run, progress) : -1;
    const reading = run?.readings[index];
    if (!run || !reading) return;
    const { stage } = progress;
    if (DISCONNECTED.has(stage)) this.connections.refresh();
    if (stage === 'usageLimit') this.models.refresh();
    const next = this.after(run, reading, progress);
    // One that ended well gives way to the next, which the engine starts by itself.
    const more = stage === 'done' && index + 1 < run.readings.length;
    this.run.set(more ? { ...next, at: index + 1, stage: 'starting', sameModel: null } : { ...next, at: index });
    if (stage === 'done') void this.readLast(this.work.loaded());
  }

  /** The second reading has a store and a card of its own; here it only says when the part was last read. */
  private followSecond(stage: ReviewStage): void {
    this.secondReading.set(ACTIVE.has(stage));
    if (stage === 'done') void this.readLast(this.work.loaded());
  }

  /** Which reading of the run the engine speaks of; none when it speaks of another part or of a discussion. */
  private placeOf(run: Run, { workId, branchId, commentId, reading }: ReviewProgress): number {
    if (run.workId !== workId || run.branchId !== branchId || commentId !== null) return -1;
    return run.readings.findIndex(({ id }) => id === reading);
  }

  /** The run with what the engine says of the reading under way: who reads, what it has left and how it goes. */
  private after(run: Run, { id, labels }: ReviewReading, { stage, resetAt, provider, commentsByLens, sameModelReason }: ReviewProgress): Run {
    const comments = commentsByLens.reduce((total, count) => total + count, 0);
    const read = new Map(run.read).set(id, { reader: provider ?? run.read.get(id)?.reader ?? null, comments });
    // The engine says why a run fell back to Claude. When Claude is simply what she chose it is worth saying only for the
    // reading against the work's facts, the one a second pair of eyes is for.
    const chosen = provider === 'claude' && labels.includes('continuidad') ? 'chosen' : null;
    return { ...run, read, resetAt, stage, sameModel: sameModelReason ?? chosen };
  }

  private async readLast(loaded: Loaded | null): Promise<void> {
    const round = (this.round += 1);
    const workId = this.work.work()?.id;
    if (!workId || !loaded?.view.publishable) return;
    const reading = await this.engine.lastReading(workId, loaded.view.id).catch(() => null);
    if (round === this.round && this.work.loaded()?.view.id === loaded.view.id) this.last.set({ branchId: loaded.view.id, reading });
  }
}
