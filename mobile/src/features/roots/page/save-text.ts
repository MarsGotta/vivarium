// Writing the free text of a root by the engine's own save. A file that moved on only in its header takes her words over it as
// it is; one whose text moved on takes nothing, and her words stay held until she says.
import type { RootView } from '@engine/bindings';

import { dropText, heldText, type TextPlace } from '../../../space/held-root-text';
import { outcomeOf } from '../../../space/reviewed';
import { type PagesSpace } from './bridge';

/** `held`, the text of the file is another one: hers waits. `failed`, it could not be written and waits too. */
export type TextSaved = 'saved' | 'held' | 'failed';

export function saveHeldText(space: PagesSpace, place: TextPlace): TextSaved {
  const held = heldText(place);
  if (!held) return 'saved';
  try {
    const now = JSON.parse(space.root(place.work, place.root)) as RootView;
    if (now.revision !== held.revision && JSON.stringify(now.blocks) !== JSON.stringify(held.base)) return 'held';
    const answer = space.saveRootText(place.work, place.root, now.revision, JSON.stringify(held.edits));
    const outcome = outcomeOf(answer);
    if (outcome.kind !== 'done') return outcome.kind === 'stale' ? 'held' : 'failed';
    dropText(place);
    return 'saved';
  } catch {
    return 'failed';
  }
}
