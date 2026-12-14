import { ChangeDetectionStrategy, Component, computed, effect, inject, untracked } from '@angular/core';
import { KiButton, KiProgress } from '@kimen/angular';
import { es } from '../../copy/es';
import { ChatStore } from '../../state/chat.store';
import { TrayStore } from '../../state/tray.store';
import { MemoryTrayEntry } from './memory-tray-entry';

/** The two things the panel offers beside the pieces, as MemoriaEquipo.dc.html and OfertaPorRevisar.dc.html draw them. */
@Component({
  selector: 'vv-memory-team',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiProgress, MemoryTrayEntry],
  templateUrl: './memory-team.html',
  styleUrl: './memory-section.css',
})
export class MemoryTeam {
  protected readonly tray = inject(TrayStore);
  private readonly chat = inject(ChatStore);
  protected readonly team = es.team;
  protected readonly waiting = computed(() => this.tray.count() > 0);

  constructor() {
    // The conversation that prepares the team ends: what it proposed is in the tray.
    effect(() => {
      const answering = this.chat.running() || this.chat.busy();
      if (untracked(this.tray.preparation) === 'running' && !answering) {
        this.tray.preparation.set('done');
        void this.tray.refresh();
      }
    });
  }

  protected async prepare(): Promise<void> {
    this.tray.preparation.set('running');
    if (!await this.chat.prepareTeam()) this.tray.preparation.set('idle');
  }
}
