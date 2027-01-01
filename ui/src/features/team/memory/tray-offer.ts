import { ChangeDetectionStrategy, Component, computed, effect, inject, input } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { offerText } from '../../../rules/team/tray';
import { ChatStore } from '../../../state/team/chat.store';
import { MemoryStore } from '../../../state/team/memory.store';
import { TrayStore } from '../../../state/team/tray.store';

/**
 * The calm offer the engine makes once at a natural close (a conversation ends, a part is closed), as
 * OfertaPorRevisar.dc.html draws it: one sentence, «Abrir» and «Luego».
 */
@Component({
  selector: 'vv-tray-offer',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './tray-offer.html',
  styleUrl: './tray-offer.css',
})
export class TrayOffer {
  private readonly tray = inject(TrayStore);
  private readonly memory = inject(MemoryStore);
  private readonly chat = inject(ChatStore);
  protected readonly copy = es.trayOffer;
  /** The open work: an offer is for the work that made it. */
  readonly work = input<string | null>(null);
  protected readonly text = computed(() => {
    const offer = this.tray.offer();
    return offer && offer.workId === this.work() && offer.count > 0 ? offerText(offer.count) : null;
  });

  constructor() {
    // The tray is read for the open work as soon as it is open, so what the engine announces is always about it.
    effect(() => this.tray.use(this.work()));
  }

  protected open(): void {
    this.tray.dismissOffer();
    this.memory.showTray();
    this.chat.memoryOpen.set(true);
  }

  protected later(): void {
    this.tray.dismissOffer();
  }
}
