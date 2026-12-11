import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';

/** The four steps of bringing in a folder, with the one the author is at. */
@Component({
  selector: 'vv-bring-in-steps',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './steps.html',
  styleUrl: './steps.css',
})
export class BringInSteps {
  readonly current = input.required<number>();
  readonly column = input(false);
  protected readonly copy = es.bringIn;
}
