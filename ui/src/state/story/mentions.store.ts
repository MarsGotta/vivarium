import { Injectable, inject } from '@angular/core';
import type { MentionMark } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** What the author says of the names found in her text. */
@Injectable({ providedIn: 'root' })
export class MentionsStore {
  private readonly engine = inject(Engine);

  /** This one is not a mention: it is not underlined again. */
  dismiss(workId: string, branchId: string, revision: string, mark: MentionMark): Promise<void> {
    return this.engine.dismissMention(workId, branchId, revision, mark);
  }
}
