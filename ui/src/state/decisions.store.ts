import { Injectable, inject, signal } from '@angular/core';
import type { RetiredFinding } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { WorkStore } from './work.store';

/** What Comprobar finds in the open part: sentences that still tell a version the author replaced. */
@Injectable({ providedIn: 'root' })
export class RetiredStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  readonly findings = signal<readonly RetiredFinding[]>([]);

  /** Reads the saved part again. */
  async load(): Promise<void> {
    const work = this.work.work();
    const branch = this.work.current();
    if (!work || !branch) {
      this.findings.set([]);
      return;
    }
    try {
      const found = await this.engine.branchRetired(work.id, branch.id);
      if (this.work.current()?.id === branch.id) this.findings.set(found);
    } catch {
      this.findings.set([]);
    }
  }

  clear(): void {
    this.findings.set([]);
  }

  /** «Ver la decisión»: the decision's own page, with where its old version is still told. */
  open(finding: RetiredFinding): void {
    void this.work.enterRoots(() => this.work.roots.open(finding.decisionId));
  }
}
