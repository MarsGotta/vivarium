import { Injectable, computed, inject, signal } from '@angular/core';
import type { CloseDecision, VoicePending, VoiceView } from '../engine/bindings';
import { Engine } from '../engine/engine.service';

/** The author's voice, shown from the library. It belongs to the author space, not to a work. */
@Injectable({ providedIn: 'root' })
export class VoiceStore {
  private readonly engine = inject(Engine);
  readonly open = signal(false);
  readonly view = signal<VoiceView | null>(null);
  readonly failed = signal(false);
  readonly busy = signal(false);

  async show(): Promise<void> {
    this.open.set(true);
    await this.load();
  }

  /** Reads the voice without opening its screen, for the Settings window. */
  async refresh(): Promise<void> {
    await this.load();
  }

  hide(): void {
    this.open.set(false);
  }

  async setPolish(polish: boolean): Promise<void> {
    await this.change(() => this.engine.setVoicePolish(polish));
  }

  async edit(ideal: boolean, text: string, kind: string): Promise<boolean> {
    return this.change(() => this.engine.editVoice(ideal, text, kind));
  }

  /** The voice proposals the closes left, undecided: decided here with the close's own decision. */
  readonly pending = computed(() => this.view()?.pending ?? []);

  /** Accepts or rejects a voice proposal of a close, through the close's decision, and reads the voice again. */
  async decide(item: VoicePending, choice: CloseDecision['kind']): Promise<boolean> {
    return this.change(() => this.engine.decideCycleClose(
      item.workId, item.branchId, item.id, choice === 'accept' ? { kind: 'accept', edited: null } : { kind: 'reject', reason: null },
    ));
  }

  private async change(job: () => Promise<unknown>): Promise<boolean> {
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

  private async load(): Promise<void> {
    try {
      this.view.set(await this.engine.voice());
      this.failed.set(false);
    } catch {
      this.failed.set(true);
    }
  }
}
