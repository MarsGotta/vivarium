import { Injectable, computed, inject, signal } from '@angular/core';
import { es } from '../../copy/es';
import type { Block, CloseDecision, NewExample, TraitAt, VoiceAction, VoiceKindView, VoicePassage, VoicePending, VoiceSentence, VoiceVersion, VoiceSkillReceipt, VoiceView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { Notices } from '../base/notices.store';
import { movedTraits, traitField } from '../../rules/voice/voice';
import { HeldForms } from '../library/held-forms';

/** Where the author is inside Tu voz. */
export type VoicePage =
  | { at: 'overview' }
  | { at: 'current'; kind: string; index: number; fresh: boolean }
  | { at: 'ideal'; kind: string; part: 'declared' | 'passages' }
  | { at: 'proposal'; key: string };

/** A passage just marked «Esto es», while its note can still be written. */
export interface Marked {
  readonly kind: string;
  readonly index: number;
  readonly text: string;
  /** Where the words stand on screen. */
  readonly words: Words;
}

/** The edges of some words on screen. */
export interface Words {
  readonly top: number;
  readonly left: number;
  readonly bottom: number;
}

/** What she wrote in a field of the voice that is in no file. */
export interface Unwritten {
  readonly words: readonly Block[];
  /** What the file said under them; null when it has changed since then, and she has been told. */
  readonly over: string | null;
}

/** What a change to the voice is, said from what the voice holds when its turn comes. */
export type Change = (kind: VoiceKindView) => VoiceAction | null;

/** How long a write takes before it is said (EstadosCarga). */
const SAVING_AFTER_MS = 1000;

export const pendingKey = (item: VoicePending): string => `${item.workId}/${item.branchId}/${item.id}`;

/**
 * The author's voice, shown from the library. It belongs to the author space, not to a work. Changes are written one at a time,
 * each saying which trait it is about with what the engine last read of it.
 */
@Injectable({ providedIn: 'root' })
export class VoiceStore {
  private readonly engine = inject(Engine);
  private readonly forms = inject(HeldForms);
  private readonly notices = inject(Notices);
  readonly open = signal(false);
  readonly view = signal<VoiceView | null>(null);
  readonly failed = signal(false);
  readonly busy = signal(false);
  readonly page = signal<VoicePage>({ at: 'overview' });
  /** Whether no model is connected: the voice is edited the same, and no proposals arrive. */
  readonly noAi = signal(false);
  readonly saving = signal(false);
  readonly saved = signal(false);
  readonly marked = signal<Marked | null>(null);
  /** The kind of writing shown, when there are several. */
  readonly chosen = signal<string | null>(null);
  readonly shown = computed(() => {
    const kinds = this.view()?.kinds ?? [];
    return kinds.find((kind) => kind.id === this.chosen()) ?? kinds[0] ?? null;
  });
  /** Where the author was when they went to a sentence of a part: coming back shows it again. */
  private resume: VoicePage | null = null;
  private queue: Promise<unknown> = Promise.resolve();
  /** The space of what is in `view`: what another one said tells nothing about where a trait went. */
  private viewOf = '';
  private readonly flushers = new Set<() => void>();

  /** The voice proposals the closes left, undecided: decided here with the close's own decision. */
  readonly pending = computed(() => this.view()?.pending ?? []);

  async show(): Promise<void> {
    if (!this.open()) this.page.set(this.resume ?? { at: 'overview' });
    this.resume = null;
    this.open.set(true);
    this.saved.set(false);
    await Promise.all([this.load(), this.readModels()]);
  }

  /** Reads the voice without opening its screen, for the Settings window. */
  async refresh(): Promise<void> {
    await this.load();
  }

  hide(): void {
    this.flush();
    this.open.set(false);
  }

  /** Keeps where the author is before going to a part. */
  keepPlace(): void {
    this.resume = this.page();
  }

  go(page: VoicePage): void {
    this.flush();
    this.page.set(page);
  }

  kind(id: string): VoiceKindView | null {
    return this.view()?.kinds.find((kind) => kind.id === id) ?? null;
  }

  /** Which trait is meant, by its place, with what it says now. */
  at(kind: VoiceKindView, index: number): TraitAt | null {
    const item = kind.items[index];
    return item ? { index, stamp: item.stamp } : null;
  }

  /** What is written in a field and is in no file yet: it is there when the field is opened again, and closing the app asks first. */
  unwritten(field: string): Unwritten | undefined {
    return this.forms.read(`voice/${field}`)?.value as Unwritten | undefined;
  }

  keepUnwritten(field: string, page: VoicePage, value: Unwritten): void {
    this.forms.write(`voice/${field}`, { value, begun: null, place: { name: es.unsaved.where.voice, show: () => this.show().then(() => this.page.set(page)) } });
  }

  dropUnwritten(field: string): void {
    this.forms.drop(`voice/${field}`);
  }

  /** A field that writes after a pause registers how to write at once. */
  onFlush(flush: () => void): () => void {
    this.flushers.add(flush);
    return () => this.flushers.delete(flush);
  }

  flush(): void {
    for (const flush of this.flushers) flush();
  }

  /** Writes what is still in a field and waits for it, and for what a write asks for when it ends, before the app closes. */
  async settle(): Promise<void> {
    this.flush();
    let last: Promise<unknown>;
    do {
      last = this.queue;
      await last;
    } while (last !== this.queue);
  }

  /** Makes one change to a kind's voice, after those already on their way. */
  change(kindId: string, make: Change): Promise<boolean> {
    return this.enqueue(async () => {
      const kind = this.kind(kindId);
      const action = kind && make(kind);
      if (!action) return;
      const view = await this.engine.changeVoice(kindId, action);
      if (action.type === 'removeTrait') {
        for (const field of ['how', 'when'] as const) this.dropUnwritten(traitField(kindId, action.at.index, field));
      }
      this.take(view);
    });
  }

  /** Puts back what the last change wrote (⌘Z outside a text field). */
  undo(): Promise<boolean> {
    this.flush();
    return this.enqueue(async () => this.take(await this.engine.undoVoice()));
  }

  history(kind: string, name: string): Promise<VoiceVersion[]> {
    return this.engine.voiceHistory(kind, name);
  }

  sentences(query: string): Promise<VoiceSentence[]> {
    return this.engine.voiceSentences(query);
  }

  addExample(kind: string, index: number, example: NewExample): Promise<boolean> {
    return this.change(kind, (view) => {
      const at = this.at(view, index);
      return at && { type: 'addExample', at, example };
    });
  }

  /** Starts an empty voice from a document the author chooses. */
  bring(kind: string): Promise<boolean> {
    return this.enqueue(async () => {
      if (await this.engine.bringVoice(kind)) await this.read();
    });
  }

  /** «Esto es» over words of a part: they become a passage of the voice, or the author is told they did not. */
  async mark(workId: string, branchId: string, words: Words & { readonly quote: string }): Promise<void> {
    try {
      await this.engine.markVoice(workId, branchId, words.quote);
      await this.markedNow(words);
    } catch {
      this.notices.say({ text: es.voice.markFailed });
    }
  }

  /** The passage «Esto es» added, for the note and the undo. */
  private async markedNow(words: Words): Promise<void> {
    await this.load();
    const found = (this.view()?.kinds ?? []).flatMap((kind) => kind.passages.map((passage, index) => ({ kind: kind.id, index, passage })));
    const newest = found.filter(({ passage }) => this.newer(passage, found.map((other) => other.passage))).at(-1);
    if (newest) this.chosen.set(newest.kind);
    this.marked.set(newest ? { kind: newest.kind, index: newest.index, text: newest.passage.text, words } : null);
  }

  private newer(passage: VoicePassage, all: readonly VoicePassage[]): boolean {
    return all.every((other) => other.date <= passage.date);
  }

  /** «Exportar como skill»: her voice written where an assistant reads it. Null when she chose no folder. */
  exportSkill(): Promise<VoiceSkillReceipt | null> {
    return this.engine.exportVoiceSkill();
  }

  async setPolish(polish: boolean): Promise<void> {
    await this.run(() => this.engine.setVoicePolish(polish));
  }

  /** Accepts or rejects a voice proposal of a close, through the close's decision, and reads the voice again. */
  async decide(item: VoicePending, choice: CloseDecision): Promise<boolean> {
    return this.run(() => this.engine.decideCycleClose(item.workId, item.branchId, item.id, choice));
  }

  /** The author said a proposal is not them: it is not made again. */
  async decline(item: VoicePending): Promise<boolean> {
    if (!await this.decide(item, { kind: 'reject', reason: null })) return false;
    return this.run(() => this.engine.declineVoice(item.text));
  }

  private async run(job: () => Promise<unknown>): Promise<boolean> {
    if (this.busy()) return false;
    this.busy.set(true);
    try {
      await job();
      await this.load();
      return !this.failed();
    } catch {
      this.failed.set(true);
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  private enqueue(job: () => Promise<unknown>): Promise<boolean> {
    const next = this.queue.then(async () => {
      const slow = setTimeout(() => this.saving.set(true), SAVING_AFTER_MS);
      try {
        await job();
        this.failed.set(false);
        this.saved.set(true);
        return true;
      } catch {
        this.failed.set(true);
        // What is shown may be older than the files: it is read again so the next change is about what is there.
        await this.read().catch(() => undefined);
        return false;
      } finally {
        clearTimeout(slow);
        this.saving.set(false);
      }
    });
    this.queue = next;
    return next;
  }

  private async read(): Promise<void> {
    this.take(await this.engine.voice());
  }

  private take(view: VoiceView): void {
    const space = this.forms.inSpace('');
    if (space === this.viewOf) {
      for (const { id, items } of view.kinds) this.follow(id, movedTraits(this.kind(id)?.items ?? [], items));
    }
    this.viewOf = space;
    this.view.set(view);
  }

  /** A trait is told by its place in the list: what is in no file of one that changed place goes with it. */
  private follow(kind: string, moved: ReadonlyMap<number, number>): void {
    const kept = [...moved].flatMap(([from, to]) => (['how', 'when'] as const).flatMap((field) => {
      const value = this.unwritten(traitField(kind, from, field));
      return value ? [{ from: traitField(kind, from, field), to: traitField(kind, to, field), place: to, value }] : [];
    }));
    for (const { from } of kept) this.dropUnwritten(from);
    for (const { to, place, value } of kept) this.keepUnwritten(to, { at: 'current', kind, index: place, fresh: false }, value);
  }

  private async load(): Promise<void> {
    try {
      await this.read();
      this.failed.set(false);
    } catch {
      this.failed.set(true);
    }
  }

  private async readModels(): Promise<void> {
    const models = await this.engine.models(null).catch(() => null);
    this.noAi.set(models?.connected.length === 0);
  }
}
