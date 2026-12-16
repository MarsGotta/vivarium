import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiBadge, KiButton, KiIcon, KiIconButton } from '@kimen/angular';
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
  imports: [KiBadge, KiButton, KiIcon, KiIconButton, RetiredCards, StoryWarningCards, StoryWarnings, UnknownNameCards],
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

  /** The slip «Uno a uno» is on, said as «Aviso 2 de 3»; nothing while the author is not going through them. */
  protected readonly stepLine = computed(() => {
    const step = this.norm.step();
    return step === null ? null : fill(this.copy.stepLine, { n: String(step + 1), total: String(this.count()) });
  });

  /** «Raya de diálogo: «-Esta» → «—Esta»»: what the slip the author is on is, and what «Arreglar esta» makes of it. */
  protected readonly changeLine = computed(() => {
    const change = this.norm.change();
    if (change?.kind === 'dots') return this.copy.dotsChange;
    return change ? fill(this.copy.changeLine, { rule: this.copy.rules[change.kind], before: change.before, after: change.after }) : null;
  });

  /** «Uno a uno»: the marked slips are visited one at a time, each brought into view and marked, and fixed alone when the author says so. */
  protected oneByOne(): void {
    this.norm.oneByOne();
  }

  protected fix(): void {
    void this.norm.fix();
  }

  /** «Arreglar esta»: only the slip the author is on. */
  protected fixThis(): void {
    const step = this.norm.step();
    if (step !== null) void this.norm.fix(step);
  }
}
