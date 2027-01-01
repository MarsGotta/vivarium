import { Injectable, inject } from '@angular/core';
import { Engine } from '../../engine/engine.service';
import type { Remedy } from '../../rules/story/health-offers';
import { outsideTarget } from '../../rules/writing/outside-files';
import { DictationStore } from '../language/dictation.store';
import { OutsideStore } from '../writing/outside.store';
import { HealthStore } from './health.store';

/** Puts a finding of Salud right, for the status bar's popover and for Ajustes alike. */
@Injectable({ providedIn: 'root' })
export class HealthRemedies {
  private readonly engine = inject(Engine);
  private readonly outside = inject(OutsideStore);
  private readonly dictation = inject(DictationStore);
  private readonly health = inject(HealthStore);

  /** False when it could not be done. */
  async run(workId: string, remedy: Remedy): Promise<boolean> {
    try {
      return await this.apply(workId, remedy) !== false;
    } catch {
      return false;
    }
  }

  private async apply(workId: string, remedy: Remedy): Promise<unknown> {
    switch (remedy.kind) {
      case 'recover': return this.health.recoverFile(workId, remedy.path);
      case 'rebuild': return this.health.rebuildIndex(workId);
      case 'keepRoot': return this.health.resolveAlias(workId, remedy.alias, remedy.rootId);
      case 'keepAlias': return this.health.keepAlias(workId, remedy.alias);
      case 'dropAlias': return this.health.dropAlias(workId, remedy.alias);
      case 'takeBack': return this.outside.takeBack(workId, { id: remedy.id, place: remedy.place, change: 'unreadable' });
      case 'reveal': return this.engine.revealInFinder(outsideTarget(remedy, workId));
      case 'download': return this.dictation.download();
    }
  }
}
