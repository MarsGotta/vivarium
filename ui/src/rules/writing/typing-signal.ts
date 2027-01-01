// Plain TypeScript, no framework: the light "still typing" signal the editor sends the engine, so that the pause
// before saved text becomes a version counts from the author's last keystroke and not from her last save.
// The editor saves two seconds after the last edit, so the engine would otherwise count from a save that came before
// she went on typing. The signal is sent at the first edit and at most once in each quiet-free stretch after it.

/** The shortest time between two signals while the author keeps typing. */
export const TYPING_SIGNAL_MS = 30_000;

export class TypingSignal {
  private last: number | null = null;
  private readonly send: () => void;
  private readonly every: number;

  constructor(send: () => void, every: number = TYPING_SIGNAL_MS) {
    this.send = send;
    this.every = every;
  }

  /** The author edited the text at `now`, in milliseconds. */
  typed(now: number): void {
    if (this.last !== null && now - this.last < this.every) return;
    this.last = now;
    this.send();
  }
}
