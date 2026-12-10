import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiBadge, KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { fixLabel, normLine } from '../../rules/norm';
import { NormStore } from '../../state/norm.store';
import { WorkStore } from '../../state/work.store';

/**
 * The check panel as Comprobar.dc.html draws it: the "Sin IA" step with its norm line and the fix
 * button, and at its end the counts, the "Nada bloquea" message, and the "Marcar como publicada…"
 * button. Only what this change makes work is shown; the spelling line, the roots card, the
 * "Consistencia" and "Corrección" steps come with later changes.
 */
@Component({
  selector: 'vv-check-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiIcon, KiIconButton],
  templateUrl: './check-panel.html',
  styleUrl: './check-panel.css',
})
export class CheckPanel {
  protected readonly copy = es.norm;
  protected readonly norm = inject(NormStore);
  private readonly store = inject(WorkStore);

  readonly publish = output<void>();

  protected readonly count = this.norm.count;
  protected readonly line = computed(() => (this.norm.stale() ? es.norm.stale : normLine(this.norm.slips())));
  protected readonly fixText = computed(() => fixLabel(this.count()));

  protected readonly countLine = computed(() => fill(this.copy.count, { n: String(this.count()) }));
  protected readonly publishable = computed(() => this.store.current()?.publishable === true);

  protected fix(): void {
    void this.norm.fix();
  }

  protected close(): void {
    this.norm.close();
  }

  protected markPublished(): void {
    this.publish.emit();
  }
}
