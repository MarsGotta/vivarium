import { Injectable, computed, signal } from '@angular/core';

/** What a button of a notice says and does. */
export interface NoticeAction {
  readonly label: string;
  readonly run: () => void;
}

/** What was just done, or could not be, with at most two things to do about it. */
export interface Notice {
  readonly text: string;
  readonly icon?: string | null;
  readonly action?: NoticeAction | null;
  /** A second way out, beside the first («Abrir» and «Deshacer»). */
  readonly second?: NoticeAction | null;
  /** It waits to be pressed, or for the next notice: it holds what the author would lose with it. */
  readonly stays?: boolean;
}

/** Where a column has the notice stand: how far it is from each side of the window and how far over its foot the notice ends. */
export interface NoticeRoom {
  readonly start: number;
  readonly end: number;
  readonly over: number;
}

/** How long a notice stays: longer with something to do about it, to be read and decided. */
const WITH_ACTION_MS = 10_000;
const PLAIN_MS = 6_000;

/**
 * The passing notice of the window: one at a time, the last one said. It speaks of the work that was open when it was said
 * and goes with it, so that nothing it offers is ever done to another.
 */
@Injectable({ providedIn: 'root' })
export class Notices {
  private readonly said = signal<Notice | null>(null);
  readonly shown = this.said.asReadonly();
  /** The columns in sight that the notice speaks of, each with its room, the last one over the others. */
  private readonly columns = signal<ReadonlyMap<object, NoticeRoom>>(new Map());
  /** Where the window draws the notice: the room of the last column, or null to centre it on the window. */
  readonly room = computed(() => [...this.columns().values()].at(-1) ?? null);
  /** The places nearer than the window that draw the notice while they stand, the last one over the others. */
  private readonly places = signal<readonly object[]>([]);
  readonly nearest = computed(() => this.places().at(-1) ?? null);
  private timer: ReturnType<typeof setTimeout> | undefined;
  private work: string | null = null;

  /** Says a notice in the place of the one showing. Gives it back, to ask later whether it still shows or to take it away. */
  say(notice: Notice): Notice {
    clearTimeout(this.timer);
    this.said.set(notice);
    if (!notice.stays) this.timer = setTimeout(() => this.drop(notice), notice.action ? WITH_ACTION_MS : PLAIN_MS);
    return notice;
  }

  /** Takes `notice` away, unless another has taken its place. */
  drop(notice: Notice | null): void {
    if (!notice || this.said() !== notice) return;
    clearTimeout(this.timer);
    this.said.set(null);
  }

  /** Presses a button of the notice showing, which goes first: a second press finds nothing. */
  act(button: 'action' | 'second'): void {
    const notice = this.said();
    this.drop(notice);
    notice?.[button]?.run();
  }

  /** The work that is open now. What was said of another goes. */
  follow(work: string | null): void {
    if (work === this.work) return;
    this.work = work;
    this.drop(this.said());
  }

  /** A column comes into sight or moves, keeping its turn; with no room it is taken away. */
  place(column: object, room: NoticeRoom | null): void {
    this.columns.update((columns) => {
      const next = new Map(columns);
      if (room) next.set(column, room);
      else next.delete(column);
      return next;
    });
  }

  /** A place that draws the notice itself starts to stand; what comes back ends that. */
  takeOver(place: object): () => void {
    this.places.update((places) => [...places, place]);
    return () => this.places.update((places) => places.filter((other) => other !== place));
  }
}
