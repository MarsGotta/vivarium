// Plain TypeScript, no framework: when the text is saved. Two seconds after the last edit, one save at
// a time, and immediately when something is about to leave the branch.

export type SaveResult = 'saved' | 'failed' | 'conflict';

export interface Timers {
  set(callback: () => void, milliseconds: number): unknown;
  clear(handle: unknown): void;
}

/** The pause without typing that saves. */
export const AUTOSAVE_MS = 2000;

export class SaveScheduler {
  private timer: unknown = null;
  private running: Promise<SaveResult> | null = null;
  private dirty = false;
  private paused = false;
  private held = false;
  private readonly save: () => Promise<SaveResult>;
  private readonly timers: Timers;
  private readonly delay: number;

  constructor(save: () => Promise<SaveResult>, timers: Timers, delay: number = AUTOSAVE_MS) {
    this.save = save;
    this.timers = timers;
    this.delay = delay;
  }

  /** Whether the author has text the file does not hold yet, or a save is on its way. */
  get unsaved(): boolean {
    return this.dirty || this.running !== null || this.timer !== null;
  }

  /** An outside edit must be resolved before saving again. */
  get waitingForConflict(): boolean {
    return this.paused;
  }

  /** The author edited the text. */
  edited(): void {
    this.dirty = true;
    if (!this.paused && !this.held) this.arm();
  }

  /** Nothing is saved until `resume()` or `reset()`: a question is waiting for the author. */
  pause(): void {
    this.paused = true;
    this.disarm();
  }

  /** What waited is saved a moment later. */
  resume(): void {
    this.paused = false;
    if (this.dirty && !this.held && this.timer === null) this.arm();
  }

  /** Something else is about to write the file, once no save is on its way: nothing more is saved by itself until `release()`. */
  hold(): Promise<SaveResult> {
    this.held = true;
    this.disarm();
    return this.idle();
  }

  release(): void {
    this.held = false;
    if (this.dirty && !this.paused) this.arm();
  }

  /** The editor holds what the file holds: nothing to save, nothing waiting. */
  reset(): void {
    this.dirty = false;
    this.paused = false;
    this.disarm();
  }

  /** Waits for a save already on its way, and for any that follows it at once, and says how the last one went; it starts none. */
  async idle(): Promise<SaveResult> {
    let result: SaveResult = 'saved';
    while (this.running !== null) result = await this.running;
    return result;
  }

  /** Saves what is unsaved now, and waits for a save already on its way. */
  async flush(): Promise<void> {
    let result: SaveResult = 'saved';
    while (result === 'saved' && !this.paused && (this.dirty || this.running !== null)) {
      this.disarm();
      result = await this.run();
    }
  }

  private arm(): void {
    this.disarm();
    this.timer = this.timers.set(() => {
      this.timer = null;
      void this.run();
    }, this.delay);
  }

  private disarm(): void {
    if (this.timer === null) return;
    this.timers.clear(this.timer);
    this.timer = null;
  }

  private run(): Promise<SaveResult> {
    if (this.running) return this.running;
    if (!this.dirty) return Promise.resolve('saved');
    this.dirty = false;
    const job = this.save()
      .catch((): SaveResult => 'failed')
      .then((result) => this.finish(result));
    this.running = job;
    return job;
  }

  private finish(result: SaveResult): SaveResult {
    this.running = null;
    if (result !== 'saved') this.dirty = true;
    if (result === 'conflict') this.pause();
    if (result === 'saved' && this.dirty && !this.paused && !this.held) this.arm();
    return result;
  }
}


export const WINDOW_TIMERS: Timers = {
  set: (callback, milliseconds) => window.setTimeout(callback, milliseconds),
  clear: (handle) => window.clearTimeout(handle as number),
};
