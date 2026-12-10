import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { fixLabel, normLine } from '../../rules/norm';
import { NormStore } from '../../state/norm.store';

/**
 * The check panel as Comprobar.dc.html draws it: the "Sin IA" step with its norm line and the fix
 * button. Only what this change makes work is shown; the spelling line, the roots card, the
 * "Consistencia" and "Corrección" steps and the panel's end come with later changes.
 */
@Component({
  selector: 'vv-check-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton],
  templateUrl: './check-panel.html',
  styleUrl: './check-panel.css',
})
export class CheckPanel {
  protected readonly copy = es.norm;
  protected readonly norm = inject(NormStore);

  protected readonly count = this.norm.count;
  protected readonly line = computed(() => (this.norm.stale() ? es.norm.stale : normLine(this.norm.slips())));
  protected readonly fixText = computed(() => fixLabel(this.count()));

  protected fix(): void {
    void this.norm.fix();
  }

  protected close(): void {
    this.norm.close();
  }
}
