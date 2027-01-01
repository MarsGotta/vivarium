import { DestroyRef, Injectable, inject, resource, signal } from '@angular/core';
import type { RootCatalogue, RootContext, RootSummary } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { listenTo } from '../../rules/listen-to';
import { revisedRows, rowPut } from '../../rules/roots/roots';

/** The list of the roots of the open work: its types, its groups and its roots, and what is known of them without opening one. */
@Injectable({ providedIn: 'root' })
export class RootCatalogueStore {
  private readonly engine = inject(Engine);
  private readonly work = signal<string | null>(null);
  /** The work whose roots these are; none while no work is open. */
  readonly workId = this.work.asReadonly();
  readonly catalogue = resource({
    params: () => this.work() ?? undefined,
    loader: ({ params }) => this.engine.listRoots(params),
  });

  // The engine says what is written in the roots to every window, whoever wrote it: the list keeps itself up to date.
  constructor() {
    const destroyed = inject(DestroyRef);
    void listenTo(destroyed, this.engine.onRootsRevised, (work, revised) => {
      if (work === this.work()) this.revise(revised);
    });
    void listenTo(destroyed, this.engine.onRootsRelisted, (work) => {
      if (work === this.work()) this.catalogue.reload();
    });
  }

  setWork(id: string | null): void {
    this.work.set(id);
  }

  /** The row of a root as the list has it now. */
  row(id: string): RootSummary | undefined {
    return this.catalogue.hasValue() ? this.catalogue.value().roots.find((root) => root.id === id) : undefined;
  }

  /** How a root goes to the team, as its file says. */
  contextOf(id: string): RootContext {
    return this.row(id)?.context ?? 'detected';
  }

  async createGroup(type: string, name: string): Promise<void> {
    const workId = this.work();
    if (!workId) throw new Error('No open work');
    await this.engine.createRootGroup(workId, type, name);
  }

  /** A root as its file says now takes its place in the list, without reading the list again. */
  put(root: RootSummary, oldId = root.id): void {
    if (!this.catalogue.hasValue()) return;
    const catalogue = this.catalogue.value();
    this.keep({ ...catalogue, roots: rowPut(catalogue.roots, root, oldId) });
  }

  private revise(revised: readonly (readonly [string, string])[]): void {
    if (!this.catalogue.hasValue()) return;
    const catalogue = this.catalogue.value();
    const roots = revisedRows(catalogue.roots, revised);
    if (roots) this.keep({ ...catalogue, roots });
  }

  private keep(catalogue: RootCatalogue): void {
    const reading = this.catalogue.isLoading();
    this.catalogue.set(catalogue);
    // To set the list stops a reading on its way, which was bringing what else changed.
    if (reading) this.catalogue.reload();
  }
}
