import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { Model, SecondReadingRequest, SecondReadingRun, SecondReadingState, SecondReadingTrigger } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { type Refused, readingTitle } from '../../rules/review/second-reading';
import { ConnectionsStore } from '../team/connections.store';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

const SETTLE_MS = 3_000;
const DISCONNECTED = new Set(['missing', 'outdated', 'signedOut']);

/** A part of a work. */
export interface PartId {
  readonly workId: string;
  readonly branchId: string;
}

/** What a reading was, and of which part. */
export interface PartReading extends PartId {
  readonly run: SecondReadingRun;
}

const same = (a: PartId | null, b: PartId | null): boolean => a?.workId === b?.workId && a?.branchId === b?.branchId;
const keyOf = ({ workId, branchId }: PartId): string => `${workId}/${branchId}`;

/**
 * The independent second reading of a part (P23): another model reads it in a fresh context and leaves comments only. The engine
 * decides which model, holds how it goes and writes it to the part's history; this store asks for it and follows it, in the part
 * that is open and in the one she left while it is read.
 */
@Injectable({ providedIn: 'root' })
export class SecondReadingStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly connections = inject(ConnectionsStore);
  /** «Segunda lectura antes de aprobar»: what the author chose or, until she does, whether two models are connected. */
  readonly enabled = signal(false);
  readonly settingFailed = signal(false);
  /** The models connected when a reading was last asked for: who else could read. */
  readonly connected = signal<readonly Model[]>([]);
  private readonly held = signal<PartReading | null>(null);
  private readonly refusal = signal<(PartId & { readonly refused: Refused }) | null>(null);
  /** The parts whose last reading she has already answered: their card is not shown again. */
  private readonly answered = signal<ReadonlySet<string>>(new Set());
  /** The part being read now, wherever she is. */
  private readonly going = signal<PartReading | null>(null);
  /** The last reading that ended, told once. */
  readonly ended = signal<PartReading | null>(null);
  /** A part whose reading was asked for and may have ended before anything was read of it. */
  private expected: string | null = null;
  private readonly turns = new Map<string, number>();
  private readonly listener = this.engine
    .onReviewProgress(({ secondReading, workId, branchId }) => {
      if (secondReading) void this.follow({ workId, branchId });
    })
    .catch(() => null);

  readonly part = computed<PartId | null>(() => {
    const [workId, view] = [this.openWork.id(), this.session.loaded()?.view];
    return workId && view?.publishable ? { workId, branchId: view.id } : null;
  }, { equal: same });
  /** The reading of the open part, under way or ended, while she has not answered it. */
  readonly here = computed<SecondReadingRun | null>(() => {
    const [held, part] = [this.held(), this.part()];
    return held && part && same(held, part) && !this.answered().has(keyOf(held)) ? held.run : null;
  });
  /** The reading of the open part that is under way. */
  readonly active = computed(() => {
    const run = this.here();
    return run?.ended === null ? run : null;
  });
  /** A reading of the open part that could not start. */
  readonly refused = computed(() => {
    const refusal = this.refusal();
    return same(refusal, this.part()) ? refusal?.refused ?? null : null;
  });
  /** «Codex está leyendo la parte (III)»: the status bar's line, from any view. */
  readonly activity = computed(() => {
    const going = this.going();
    const node = going && this.openWork.id() === going.workId ? this.openWork.work()?.nodes.find(({ id }) => id === going.branchId) : null;
    return going && node?.level ? readingTitle(going.run, { label: node.label, level: node.level }) : null;
  });

  constructor() {
    let before: PartId | null = null;
    effect(() => {
      const part = this.part();
      untracked(() => {
        if (before) this.leave(before);
        before = part;
        if (part) void this.follow(part);
      });
    });
    // How much of the text is another now follows each save.
    effect(() => {
      this.session.savedSerial();
      untracked(() => {
        const part = this.part();
        if (part && this.here()) void this.follow(part);
      });
    });
    void this.loadSetting();
  }

  async loadSetting(): Promise<void> {
    try {
      this.enabled.set(await this.engine.secondReadingSetting());
    } catch {
      // It stays as it was.
    }
  }

  async setEnabled(next: boolean): Promise<void> {
    this.settingFailed.set(false);
    try {
      this.enabled.set(await this.engine.secondReadingSetting(next));
    } catch {
      this.settingFailed.set(true);
    }
  }

  /** What a part offers before it is approved: whether that is on, who would read it and what its history says of its text. */
  async offer({ workId, branchId }: PartId): Promise<SecondReadingState | null> {
    const offer = await this.engine.secondReadingState(workId, branchId).catch(() => null);
    if (offer) this.took(offer);
    return offer;
  }

  /** Whether a part is being read before it is approved. */
  reads(part: PartId): boolean {
    return same(this.going(), part) && this.going()?.run.trigger === 'approve';
  }

  /** Has the open part read, or what she has just accepted into it, by the model asked for or the one that did not write it. */
  async start(trigger: SecondReadingTrigger, reader: Model, model: Model | null = null): Promise<void> {
    const part = this.part();
    if (!part) return;
    try {
      await this.ask(part, { trigger, model });
    } catch (error) {
      const busy = error instanceof EngineError && error.code === 'busy';
      this.answer(part, true);
      this.refusal.set({ ...part, refused: { trigger, reader: model ?? reader, busy } });
    }
  }

  private async ask(part: PartId, request: SecondReadingRequest): Promise<void> {
    if (!(await this.listener) || !(await this.session.flushPending()) || !same(part, this.part())) throw new Error('The part cannot be read now');
    const told = this.ended();
    this.took(await this.engine.startSecondReading(part.workId, part.branchId, request));
    if (!this.going() && this.ended() === told) this.expected = keyOf(part);
    // The card of one that failed stays until this one is known; one already answered is not shown again meanwhile.
    if (!this.here()) this.held.set(null);
    this.refusal.set(null);
    this.answer(part, false);
    await this.follow(part);
  }

  /** After the author accepts a draft: what she accepted is read by itself when that is on. */
  async afterDraft(): Promise<void> {
    const part = this.part();
    const offer = part && (await this.offer(part));
    if (offer?.enabled && offer.reader && same(part, this.part())) await this.start('draftAccepted', offer.reader);
  }

  /** Stops the reading under way and waits until the engine says it ended, so that its line in the history is the last. */
  async stop(): Promise<void> {
    if (!this.going()) return;
    await this.engine.cancelReview().catch(() => undefined);
    const until = Date.now() + SETTLE_MS;
    while (this.going() && Date.now() < until) await new Promise((resolve) => setTimeout(resolve, 50));
  }

  /** She has answered what the last reading of the open part said: its card goes, and its comments stay. */
  putAway(): void {
    const part = this.part();
    if (part) this.answer(part, true);
    this.refusal.set(null);
  }

  /** A reading that could not end is not told again when she comes back to the part; one that ended is. */
  private leave(part: PartId): void {
    this.refusal.set(null);
    const held = this.held();
    if (!same(held, part) || !held?.run.ended || held.run.ended === 'done') return;
    this.answer(part, true);
  }

  private answer(part: PartId, is: boolean): void {
    this.answered.update((parts) => {
      const next = new Set(parts);
      if (is) next.add(keyOf(part));
      else next.delete(keyOf(part));
      return next;
    });
  }

  private took(offer: SecondReadingState): void {
    this.enabled.set(offer.enabled);
    this.connected.set(offer.connected);
  }

  /** Reads how the reading of a part goes. Of two asked at once only the last answer counts: it saw the latest. */
  private async follow(part: PartId): Promise<void> {
    const key = keyOf(part);
    const turn = (this.turns.get(key) ?? 0) + 1;
    this.turns.set(key, turn);
    const run = await this.engine.secondReadingRun(part.workId, part.branchId).catch(() => null);
    if (this.turns.get(key) !== turn) return;
    const reading = run && { ...part, run };
    if (same(part, this.part())) this.held.set(reading);
    if (reading?.run.ended === null) this.going.set(reading);
    else if (same(this.going(), part) || this.expected === key) this.end(reading);
  }

  private end(reading: PartReading | null): void {
    this.going.set(null);
    this.expected = null;
    if (!reading) return;
    if (DISCONNECTED.has(reading.run.ended ?? '')) {
      this.connections.refresh();
      this.connections.refreshCodex();
    }
    this.ended.set(reading);
  }
}
