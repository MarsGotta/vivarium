import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import { agree, es, fill } from '../copy/es';
import type { Model, SecondReadingRun, SecondReadingSkip, SecondReadingTrigger } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { type CardAct, type CardContext, type ReadingCard, readingCard, refusedCard, reopenedCard, wantsReading } from '../rules/second-reading';
import { CommentsStore } from './comments.store';
import type { PassingNotice } from './deliveries.store';
import type { OutsideDetail } from './outside.store';
import { type PartId, type PartReading, SecondReadingStore } from './second-reading.store';
import { WorkStore } from './work.store';

/** How long a passing notice stays, with its «Deshacer». */
const NOTICE = 8000;
const EDITOR_WAIT = 3_000;

/** It ended, it left nothing and the text is still the one it read. */
const nothingToSay = (run: SecondReadingRun): boolean => run.ended === 'done' && run.comments === 0 && run.changed === 0;

/**
 * «Aprobar» (P23): the author says a part stays as it is. While the second reading is on another model reads it first, and its
 * card says how that goes under the part's title; nothing it says or fails to say ever keeps the part from being approved.
 */
@Injectable({ providedIn: 'root' })
export class ApprovalStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly comments = inject(CommentsStore);
  private readonly reading = inject(SecondReadingStore);
  private readonly copy = es.secondReading;
  /** A press is being answered: the part is being approved, or its reading is about to start. */
  readonly busy = signal(false);
  readonly notice = signal<PassingNotice | null>(null);
  /** Moves each time she asks for something whose answer is the card: it takes the focus then. */
  readonly called = signal(0);
  /** What changed since she approved the open part, while she looks at it; `none` when no version keeps what she approved. */
  readonly changes = signal<OutsideDetail['passages'] | 'none' | null>(null);
  /** The reading is stopped because the part is approved without it: nothing is to be said of its end. */
  private passing = false;
  private timer: ReturnType<typeof setTimeout> | undefined;

  /** The open part, while it is a draft whose text is on screen. */
  private readonly draft = computed(() => {
    const part = this.work.current();
    return part?.publishable && part.status === 'draft' && !this.work.reading() ? part : null;
  });
  readonly card = computed<ReadingCard | null>(() => {
    const part = this.draft();
    if (!part || this.settling()) return null;
    const context: CardContext = { part, readings: this.work.work()?.readings ?? [], connected: this.reading.connected(), now: Date.now() / 1000 };
    const [run, refused] = [this.reading.here(), this.reading.refused()];
    const card = refused ? refusedCard(refused, context) : run && readingCard(run, context);
    return card ?? (part.reopened ? reopenedCard(part, this.changes() !== null) : null);
  });
  /** The reading ended with nothing to say and the part is being approved by itself: no card asks what is already being done. */
  private readonly settling = computed(() => {
    const run = this.reading.here();
    return this.busy() && run !== null && nothingToSay(run);
  });
  /** Whether the part's header offers «Aprobar»: not while its card does. */
  readonly offered = computed(() => {
    if (!this.draft()) return false;
    const card = this.card();
    return !card || card.kind === 'reopened' || this.trigger() === 'draftAccepted';
  });
  private readonly trigger = computed<SecondReadingTrigger>(() => (this.reading.refused() ?? this.reading.here())?.trigger ?? 'approve');

  constructor() {
    effect(() => {
      const ended = this.reading.ended();
      untracked(() => { if (ended) void this.onEnded(ended); });
    });
    effect(() => {
      this.reading.part();
      untracked(() => this.changes.set(null));
    });
    // What she is looking at follows what she goes on changing.
    effect(() => {
      this.work.savedSerial();
      untracked(() => {
        const part = this.reading.part();
        if (part && this.changes() !== null) void this.readChanges(part);
      });
    });
  }

  /** «Aprobar», from the part's header, its menu or Entregas: another model reads it first when that is on and none has read this text. */
  async approve(): Promise<void> {
    if (this.busy() || !this.draft()) return;
    if (this.card()?.kind === 'read' || this.reading.active()?.trigger === 'approve') return this.approveNow();
    await this.answering(async (part) => {
      if (this.reading.active()) await this.stopQuietly();
      if (!(await this.work.flushPending())) return;
      const offer = await this.reading.offer(part);
      if (offer?.reader && wantsReading(offer)) await this.read('approve', offer.reader);
      else await this.give(part, offer?.enabled ? 'noModel' : 'off');
    });
  }

  /** What she presses in the card. */
  act(act: CardAct): void {
    switch (act) {
      case 'stop': return void this.answering(() => this.reading.stop());
      case 'approve': return void this.approveNow();
      case 'draft': return void this.keepDraft();
      case 'again': return void this.readAgain(false);
      case 'other': return void this.readAgain(true);
      case 'changes': return void this.lookAtChanges();
    }
  }

  /** «Ver qué cambió», from Entregas: the changes unfold in the card. */
  async showChanges(): Promise<void> {
    if (!this.draft()?.reopened || this.reading.active() || this.changes() !== null) return;
    this.reading.putAway();
    this.called.update((times) => times + 1);
    await this.lookAtChanges();
  }

  /** Whether Entregas has to take her to the part: it is being read, or another model is to read it first. */
  async readsFirst(part: PartId): Promise<boolean> {
    return this.reading.reads(part) || wantsReading(await this.reading.offer(part));
  }

  /** Approves the text as it is, whatever the reading said or did not get to say. */
  private approveNow(): Promise<void> {
    return this.answering(async (part) => {
      await this.stopQuietly();
      if (await this.work.flushPending()) await this.give(part, this.reading.enabled() ? 'declined' : 'off');
    });
  }

  private async answering(run: (part: PartId) => Promise<void>): Promise<void> {
    const part = this.reading.part();
    if (!part || this.busy()) return;
    this.busy.set(true);
    try {
      await run(part);
    } finally {
      this.busy.set(false);
    }
  }

  private async stopQuietly(): Promise<void> {
    if (!this.reading.active()) return;
    this.passing = true;
    try {
      await this.reading.stop();
    } finally {
      this.passing = false;
    }
  }

  private async read(trigger: SecondReadingTrigger, reader: Model, model: Model | null = null): Promise<void> {
    if (trigger === 'approve') {
      this.comments.tab.set('comentarios');
      this.work.panelShown.set(true);
    }
    this.called.update((times) => times + 1);
    await this.reading.start(trigger, reader, model);
  }

  private readAgain(byOther: boolean): Promise<void> {
    const last = this.reading.refused() ?? this.reading.here();
    if (!last) return Promise.resolve();
    const reader = byOther ? this.reading.connected().find((model) => model !== last.reader) ?? last.reader : last.reader;
    return this.answering(() => this.read(last.trigger, reader, reader));
  }

  /** «Seguir en borrador»: what the reading said, or that the part changed after it was approved, is answered. */
  private keepDraft(): Promise<void> {
    return this.answering(async () => {
      const [changed, approving] = [this.draft()?.reopened, this.trigger() === 'approve'];
      this.reading.putAway();
      if (changed && approving) await this.work.setPublicationState({ kind: 'draft' });
    });
  }

  private async lookAtChanges(): Promise<void> {
    const part = this.reading.part();
    if (!part) return;
    if (this.changes() !== null) {
      this.changes.set(null);
      return;
    }
    this.changes.set('reading');
    await this.work.flushPending();
    await this.readChanges(part);
  }

  private async readChanges(part: PartId): Promise<void> {
    const changes = await this.engine.approvedChanges(part.workId, part.branchId).then((passages) => passages ?? 'none' as const, () => 'unread' as const);
    if (this.reading.part() === part && this.changes() !== null) this.changes.set(changes);
  }

  /** The reading of a part ended: with nothing to say and the same text it is approved by itself; the rest is said by its card. */
  private async onEnded({ run, ...part }: PartReading): Promise<void> {
    if (part.workId !== this.work.work()?.id) return;
    if (run.ended === 'cancelled' && !this.passing) {
      this.say({ text: this.copy.stopped, icon: 'check', action: this.copy.goOn, act: () => void this.goOn(part, run) });
    }
    if (nothingToSay(run) && run.trigger === 'approve' && !this.busy()) await this.settle(part);
  }

  private async settle(part: PartId): Promise<void> {
    this.busy.set(true);
    try {
      if (await this.isAsRead(part)) await this.give(part, null, true);
    } finally {
      this.busy.set(false);
    }
  }

  /** Whether a part's text is still the one that was read, with what she is typing saved first. */
  private async isAsRead(part: PartId): Promise<boolean> {
    if (this.reading.part()?.branchId === part.branchId && !(await this.work.flushPending())) return false;
    const run = await this.engine.secondReadingRun(part.workId, part.branchId).catch(() => null);
    return run?.changed === 0;
  }

  /** «Seguir», on the notice of a reading she stopped: it goes on from where it was, in its part. */
  private async goOn(part: PartId, { trigger, reader }: PartReading['run']): Promise<void> {
    this.quiet();
    if (this.reading.part()?.branchId !== part.branchId) await this.work.openBranch(part.branchId);
    if (this.reading.part()?.branchId === part.branchId) await this.answering(() => this.read(trigger, reader, reader));
  }

  /** Approves a part and says so, with the way to take it back. `without` is why no reading was made of it, for its history. */
  private async give(part: PartId, without: SecondReadingSkip | null, clean = false): Promise<void> {
    const { workId, branchId } = part;
    const open = (): boolean => this.reading.part()?.branchId === branchId;
    if (without && open()) await this.engine.skipSecondReading(workId, branchId, without, 'approve').catch(() => undefined);
    let token = null as string | null;
    const written = await this.beside(async () => {
      token = (await this.engine.changeDeliveries(workId, [{ branchId, change: { kind: 'approve' } }])).undo;
    });
    if (!written) return this.say({ text: es.control.failed, icon: 'circle-alert', action: null, act: null });
    if (open()) this.reading.putAway();
    this.say({ text: this.approvedWords(branchId, clean), icon: 'check', ...this.wayBack(workId, token) });
  }

  private wayBack(workId: string, token: string | null): Pick<PassingNotice, 'action' | 'act'> {
    return token === null ? { action: null, act: null } : { action: this.copy.undo, act: () => void this.undo(workId, token) };
  }

  /** «Parte (III) aprobada», and that the reading left nothing when it did not. */
  private approvedWords(branchId: string, clean: boolean): string {
    const node = this.work.work()?.nodes.find(({ id }) => id === branchId);
    return fill(agree(clean ? this.copy.approvedClean : this.copy.approved, node?.level.gender ?? 'feminine'), { label: node?.label ?? '' });
  }

  private async undo(workId: string, token: string): Promise<void> {
    if (await this.beside(() => this.engine.takeBack(workId, token))) this.quiet();
    else this.say({ text: es.calendar.changedSince, icon: 'circle-alert', action: null, act: null });
  }

  /** Writes beside the text once nothing else holds the editor: a part being opened is waited for. */
  private async beside(write: () => Promise<void>): Promise<boolean> {
    const until = Date.now() + EDITOR_WAIT;
    while (!this.work.editorFree() && Date.now() < until) await new Promise((resolve) => setTimeout(resolve, 50));
    return this.work.writeBeside(write).catch(() => false);
  }

  private quiet(): void {
    clearTimeout(this.timer);
    this.notice.set(null);
  }

  private say(notice: PassingNotice): void {
    clearTimeout(this.timer);
    this.notice.set(notice);
    this.timer = setTimeout(() => this.notice.set(null), NOTICE);
  }
}
