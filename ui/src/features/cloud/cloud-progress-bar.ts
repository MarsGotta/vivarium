import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { KiProgress } from '@kimen/angular';
import type { CloudProgress } from '../../engine/bindings';

/** How far an upload or a download has come; moving with no end while nobody can say. */
@Component({
  selector: 'vv-cloud-progress-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiProgress],
  template: '<ki-progress size="sm" [value]="done()" [max]="all()" [label]="label()" />',
  styles: ':host { display: block; }',
})
export class CloudProgressBar {
  readonly progress = input<CloudProgress | null>(null);
  readonly label = input.required<string>();
  protected readonly done = computed(() => this.progress()?.done);
  protected readonly all = computed(() => this.progress()?.total || 1);
}
