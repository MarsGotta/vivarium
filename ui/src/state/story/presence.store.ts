import { Injectable, inject } from '@angular/core';
import type { PresenceChoice, PresenceScope, ReviewStage } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { EngineWritesStore } from '../writing/engine-writes.store';

/** Who is present in a scene, as the author says it or accepts it from the AI's check. */
@Injectable({ providedIn: 'root' })
export class PresenceStore {
  private readonly engine = inject(Engine);
  private readonly writes = inject(EngineWritesStore);

  /** What she chose in a scene's menu is written in the scene's marker. */
  say(workId: string, place: { readonly branchId: string; readonly scene: number }, member: string, said: boolean | null): Promise<void> {
    return this.engine.setScenePresence(workId, place, member, said);
  }

  check(workId: string, scope: PresenceScope): Promise<ReviewStage> {
    return this.engine.checkPresence(workId, scope);
  }

  /** Stops the check that is running. */
  stop(): Promise<void> {
    return this.engine.stopPresence();
  }

  /** Writes an accepted proposal in its part, over what she typed there. False when it was not made. */
  accept(workId: string, choice: PresenceChoice): Promise<boolean> {
    return this.writes.changeSavedPart(choice.branchId, () => this.engine.acceptPresence(workId, choice));
  }

  dismiss(workId: string, choice: PresenceChoice): Promise<void> {
    return this.engine.dismissPresence(workId, choice);
  }
}
