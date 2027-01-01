import { Injectable, inject } from '@angular/core';
import type { AsideChange, DiscoveryChange, DiscoveryReceipt } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** Who learns what and when, as the author writes it, and how she last looked at it. */
@Injectable({ providedIn: 'root' })
export class DiscoveriesStore {
  private readonly engine = inject(Engine);

  change(workId: string, secretId: string, change: DiscoveryChange): Promise<DiscoveryReceipt> {
    return this.engine.changeDiscovery(workId, secretId, change);
  }

  /** «Deshacer» of a change, by the receipt it gave. */
  takeBack(workId: string, undo: string): Promise<void> {
    return this.engine.undoAddition(workId, undo);
  }

  setAside(workId: string, change: AsideChange): Promise<void> {
    return this.engine.setMetricsAside(workId, change);
  }

  /** Whether she looks at them as a route: the work remembers it. */
  rememberRoute(workId: string, route: boolean): Promise<void> {
    return this.engine.rememberRoute(workId, route);
  }
}
