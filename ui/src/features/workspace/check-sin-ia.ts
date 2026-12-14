import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiBadge, KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { fixLabel, normLine } from '../../rules/norm';
import { NormStore } from '../../state/norm.store';
import { SpellingStore } from '../../state/spelling.store';
import { UnknownNamesStore } from '../../state/unknown-names.store';
import { RetiredCards } from './retired-cards';
import { StoryWarningCards } from './story-warning-cards';
import { StoryWarnings } from '../story';
import { UnknownNameCards } from './unknown-name-cards';

/** The check's first phase, «1 · Sin IA»: spelling, the norm with its fixes and the names that look like roots. It never needs an AI. */
@Component({
  selector: 'vv-check-sin-ia',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiIcon, RetiredCards, StoryWarningCards, StoryWarnings, UnknownNameCards],
  templateUrl: './check-sin-ia.html',
  styleUrl: './check-sections.css',
  host: { class: 'vv-sec' },
})
export class CheckSinIa {
  protected readonly copy = es.norm;
  protected readonly norm = inject(NormStore);
  protected readonly unknownNames = inject(UnknownNamesStore);
  private readonly spelling = inject(SpellingStore);
  protected readonly count = this.norm.count;
  protected readonly line = computed(() => (this.norm.stale() ? es.norm.stale : normLine(this.norm.slips())));
  protected readonly fixText = computed(() => fixLabel(this.count()));
  protected readonly spellingCount = computed(() => this.spelling.pending());
  /** The sentence a pending misspelling is told in, for the tip of «Ir a la falta». */
  protected readonly spellingLine = computed(() => {
    const pending = this.spelling.pending();
    return pending === 1 ? this.copy.spellingOne : fill(this.copy.spellingMany, { n: String(pending) });
  });

  /** "Ir a la falta": brings the first marked misspelling into view. */
  protected goToSpelling(): void {
    document.querySelector('main .vv-spell')?.scrollIntoView({ block: 'center' });
  }

  /** «Uno a uno»: the author goes through the marked slips in the text, one by one, and fixes each by hand. */
  protected oneByOne(): void {
    this.goToSpelling();
  }

  protected fix(): void {
    void this.norm.fix();
  }
}
