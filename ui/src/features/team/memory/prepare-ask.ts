// Settings asks the main window to prepare the team and waits for its answer. This is only the waiting, with nothing of Angular in it.
// It claims nothing it does not know: when the main window is slow, the row stops saying «asking» and says nothing at all, and the
// answer, whenever it comes, tells the truth. The listener lives until an answer arrives or the window is closed.

export type PrepareAnswer = 'started' | 'noWork' | 'blocked';

/** What the row shows: the wait, an answer, or nothing. */
export type PrepareState = 'asking' | PrepareAnswer | null;

/** The two sides of the exchange with the main window. */
export interface PrepareChannel {
  /** Calls `handler` with each answer; resolves to how to stop listening. */
  listen: (handler: (answer: PrepareAnswer) => void) => Promise<() => void>;
  /** Asks the main window to prepare the team. */
  ask: () => Promise<void>;
}

export class PrepareAsk {
  private stop: (() => void) | null = null;
  private timer: ReturnType<typeof setTimeout> | null = null;
  private closed = false;
  private turn = 0;
  private readonly channel: PrepareChannel;
  private readonly show: (state: PrepareState) => void;
  private readonly patience: number;

  /** `patience` is how long the row says «asking» before it stops claiming anything. */
  constructor(channel: PrepareChannel, show: (state: PrepareState) => void, patience: number) {
    this.channel = channel;
    this.show = show;
    this.patience = patience;
  }

  /** Asks again: whatever was waited for before is let go. */
  async start(): Promise<void> {
    this.release();
    const turn = ++this.turn;
    this.show('asking');
    this.timer = setTimeout(() => {
      this.timer = null;
      if (turn === this.turn) this.show(null);
    }, this.patience);
    try {
      const stop = await this.channel.listen((answer) => {
        if (turn !== this.turn) return;
        this.show(answer);
        this.release();
      });
      if (this.closed || turn !== this.turn) {
        stop();
        return;
      }
      this.stop = stop;
      await this.channel.ask();
    } catch {
      if (turn !== this.turn) return;
      this.show('blocked');
      this.release();
    }
  }

  /** The window is gone: nothing is waited for any more. */
  close(): void {
    this.closed = true;
    this.release();
  }

  private release(): void {
    if (this.timer !== null) clearTimeout(this.timer);
    this.timer = null;
    this.stop?.();
    this.stop = null;
  }
}
