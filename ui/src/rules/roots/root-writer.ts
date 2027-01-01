// Plain TypeScript, no framework: the changes to a root that wait to be written, and how they are made (P6). Each is written on
// the revision the one before left. One made on another revision, or refused because the file moved on, is made again over the
// file as it is now only while the piece it touches is as she had it; otherwise it waits and the page asks. The Mac, the iPhone
// and the iPad write through this.
import type { RemovedProperty, RootProperties } from '../../engine/bindings';
import { plainName } from './properties';
import { type RootSeen, type RootWrite, verdict } from './root-writes';

/** What the writer needs of the engine for one root. */
export interface RootFile {
  read(): Promise<RootSeen>;
  change(base: string, write: Exclude<RootWrite, { kind: 'describe' }>): Promise<RootProperties>;
  describe(base: string, words: string): Promise<string>;
  remove(base: string, name: string): Promise<RemovedProperty>;
  /** Whether a refusal says the file moved on. */
  stale(error: unknown): boolean;
  /** The refusal that asks her, as for any outside change. */
  clash(): Error;
}

/** What the page is told as the writing goes. */
export interface Shown {
  /** The root as the page has it, before the first change waits. */
  asRead(): RootSeen | null;
  data(data: RootProperties): void;
  described(words: string): void;
  held(writes: readonly RootWrite[]): void;
}

/** What a run of writes left: the file's revision, and whether the file had changed under the page. */
export interface Written {
  readonly revision: string;
  readonly movedOn: boolean;
}

/** The changes that wait, and the root as they were made on it. */
export interface Waiting {
  readonly writes: readonly RootWrite[];
  readonly seen: RootSeen | null;
}

/** What two writes have in common when the later one takes the place of the earlier: the same value, typed further. */
function target(write: RootWrite): string | null {
  if (write.kind === 'describe') return 'describe';
  if (write.kind !== 'put') return null;
  const { since, of, who } = write.value;
  return ['put', plainName(write.name), since ?? '', of ?? '', who ?? ''].join('\n');
}

export class RootWriter {
  private queue: RootWrite[] = [];
  /** The root as the waiting changes were made on it, her own earlier writes included. */
  private had: RootSeen | null = null;

  constructor(private readonly shown: Shown) {}

  get pending(): boolean {
    return this.queue.length > 0;
  }

  drop(): void {
    this.queue = [];
    this.had = null;
    this.shown.held([]);
  }

  push(write: RootWrite): void {
    if (!this.queue.length) this.had = this.shown.asRead();
    const key = target(write);
    const last = this.queue.at(-1);
    if (key !== null && last && target(last) === key) this.queue.pop();
    this.queue.push(write);
  }

  /** What waits, taken out: the same root read again keeps it. */
  take(): Waiting {
    const taken = { writes: this.queue, seen: this.had };
    this.drop();
    return taken;
  }

  restore({ writes, seen }: Waiting): void {
    this.queue = [...writes];
    this.had = seen;
  }

  /** Writes what waits, in order. */
  async write(file: RootFile, base: string): Promise<Written> {
    let revision = base;
    let movedOn = false;
    let refused: RootWrite | null = null;
    for (let write = this.queue[0]; write; write = this.queue[0]) {
      if (this.had?.data.revision !== revision) {
        const found = await this.weigh(file, write);
        movedOn ||= found.revision !== revision;
        revision = found.revision;
        if (found.done) {
          this.queue.shift();
          continue;
        }
      }
      try {
        revision = await this.one(file, revision, write);
      } catch (error) {
        if (refused === write || !file.stale(error)) throw error;
        refused = write;
        revision = (await file.read()).data.revision;
        movedOn = true;
        continue;
      }
      if (this.queue[0] === write) this.queue.shift();
    }
    this.shown.held([]);
    return { revision, movedOn };
  }

  /** The next change against the file as it is: where it goes, whether it is already said, or the question. */
  private async weigh(file: RootFile, write: RootWrite): Promise<{ revision: string; done: boolean }> {
    const now = await file.read();
    const found = verdict(write, this.had ?? now, now);
    if (found === 'clash') {
      this.keepInSight();
      throw file.clash();
    }
    this.had = now;
    return { revision: now.data.revision, done: found === 'done' };
  }

  /** What waits and cannot be written is shown beside the question. */
  keepInSight(): void {
    if (this.queue.length) this.shown.held([...this.queue]);
  }

  private async one(file: RootFile, base: string, write: RootWrite): Promise<string> {
    if (write.kind === 'describe') {
      const revision = await file.describe(base, write.words);
      if (this.had) this.had = { data: { ...this.had.data, revision }, description: write.words.trim() };
      this.shown.described(write.words.trim());
      return revision;
    }
    const data = await file.change(base, write);
    this.had = { data, description: this.had?.description ?? '' };
    this.shown.data(data);
    return data.revision;
  }

  /** Takes a property out: on a file that moved on, only while that property is as she had it. */
  async remove(file: RootFile, base: string, name: string): Promise<{ removed: RemovedProperty; movedOn: boolean }> {
    const had = this.shown.asRead();
    try {
      return { removed: await file.remove(base, name), movedOn: false };
    } catch (error) {
      if (!file.stale(error)) throw error;
      const write = { kind: 'remove', name } as const;
      const now = await file.read();
      if (!had || verdict(write, had, now) !== 'apply') {
        this.shown.held([write]);
        throw file.clash();
      }
      return { removed: await file.remove(now.data.revision, name), movedOn: true };
    }
  }
}
