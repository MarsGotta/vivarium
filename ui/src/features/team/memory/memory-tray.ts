import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { TrayStore } from '../../../state/team/tray.store';
import { TrayCard } from './tray-card';
import { Wait } from '../../../shared/wait';

/**
 * The review tray «Por revisar», as PorRevisar.dc.html draws it: what the team proposed for her memory, her
 * documents and her skills. Nothing changes until she accepts; a proposal whose entry changed since can only be
 * discarded.
 */
@Component({
  selector: 'vv-memory-tray',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, TrayCard, Wait],
  templateUrl: './memory-tray.html',
  styleUrl: './memory-tray.css',
})
export class MemoryTray {
  protected readonly tray = inject(TrayStore);
  protected readonly copy = es.tray;

  constructor() {
    // A file of her folder may have changed while the tray was closed: what is stale is told when she opens it.
    void this.tray.refresh();
  }
}
