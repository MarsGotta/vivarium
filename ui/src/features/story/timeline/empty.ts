import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiEmptyState, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import { Wait } from '../../../shared/wait';

/** What the view says when it has nothing to draw: loading, a failure, or no events to place. */
@Component({
  selector: 'vv-timeline-empty',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState, KiIcon, Wait],
  templateUrl: './empty.html',
  styleUrl: './empty.css',
})
export class TimelineEmpty {
  readonly kind = input.required<string>();
  readonly retry = output<void>();
  protected readonly copy = es.timeline;
  protected readonly detail = computed(() => this.kind() === 'unsupported' ? this.copy.unsupported : this.copy.emptyDetail);
  protected readonly composed = computed(() => this.kind() === 'unsupported' || this.kind() === 'nothing');
}
