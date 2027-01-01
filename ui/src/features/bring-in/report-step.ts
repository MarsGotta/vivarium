import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiStatus } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { Waits } from '../../shared/waits';

/** The final report: what was made, what stayed as drafts and what needs the author's hand. */
@Component({
  selector: 'vv-report-step',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiStatus, Waits],
  templateUrl: './report-step.html',
  styleUrl: './report-step.css',
})
export class ReportStep {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
  protected readonly title = computed(() => fill(this.copy.reportTitle, { title: this.store.view()?.title ?? '' }));
  protected readonly figures = computed(() => {
    const report = this.store.view()?.report;
    const numbers = [report?.roots ?? 0, report?.branches ?? 0, report?.drafts ?? 0, report?.byHand.length ?? 0];
    return this.copy.reportLabels.map((label, at) => ({ label, value: numbers[at] ?? 0 }));
  });
}
