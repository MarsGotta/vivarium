// The line of a text that is locked: approved, scheduled or published text changes only when the author asks. The Mac and the
// phone say the same sentence.
import type { NodeStatus } from '../../engine/bindings';
import { agree, es, fill } from '../../copy/es';
import { lowerFirst } from '../phrases';

/** «El texto publicado está protegido.», or nothing for a draft. The sentence speaks of the text, masculine whatever the part is. */
export function protectedLine(status: NodeStatus | null | undefined): string | null {
  if (!status || status === 'draft' || status === 'empty') return null;
  const word = status === 'published' ? es.status.published : status === 'approved' ? es.state.approved : es.state.scheduled;
  return fill(es.lock.protected, { state: lowerFirst(agree(word, 'masculine')) });
}
