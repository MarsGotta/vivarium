import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { TrayDecision, TrayItem } from '../../../engine/bindings';
import type { HeldForm } from '../../../state/library/held-forms';
import { TrayStore } from '../../../state/team/tray.store';
import { Waits } from '../../../shared/waits';

/** The author's choices on one proposal: accept, edit and accept, reject; a stale one can only be discarded. */
@Component({
  selector: 'vv-tray-actions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  templateUrl: './tray-actions.html',
  styleUrl: './tray-card.css',
})
export class TrayActions {
  protected readonly tray = inject(TrayStore);
  protected readonly copy = es.tray;
  readonly item = input.required<TrayItem>();
  /** Her words for the proposal, while she edits it. */
  readonly editing = input.required<HeldForm<string | null>>();

  protected async decide(decision: TrayDecision): Promise<void> {
    if (await this.tray.decide(this.item().id, decision)) this.editing().drop();
  }
}
