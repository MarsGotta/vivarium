import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { es } from '../../../copy/es';
import { MetricsStore } from '../../../state/story/metrics.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { Segments, type Segment } from '../../../shared/segments';

/** «La historia» and «La escritura», the two tabs of Métricas. */
@Component({
  selector: 'vv-metrics-tabs',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Segments],
  template: `
    <vv-segments [segments]="tabs()" [value]="shown()" [label]="copy.tabs" (chosen)="store.look($event)" />
  `,
  styles: `:host { display: block; width: 254px; flex: none; }`,
})
export class MetricsTabs {
  protected readonly store = inject(MetricsStore);
  protected readonly copy = es.board;
  private readonly narrative = inject(OpenWorkStore).narrative;
  protected readonly shown = computed((): 'roots' | 'craft' => (this.store.view() === 'craft' ? 'craft' : 'roots'));
  protected readonly tabs = computed((): readonly Segment<'roots' | 'craft'>[] => [
    { value: 'roots', label: this.narrative() ? this.copy.story : this.copy.comesOut },
    { value: 'craft', label: this.copy.writing },
  ]);
}
