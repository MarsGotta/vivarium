import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { Waits } from '../../shared/waits';

/** The open document's names, and what can be done with all of it. */
@Component({
  selector: 'vv-canon-head',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, Waits],
  templateUrl: './head.html',
  styleUrl: './head.css',
})
export class CanonHead {
  readonly header = input('');
  readonly heading = input('');
  readonly kind = input<string | null>(null);
  readonly thing = input(false);
  readonly noAi = input<string | null>(null);
  readonly aiTag = input('');
  readonly attributing = input(false);
  readonly versionsOpen = input(false);
  readonly versions = output<void>();
  readonly attribute = output<void>();
  readonly openPage = output<void>();
  readonly keepAgain = output<void>();
  protected readonly copy = es.canon;
  protected readonly material = es.material;
  /** Only words someone says are asked to the AI. */
  /** Whether some line has nobody said to speak it. */
  readonly unattributed = input(true);
  protected readonly attributable = computed(() => this.unattributed() && ['interview', 'transcript', null].includes(this.kind()));
}
