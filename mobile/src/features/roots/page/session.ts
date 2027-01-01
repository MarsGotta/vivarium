// The root on the page and what she changes of it (P6). Every change is written through the shared writer
// (`ui/src/rules/roots/root-writer.ts`), as on the Mac: one the file refuses because it moved on waits, is shown, and nothing is lost.
import type { PropertyValueView, PropertyView, RootPageData, RootProperties } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { plainName } from '@ui/rules/roots/properties';
import { movedValue } from '@ui/rules/roots/root-page';
import { RootWriter } from '@ui/rules/roots/root-writer';
import type { RootWrite } from '@ui/rules/roots/root-writes';

import { done, Moved, readPage, readProperties, rootFile, type PagesSpace } from './bridge';
import { takeFresh } from './fresh';

export interface Toast {
  readonly text: string;
  readonly undo?: () => void;
}

export interface Snapshot {
  readonly data: RootProperties;
  readonly page: RootPageData;
  /** The properties she added and has not written in yet: they stay in sight. */
  readonly opened: ReadonlySet<string>;
  /** Made a moment ago, on this device (`fresh.ts`). */
  readonly fresh: boolean;
  readonly held: readonly RootWrite[];
  readonly issue: 'conflict' | 'save' | null;
  readonly toast: Toast | null;
}

class Clash extends Error {}

const issueOf = (error: unknown): 'conflict' | 'save' => (error instanceof Clash || error instanceof Moved ? 'conflict' : 'save');

export class RootSession {
  private state: Snapshot;
  private readonly listeners = new Set<() => void>();
  private readonly writer: RootWriter;
  /** Writes go one after another. */
  private chain: Promise<unknown> = Promise.resolve();

  constructor(private readonly space: PagesSpace, readonly work: string, readonly root: string) {
    this.state = { ...this.fromFile(), opened: new Set(), fresh: takeFresh(work, root), held: [], issue: null, toast: null };
    this.writer = new RootWriter({
      asRead: () => ({ data: this.state.data, description: this.state.page.description }),
      data: (data) => this.set({ data }),
      described: (description) => this.set({ page: { ...this.state.page, description } }),
      held: (held) => this.set({ held }),
    });
  }

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  readonly snapshot = (): Snapshot => this.state;

  private set(next: Partial<Snapshot>): void {
    this.state = { ...this.state, ...next };
    for (const listener of this.listeners) listener();
  }

  private fromFile(): Pick<Snapshot, 'data' | 'page'> {
    return { data: readProperties(this.space, this.work, this.root), page: readPage(this.space, this.work, this.root) };
  }

  /** The space was read again: what the file says now, unless changes of hers wait to be written. */
  refresh(): void {
    if (this.writer.pending) return;
    try {
      this.set(this.fromFile());
    } catch {
      // The root is gone or unreadable: what is on the page stays.
    }
  }

  private has(name: string): boolean {
    return this.state.data.properties.some((one) => plainName(one.name) === plainName(name));
  }

  private queue(run: () => Promise<boolean>): Promise<boolean> {
    const next = this.chain.then(run);
    this.chain = next;
    return next;
  }

  private write(): Promise<boolean> {
    return this.queue(async () => {
      try {
        const { movedOn } = await this.writer.write(rootFile(this.space, this.work, this.root, () => new Clash()), this.state.data.revision);
        if (movedOn) this.set(this.fromFile());
        else this.set({ page: readPage(this.space, this.work, this.root) });
        this.set({ issue: null });
        return true;
      } catch (error) {
        this.writer.keepInSight();
        const issue = issueOf(error);
        this.set({ issue, ...(issue === 'conflict' ? this.fromFile() : {}) });
        return false;
      }
    });
  }

  change(write: RootWrite): Promise<boolean> {
    this.writer.push(write);
    return this.write();
  }

  /** Writes a value; a property the root does not have yet is added first. */
  put(property: PropertyView, value: PropertyValueView): Promise<boolean> {
    if (!this.has(property.name)) {
      this.open(property.name);
      this.writer.push({ kind: 'add', name: property.name, holds: property.holds });
    }
    return this.change({ kind: 'put', name: property.name, value });
  }

  open(name: string): void {
    this.set({ opened: new Set([...this.state.opened, plainName(name)]) });
  }

  add(name: string, holds: string): Promise<boolean> {
    this.open(name);
    return this.change({ kind: 'add', name, holds });
  }

  /** Moves a value to another branch; one already said from there gives way. */
  moveValue(property: PropertyView, index: number, since: string | null): Promise<boolean> {
    for (const write of movedValue(property, index, since)) this.writer.push(write);
    return this.write();
  }

  /** «Descartar mis cambios y recargar». */
  discard(): void {
    this.writer.drop();
    this.set({ ...this.fromFile(), issue: null });
  }

  remove(name: string, shortName: string): Promise<boolean> {
    return this.queue(async () => {
      try {
        const file = rootFile(this.space, this.work, this.root, () => new Clash());
        const { removed, movedOn } = await this.writer.remove(file, this.state.data.revision, name);
        this.set({ data: removed.properties, issue: null, ...(movedOn ? this.fromFile() : {}) });
        this.tell(fill(es.rootPage.properties.removed, { property: name, name: shortName }), () => this.takeBack(removed.undo));
        return true;
      } catch (error) {
        this.set({ issue: issueOf(error) });
        return false;
      }
    });
  }

  /** A change on another root's file, made on that file as it is now. */
  private elsewhere(file: string, write: Exclude<RootWrite, { kind: 'describe' }>): void {
    done(this.space.changeRootProperty(this.work, file, readProperties(this.space, this.work, file).revision, JSON.stringify(write)));
  }

  /** Runs one write outside the queue of values: what fails is said, and the page reads the file again. */
  private act(run: () => void): boolean {
    if (this.writer.pending) return false;
    try {
      run();
      this.set({ ...this.fromFile(), issue: null });
      return true;
    } catch (error) {
      this.set({ issue: issueOf(error) });
      return false;
    }
  }

  disconnect(file: string, withRoot: string): void {
    this.changeIn(file, { kind: 'disconnect', with: withRoot });
  }

  /** A change to a connection, on whichever of the two files writes it. */
  changeIn(file: string, write: Exclude<RootWrite, { kind: 'describe' }>): void {
    if (file === this.root) void this.change(write);
    else this.act(() => this.elsewhere(file, write));
  }

  /** «Crear su raíz»: the connection becomes a relationship that keeps its label and since when. The new root's id, or none. */
  makeRoot(file: string, withRoot: string): string | null {
    let made: string | null = null;
    this.act(() => {
      const revision = readProperties(this.space, this.work, file).revision;
      made = done<{ view: { summary: { id: string } } }>(this.space.createConnectionRoot(this.work, file, revision, withRoot)).view.summary.id;
    });
    return made;
  }

  addAlias(alias: string): boolean {
    return this.act(() => done(this.space.addRootAlias(this.work, this.root, alias)));
  }

  removeAlias(alias: string): boolean {
    return this.act(() => done(this.space.removeRootAlias(this.work, this.root, alias)));
  }

  rename(base: string, name: string): boolean {
    return this.act(() => done(this.space.renameRoot(this.work, this.root, base, name)));
  }

  changeTemplate(id: string, said: string): boolean {
    const changed = this.act(() => done(this.space.changeRootTemplate(this.work, this.root, id)));
    if (changed) this.tell(said, () => this.undoTemplates());
    return changed;
  }

  /** It goes into the template, unseen in the roots there are, and can be taken back. */
  addForAll(template: { readonly id: string; readonly title: string }, name: string, holds: string): boolean {
    const added = this.act(() => done(this.space.addTemplateProperty(this.work, template.id, JSON.stringify({ name, holds, shownAtCreation: false }))));
    if (added) this.tell(fill(es.templates.addedForAll, { name, template: template.title }), () => this.undoTemplates());
    return added;
  }

  private undoTemplates(): void {
    this.dismiss();
    this.act(() => done(this.space.undoTemplateChange(this.work)));
  }

  private takeBack(undo: string): void {
    try {
      done(this.space.undoRootRemoval(this.work, undo));
      this.set({ ...this.fromFile(), toast: null, issue: null });
    } catch {
      this.set({ toast: null, issue: 'save' });
    }
  }

  tell(text: string, undo?: () => void): void {
    this.set({ toast: { text, undo } });
  }

  dismiss(): void {
    this.set({ toast: null });
  }
}
