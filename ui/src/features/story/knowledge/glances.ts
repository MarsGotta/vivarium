import { ChangeDetectionStrategy, Component, inject, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { discoveries as copy } from '../../../copy/discoveries';
import { fill } from '../../../copy/es';
import type { Glance } from '../../../rules/story/discoveries';
import { firmWord } from '../../../rules/phrases';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import type { Act } from './selection';

/** «Para mirar»: what does not add up, only while it happens. */
@Component({
  selector: 'vv-discovery-glances',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './glances.html',
  styleUrl: './moments.css',
})
export class DiscoveryGlances {
  readonly glances = input.required<readonly Glance[]>();
  /** The one the panel is open on. */
  readonly chosen = input<string | null>(null);
  readonly look = output<Act>();
  protected readonly copy = copy;
  private readonly openWork = inject(OpenWorkStore);

  /** «publicada», or «aprobada» where the part is firm without having gone out, as its level says it. */
  protected mark(glance: Glance): string {
    return firmWord(this.openWork.work()?.nodes.find((node) => node.id === glance.partId));
  }

  protected goTo(glance: Glance): string {
    return fill(copy.goTo, { part: glance.part });
  }
}
