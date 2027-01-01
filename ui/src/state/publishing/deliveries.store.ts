import { DestroyRef, effect, inject, Injectable, linkedSignal, resource, signal, untracked } from '@angular/core';
import { es } from '../../copy/es';
import type { Delivery, DeliveryMove } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { listenTo } from '../../rules/listen-to';
import { dayOf } from '../../rules/time';
import { copiedWithout } from '../../rules/phrases';
import { EngineWritesStore } from '../writing/engine-writes.store';
import { EditorSessionStore } from '../writing/editor-session.store';
import { type NoticeAction, Notices } from '../base/notices.store';

/** The parts Entregas shows and what the author changes in them. Provided by the view, so it reads only while the view is open. */
@Injectable()
export class DeliveriesStore {
  private readonly engine = inject(Engine);
  private readonly writes = inject(EngineWritesStore);
  private readonly session = inject(EditorSessionStore);
  private readonly destroyed = inject(DestroyRef);
  readonly workId = signal<string | null>(null);
  private readonly revision = signal(0);
  private readonly day = signal(dayOf(new Date()));
  /** The day it is. The view lives as long as the work is open: it is read again as she comes to it and back to the window. */
  readonly today = this.day.asReadonly();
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
  private readonly notices = inject(Notices);
  readonly busy = signal(false);

  constructor() {
    void listenTo(this.destroyed, this.engine.onGraphChanged, (work) => {
      if (work === this.workId()) this.reload();
    });
    effect(() => {
      if (this.workId()) untracked(() => void this.readDay());
    });
    const back = (): void => void this.readDay();
    window.addEventListener('focus', back);
    this.destroyed.onDestroy(() => window.removeEventListener('focus', back));
  }

  /** Reads the day by the engine's clock; the one known already stands when it cannot be read. */
  async readDay(): Promise<string> {
    const now = await this.engine.clockNow().catch(() => null);
    if (now !== null) this.day.set(dayOf(new Date(now * 1000)));
    return this.day();
  }

  reload(): void {
    this.revision.update((value) => value + 1);
  }

  /**
   * Writes the moves. Done, it says `done` with «Deshacer»; refused, it says `stays` with the way to try again. True when
   * they were written. The work is the one the notice was said of: she may try again after she has left the view.
   */
  async change(moves: DeliveryMove[], done: string, stays: string, work = this.workId()): Promise<boolean> {
    if (!work || this.busy()) return false;
    let token: string | null = null;
    const written = await this.beside(async () => {
      token = (await this.engine.changeDeliveries(work, moves)).undo;
    });
    if (!written) {
      const retry = (): void => void this.change(moves, done, stays, work);
      this.say(stays, 'circle-alert', { label: es.calendar.again2, run: retry });
      return false;
    }
    const undo = token;
    this.say(done, 'check', undo ? { label: es.calendar.undo, run: () => void this.undo(work, undo) } : null);
    return true;
  }

  private async undo(work: string, token: string): Promise<void> {
    if (!(await this.beside(() => this.engine.takeBack(work, token)))) this.say(es.calendar.changedSince, 'circle-alert');
  }

  /** Copies a part's text, after what was typed in it is saved. The reason when it could not. */
  async copy(partId: string): Promise<string | null> {
    const work = this.workId();
    if (!work || !(await this.session.flushPending())) return es.calendar.copyFailed;
    try {
      const without = copiedWithout(await this.engine.copyPart(work, partId));
      if (without) this.say(without, 'check');
      return null;
    } catch {
      return es.calendar.copyFailed;
    }
  }

  private async beside(write: () => Promise<void>): Promise<boolean> {
    this.busy.set(true);
    try {
      return await this.writes.writeBeside(write);
    } catch {
      return false;
    } finally {
      this.busy.set(false);
      this.reload();
    }
  }

  private say(text: string, icon: string, action: NoticeAction | null = null): void {
    this.notices.say({ text, icon, action });
  }
}
