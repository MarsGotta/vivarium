import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { es } from '../../copy/es';
import { MetricsStore } from '../../state/metrics.store';
import { WorkStore } from '../../state/work.store';

/** «La historia» and «La escritura», the two tabs of Métricas. */
@Component({
  selector: 'vv-metrics-tabs',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="vv-seg" role="tablist" [attr.aria-label]="copy.tabs">
      <button type="button" role="tab" [attr.aria-selected]="store.view() === 'roots'" (click)="store.view.set('roots')">{{ narrative() ? copy.story : copy.comesOut }}</button>
      <button type="button" role="tab" [attr.aria-selected]="store.view() === 'craft'" (click)="store.view.set('craft')">{{ copy.writing }}</button>
    </div>
  `,
  styles: `:host { display: block; width: 250px; flex: none; }`,
})
export class MetricsTabs {
  protected readonly store = inject(MetricsStore);
  protected readonly copy = es.board;
  protected readonly narrative = inject(WorkStore).narrative;
}
