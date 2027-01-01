import { Injectable, inject } from '@angular/core';
import type { Timeline } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** The order of the story's events, as the author arranges it on the chronology. */
@Injectable({ providedIn: 'root' })
export class TimelineStore {
  private readonly engine = inject(Engine);

  /** Puts an event before another, or last, over the revision of its file that is drawn. */
  arrange(workId: string, event: { readonly id: string; readonly revision: string }, before: string | null): Promise<Timeline> {
    return this.engine.arrangeEvent(workId, event.id, event.revision, before);
  }
}
