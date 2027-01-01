import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { entryText } from '../../../rules/team/tray';
import { MemoryStore } from '../../../state/team/memory.store';
import { TrayStore } from '../../../state/team/tray.store';

/** «Por revisar», as MemoriaEquipo.dc.html draws it: what the team proposed and waits for the author, and the way in. */
@Component({
  selector: 'vv-memory-tray-entry',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    <section [attr.aria-label]="copy.entry">
      <div class="piece">
        <div class="about">
          <span class="name">{{ copy.entry }}</span>
          <span class="vv-meta">{{ entry() }}</span>
        </div>
        @if (tray.count() || !quietWhenEmpty()) {
        <ki-button id="memory-tray-open" variant="quaternary" size="xs" [attr.aria-label]="copy.openLabel" (click)="memory.showTray()">{{ copy.open }}</ki-button>
        }
      </div>
    </section>
  `,
  styleUrl: './memory-section.css',
})
export class MemoryTrayEntry {
  /** In Ajustes there is no way in to an empty tray: «Abrir» only shows when something waits. */
  readonly quietWhenEmpty = input(false);
  protected readonly tray = inject(TrayStore);
  protected readonly memory = inject(MemoryStore);
  protected readonly copy = es.tray;
  protected readonly entry = computed(() => (this.tray.count() ? entryText(this.tray.count()) : this.copy.empty));
}
