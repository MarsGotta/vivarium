import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { discoveries as copy } from '../../../copy/discoveries';
import type { Row } from '../../../rules/story/discoveries';

/** What one row of «Momentos» says. */
@Component({
  selector: 'vv-discovery-row',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './row.html',
  styleUrl: './moments.css',
  host: { style: 'display: contents' },
})
export class DiscoveryRow {
  readonly row = input.required<Row>();
  readonly unsaved = input(false);
  protected readonly copy = copy;
}
