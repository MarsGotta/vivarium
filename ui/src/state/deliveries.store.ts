import { DestroyRef, inject, Injectable, linkedSignal, resource, signal } from '@angular/core';
import { es } from '../copy/es';
import type { Delivery, DeliveryMove } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { copiedWithout } from '../rules/phrases';
import { WorkStore } from './work.store';

/** How long a passing notice stays, with its «Deshacer». */
const NOTICE = 8000;

/** What was just done, or could not be, and the one thing to do about it. */
export interface PassingNotice {
  readonly text: string;
  readonly icon: string;
  readonly action: string | null;
  readonly act: (() => void) | null;
}

/** The parts Entregas shows and what the author changes in them. Provided by the view, so it reads only while the view is open. */
@Injectable()
export class DeliveriesStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly destroyed = inject(DestroyRef);
  readonly workId = signal<string | null>(null);
  private readonly revision = signal(0);
  readonly data = resource({
    params: () => {
      const work = this.workId();
      return work ? { work, revision: this.revision() } : undefined;
    },
    loader: ({ params }) => this.engine.deliveries(params.work),
  });
  /** The last parts read, kept while they are read again so that nothing blinks. */
  readonly parts = linkedSignal<readonly Delivery[] | null, readonly Delivery[] | null>({
    source: () => (this.data.hasValue() ? this.data.value().parts : null),
    computation: (next, previous) => next ?? (this.data.isLoading() ? previous?.value ?? null : null),
  });
  readonly notice = signal<PassingNotice | null>(null);
  readonly busy = signal(false);
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    void this.listen();
    this.destroyed.onDestroy(() => clearTimeout(this.timer));
  }

  private async listen(): Promise<void> {
    const stop = await this.engine.onGraphChanged((work) => {
      if (!this.destroyed.destroyed && work === this.workId()) this.reload();
    }).catch(() => undefined);
    if (this.destroyed.destroyed) stop?.();
    else if (stop) this.destroyed.onDestroy(stop);
  }

  reload(): void {
    this.revision.update((value) => value + 1);
  }

  /**
   * Writes the moves. Done, it says `done` with «Deshacer»; refused, it says `stays` with the way to try again. True when
   * they were written.
   */
  async change(moves: DeliveryMove[], done: string, stays: string): Promise<boolean> {
    const work = this.workId();
    if (!work || this.busy()) return false;
    let token: string | null = null;
    const written = await this.beside(async () => {
      token = (await this.engine.changeDeliveries(work, moves)).undo;
    });
    if (!written) {
      const retry = (): void => void this.change(moves, done, stays);
      this.say({ text: stays, icon: 'circle-alert', action: es.calendar.again2, act: retry });
      return false;
    }
    const undo = token;
    this.say({ text: done, icon: 'check', action: undo ? es.calendar.undo : null, act: undo ? () => void this.undo(work, undo) : null });
    return true;
  }

  private async undo(work: string, token: string): Promise<void> {
    const written = await this.beside(() => this.engine.takeBack(work, token));
    if (written) this.notice.set(null);
    else this.say({ text: es.calendar.changedSince, icon: 'circle-alert', action: null, act: null });
  }

  /** Copies a part's text, after what was typed in it is saved. The reason when it could not. */
  async copy(partId: string): Promise<string | null> {
    const work = this.workId();
    if (!work || !(await this.work.flushPending())) return es.calendar.copyFailed;
    try {
      const without = copiedWithout(await this.engine.copyPart(work, partId));
      if (without) this.say({ text: without, icon: 'check', action: null, act: null });
      return null;
    } catch {
      return es.calendar.copyFailed;
    }
  }

  private async beside(write: () => Promise<void>): Promise<boolean> {
    this.busy.set(true);
    try {
      return await this.work.writeBeside(write);
    } catch {
      return false;
    } finally {
      this.busy.set(false);
      this.reload();
    }
  }

  private say(notice: PassingNotice): void {
    clearTimeout(this.timer);
    this.notice.set(notice);
    this.timer = setTimeout(() => this.notice.set(null), NOTICE);
  }
}
