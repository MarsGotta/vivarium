import { Injectable, inject } from '@angular/core';
import type { CloseDecision, ReviewStage } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/**
 * The runs that propose changes and what the author decides of them: the close of a part's cycle and the places that still tell
 * what a decision replaced. Every change of a text goes through the engine, one decision at a time.
 */
@Injectable({ providedIn: 'root' })
export class CloseStore {
  private readonly engine = inject(Engine);

  run(workId: string, branchId: string): Promise<ReviewStage> {
    return this.engine.runCycleClose(workId, branchId);
  }

  decide(workId: string, branchId: string, id: string, choice: CloseDecision): Promise<void> {
    return this.engine.decideCycleClose(workId, branchId, id, choice);
  }

  /** «Deshacer» of an accepted change of the close. */
  undo(workId: string, branchId: string, id: string): Promise<void> {
    return this.engine.undoProposal(workId, { kind: 'close', branchId }, id);
  }

  finish(workId: string, branchId: string): Promise<void> {
    return this.engine.finishCycleClose(workId, branchId);
  }

  propagate(workId: string, decisionId: string): Promise<ReviewStage> {
    return this.engine.runPropagation(workId, decisionId);
  }

  decidePropagation(workId: string, decisionId: string, id: string, choice: CloseDecision): Promise<void> {
    return this.engine.decidePropagation(workId, decisionId, id, choice);
  }

  /** «Parar»: the run that is going ends. */
  stop(): Promise<void> {
    return this.engine.stopClose();
  }
}
