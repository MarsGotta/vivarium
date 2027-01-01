// Plain TypeScript, no framework: how the outputs of a part are worded.
import { agree, es, fill } from '../../copy/es';
import type { OutputsReceipt } from '../../engine/bindings';
import { lowerFirst, type NamedBranch, savedLine } from '../phrases';

export type OutputsResult = OutputsReceipt | 'cancelled' | 'outside' | 'inside' | 'failed';

/** What is said after the author asked for the files: both are saved, what could not be and may be tried again, or a line. */
export interface OutputsOutcome {
  readonly kind: 'saved' | 'failed' | 'line';
  readonly text: string;
}

export function outputsOutcome(branch: NamedBranch, result: OutputsResult): OutputsOutcome {
  const copy = es.outputs;
  if (result === 'failed') return { kind: 'failed', text: copy.failedBoth };
  if (result === 'inside') return { kind: 'line', text: copy.inside };
  if (result === 'cancelled') return { kind: 'line', text: copy.cancelled };
  if (result === 'outside') {
    const text = fill(copy.outside, { article: lowerFirst(agree(es.outside.article, branch.level.gender)), noun: branch.level.noun });
    return { kind: 'line', text };
  }
  const [first] = result.failed;
  if (first === undefined) return { kind: 'saved', text: savedLine(copy.done, result.picturesLeft) };
  const one = first === 'html' ? copy.failedHtml : copy.failedPdf;
  return { kind: 'failed', text: result.failed.length > 1 ? copy.failedBoth : one };
}
