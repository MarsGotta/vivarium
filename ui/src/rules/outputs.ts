// Plain TypeScript, no framework: how the outputs of a part are worded.
import { agree, es, fill } from '../copy/es';
import type { BranchView, OutputsReceipt } from '../engine/bindings';
import { folderName } from './library';
import { lowerFirst } from './phrases';

export type OutputsResult = OutputsReceipt | 'cancelled' | 'outside' | 'inside' | 'failed';

/** What the notice says after the author asked for the files. */
export function outputsNotice(branch: BranchView, result: OutputsResult): string {
  const copy = es.outputs;
  if (result === 'failed') return copy.failed;
  if (result === 'inside') return copy.inside;
  if (result === 'cancelled') return copy.cancelled;
  if (result === 'outside') {
    return fill(copy.outside, { article: lowerFirst(agree(es.outside.article, branch.level.gender)), noun: branch.level.noun });
  }
  return fill(copy.done, { files: result.files.join(' y '), folder: folderName(result.folder ?? '') });
}
