import { Injectable, inject, signal } from '@angular/core';
import type { RetiredFinding } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { WorkStore } from '../writing/work.store';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** What Revisar finds in the open part: sentences that still tell a version the author replaced. */
@Injectable({ providedIn: 'root' })
export class RetiredStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  readonly findings = signal<readonly RetiredFinding[]>([]);

  /** Reads the saved part again. */
  async load(): Promise<void> {
    const work = this.openWork.work();
    const branch = this.session.current();
    if (!work || !branch) {
      this.findings.set([]);
      return;
    }
    try {
      const found = await this.engine.branchRetired(work.id, branch.id);
      if (this.session.current()?.id === branch.id) this.findings.set(found);
    } catch {
      this.findings.set([]);
    }
  }

  clear(): void {
    this.findings.set([]);
  }

  /** «Ver la decisión»: its entry in the Cuaderno, with where its old version is still told. */
  open(finding: RetiredFinding): void {
    void this.work.openNotebook(finding.decisionId, 'decision');
  }
}
