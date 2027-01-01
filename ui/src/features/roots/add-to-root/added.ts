import type { AdditionOutcome } from '../../../engine/bindings';

/** What was kept in a root, and whether she wants to see it there. */
export interface Added {
  readonly outcome: AdditionOutcome & { kind: 'added' };
  readonly open: boolean;
}
