import { Injectable, inject, signal } from '@angular/core';
import type { RemovedProperty, RootPageData, RootProperties } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { EngineError } from '../../engine/error';
import { plainName } from '../../rules/roots/properties';
import { type RootFile, RootWriter, type Waiting, type Written } from '../../rules/roots/root-writer';
import type { RootSeen, RootWrite } from '../../rules/roots/root-writes';

export function stale(error: unknown): boolean {
  return error instanceof EngineError && error.code === 'externalEditConflict';
}

export type { RootWrite, Waiting, Written };

/**
 * What the open root says about itself (P6): its properties, connections, line and sources, and the changes that wait to be
 * written. The writing itself is part of the root's own save, so that leaving a root never loses what was typed in it.
 */
@Injectable({ providedIn: 'root' })
export class RootPropertiesStore {
  private readonly engine = inject(Engine);
  readonly data = signal<RootProperties | null>(null);
  readonly page = signal<RootPageData | null>(null);
  /** The property whose detail stands on the right, where the connections were. */
  readonly selected = signal<string | null>(null);
  /** Properties shown though they say nothing yet: those just added, and those of a root just made. */
  readonly opened = signal<ReadonlySet<string>>(new Set());
  /** The root just made, whose empty properties show with their help until she goes elsewhere. */
  readonly fresh = signal<string | null>(null);
  /** The number of the last reading or writing: the answer of an older reading is dropped. */
  private turn = 0;
  /** The changes not made because the file says something else now, to be shown beside what it says. */
  readonly held = signal<readonly RootWrite[]>([]);
  private root: string | null = null;
  private writer = this.writerOf(null);

  /** A writer of one root: what it writes is shown only while that root is on the page. */
  private writerOf(rootId: string | null): RootWriter {
    const here = (): boolean => this.root === rootId;
    return new RootWriter({
      asRead: () => this.asRead(),
      data: (data) => here() && this.data.set(data),
      described: (words) => here() && this.page.update((page) => (page ? { ...page, description: words } : page)),
      held: (writes) => this.held.set(writes),
    });
  }

  get pending(): boolean {
    return this.writer.pending;
  }

  /** Another root, or none: nothing of the last one stays. */
  follow(rootId: string | null): void {
    if (rootId === this.root) return;
    this.drop();
    this.root = rootId;
    this.writer = this.writerOf(rootId);
    this.data.set(null);
    this.page.set(null);
    this.selected.set(null);
    this.opened.set(new Set());
  }

  drop(): void {
    this.writer.drop();
  }

  /**
   * Reads what the root says at `revision`; an answer about an older file, another root, or older than what has been asked or
   * written since is let go. Its properties are shown as they arrive: the rest of the page takes longer to gather.
   */
  async load(workId: string, rootId: string, revision: string): Promise<void> {
    const turn = (this.turn += 1);
    const current = (): boolean => this.turn === turn && this.root === rootId;
    const [properties, page] = [this.engine.rootProperties(workId, rootId), this.engine.rootPage(workId, rootId)];
    page.catch(() => undefined);
    const data = await properties;
    if (!current() || data.revision !== revision) return;
    this.data.set(data);
    const gathered = await page;
    if (current()) this.page.set(gathered);
  }

  push(write: RootWrite): void {
    this.writer.push(write);
  }

  open(name: string): void {
    this.opened.update((names) => new Set([...names, plainName(name)]));
  }

  /** What waits, taken out: the same root read again keeps it. */
  take(): Waiting {
    return this.writer.take();
  }

  restore(waiting: Waiting): void {
    this.writer.restore(waiting);
  }

  private asRead(): RootSeen | null {
    const data = this.data();
    return data ? { data, description: this.page()?.description ?? '' } : null;
  }

  /** Writes what waits, by the rule every screen shares (`rules/roots/root-writer.ts`). */
  write(workId: string, rootId: string, base: string): Promise<Written> {
    return this.writer.write(this.file(workId, rootId), base);
  }

  /** What waits and cannot be written is shown beside the question. */
  keepInSight(): void {
    this.writer.keepInSight();
  }

  /** Takes a property out: on a file that moved on, only while that property is as she had it. */
  remove(workId: string, rootId: string, base: string, name: string): Promise<{ removed: RemovedProperty; movedOn: boolean }> {
    return this.writer.remove(this.file(workId, rootId), base, name);
  }

  /** The engine of one root, as the writer asks for it. A write drops the answer of any reading on its way. */
  private file(workId: string, rootId: string): RootFile {
    const written = <T>(run: () => Promise<T>): Promise<T> => {
      this.turn += 1;
      return run();
    };
    return {
      read: async () => {
        const [data, page] = await Promise.all([this.engine.rootProperties(workId, rootId), this.engine.rootPage(workId, rootId)]);
        return { data, description: page.description };
      },
      change: (base, write) => written(() => this.engine.changeRootProperty(workId, rootId, base, write)),
      describe: (base, words) => written(() => this.engine.describeRoot(workId, rootId, base, words)),
      remove: (base, name) => this.engine.removeRootProperty(workId, rootId, base, name),
      stale,
      clash: () => new EngineError('externalEditConflict', null),
    };
  }
}
