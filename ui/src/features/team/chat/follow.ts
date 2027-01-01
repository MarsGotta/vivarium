import { afterNextRender, afterRenderEffect, DestroyRef, inject, type Signal, signal } from '@angular/core';
import { ChatSpot, type ReadingSpot } from '../../../state/team/chat-spot';
import { ChatStore } from '../../../state/team/chat.store';

/** How far from the end still counts as being at it. */
const NEAR = 24;
/** How long the words she was at are held in place while the conversation is being drawn again. */
const SETTLES = 2_000;

export interface ThreadFollower {
  /** She has gone up to read. */
  readonly away: Signal<boolean>;
  toEnd(): void;
}

const bottomOf = (box: HTMLElement): number => box.scrollHeight - box.clientHeight;
const pieces = (box: HTMLElement): readonly Element[] => [...(box.querySelector('.turns')?.children ?? [])];

/** The piece of the conversation at the top of the box, and how much of it is above. */
function spotIn(box: HTMLElement, conversation: string): ReadingSpot | null {
  const top = box.getBoundingClientRect().top;
  const all = pieces(box);
  const piece = all.findIndex((one) => one.getBoundingClientRect().bottom > top);
  const seen = all[piece]?.getBoundingClientRect();
  return seen ? { conversation, piece, within: Math.max(0, (top - seen.top) / seen.height) } : null;
}

function bringBack(box: HTMLElement, { piece, within }: ReadingSpot): void {
  const seen = pieces(box)[piece]?.getBoundingClientRect();
  if (seen) box.scrollTop += seen.top + within * seen.height - box.getBoundingClientRect().top;
}

/** The box of the conversation: whether she is at its end, and the words it holds in place for a moment. */
class Thread {
  readonly away = signal(false);
  private bottom = 0;
  private held: { readonly at: ReadingSpot; readonly until: number } | null = null;

  constructor(private readonly box: () => HTMLElement | undefined, private readonly spot: ChatSpot) {}

  hold(at: ReadingSpot): void {
    this.held = { at, until: performance.now() + SETTLES };
  }

  /** The conversation grew, or was drawn: its end stays in sight, unless she is reading above. */
  follow(toEnd = false): void {
    const box = this.box();
    if (!box) return;
    if (toEnd || (this.held && performance.now() > this.held.until)) this.held = null;
    const bottom = bottomOf(box);
    if (this.held) bringBack(box, this.held.at);
    else if (toEnd || box.scrollTop >= Math.min(this.bottom, bottom) - NEAR) box.scrollTop = box.scrollHeight;
    this.bottom = bottom;
    this.look(box);
  }

  /** Notes where she is each time she moves; whatever she does herself lets go of the words held in place. */
  listen(conversation: () => string | null, signal: AbortSignal): void {
    const box = this.box();
    if (!box) return;
    for (const hers of ['wheel', 'pointerdown', 'keydown']) box.addEventListener(hers, () => (this.held = null), { signal, passive: true });
    box.addEventListener('scroll', () => {
      this.look(box);
      const id = conversation();
      if (!this.held && id !== null) this.spot.reading = this.away() ? spotIn(box, id) : null;
    }, { signal, passive: true });
  }

  private look(box: HTMLElement): void {
    this.away.set(bottomOf(box) - box.scrollTop > NEAR);
  }
}

/**
 * Keeps the end of the conversation in sight while it grows, unless the author has gone up to read. A new question, and a
 * notice that has just come, always bring the end back. The same conversation shown in another place, the panel or the whole
 * window, opens at the words she was at. Called where a component is built.
 */
export function followThread(box: () => HTMLElement | undefined, history: () => HTMLElement | undefined): ThreadFollower {
  const chat = inject(ChatStore);
  const spot = inject(ChatSpot);
  const destroy = inject(DestroyRef);
  const thread = new Thread(box, spot);
  let turnId: string | null = null;
  let previousIssue: ReturnType<ChatStore['issue']> = null;
  /** The first time the conversation shows here: the words she was at, when she was reading it somewhere else. */
  const takesBack = (): boolean => {
    const at = spot.reading;
    if (at === null || at.conversation !== chat.selectedId()) return false;
    thread.hold(at);
    return true;
  };
  afterNextRender(() => {
    const words = history();
    if (!words) return;
    const observer = new ResizeObserver(() => thread.follow());
    observer.observe(words);
    destroy.onDestroy(() => observer.disconnect());
  });
  afterRenderEffect((onCleanup) => {
    const stop = new AbortController();
    thread.listen(() => chat.selectedId(), stop.signal);
    onCleanup(() => stop.abort());
  });
  afterRenderEffect(() => {
    const id = chat.turn()?.id ?? null;
    const issue = chat.issue();
    const kept = turnId === null && id !== null && takesBack();
    thread.follow((id !== turnId && !kept) || (issue !== null && issue !== previousIssue));
    turnId = id;
    previousIssue = issue;
  });
  return { away: thread.away.asReadonly(), toEnd: () => thread.follow(true) };
}
