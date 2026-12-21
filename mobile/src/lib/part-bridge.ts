// The bridge's save outcome as the screen's own union: one place knows the generated shape.
import { SaveOutcome, SaveOutcome_Tags } from 'vivarium-bridge';

import type { Saved } from '../model/saver';

export function savedFrom(outcome: SaveOutcome): Saved {
  switch (outcome.tag) {
    case SaveOutcome_Tags.Saved:
      return { result: 'saved', ...outcome.inner };
    case SaveOutcome_Tags.Conflict:
      return { result: 'conflict' };
    case SaveOutcome_Tags.Locked:
      return { result: 'locked' };
    case SaveOutcome_Tags.Failed:
      return { result: 'failed', detail: outcome.inner.detail };
  }
}
