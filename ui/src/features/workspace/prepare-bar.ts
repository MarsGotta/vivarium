import { ChangeDetectionStrategy, Component, computed, effect, inject, signal, untracked } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { lowerFirst } from '../../rules/phrases';
import { castOf, firstSentences, namesList, partNames, planClause, planExcerpt, practiceLine, shortName } from '../../rules/preparation';
import { PreparationStore } from '../../state/preparation.store';
import { WorkStore } from '../../state/work.store';
import { PreparePanel } from './prepare-panel';

/** Past this many characters the plan's sentence gives only its first clause, so that «Salen …» and «Practicar …» show too. */
const PLAN_ROOM = 40;
const FOLDED_NAMES = 2;

/**
 * The card above the text, as PropEscribir draws it: folded to one line made of its three parts (what the plan asks of this
 * part, who comes out and what to practise), and unfolding on a click to those three, short, with the text still below.
 * It is the only place Preparar lives.
 */
@Component({
  selector: 'vv-prepare-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, PreparePanel],
  template: `
    <button type="button" class="prepare-bar" [attr.aria-expanded]="open()" (click)="open.set(!open())">
      <ki-icon name="book-open" aria-hidden="true" />
      <strong>{{ copy.title }}</strong>
      <span class="summary">{{ open() ? '' : summary() }}</span>
      <ki-icon class="chevron" [name]="open() ? 'chevron-up' : 'chevron-down'" aria-hidden="true" />
    </button>
    @if (open()) {
      <div class="unfolded"><vv-prepare-panel /></div>
    }
  `,
  styleUrl: './prepare-bar.css',
})
export class PrepareBar {
  private readonly preparation = inject(PreparationStore);
  private readonly context = this.preparation.context;
  protected readonly work = inject(WorkStore);
  protected readonly copy = es.prepare;
  protected readonly open = signal(false);
  /** «Preparar la parte» in «Dónde estamos» opens the part with the card unfolded, once. */
  private readonly unfoldAsked = effect(() => {
    const asked = this.preparation.unfoldFor();
    if (!asked || asked !== this.work.current()?.id) return;
    untracked(() => {
      this.open.set(true);
      this.preparation.unfoldFor.set(null);
    });
  });
  private readonly catalogue = computed(() => this.work.roots.catalogue.hasValue() ? this.work.roots.catalogue.value() : undefined);

  /** The folded line: the plan's first sentence, «Salen …» with the names they are called by, and «Practicar …». */
  protected readonly summary = computed(() => {
    const parts = this.parts();
    if (parts.length) return parts.join(es.titleBar.crumbSeparator);
    return this.work.plans() ? this.copy.summary : this.copy.summaryNoPlan;
  });

  /** The three parts of the folded line, each cut to its room; a part with nothing to say is left out. */
  private readonly parts = computed(() => [this.planPart(), this.castPart(), this.practicePart()].filter(Boolean));

  /** What the plan asks of this part, in its first sentence. */
  private planPart(): string {
    const names = partNames(this.work.work()?.nodes ?? [], this.work.current()?.id);
    return planClause(firstSentences(planExcerpt(this.context()?.plan, names, this.context()?.part_item), 1), PLAN_ROOM);
  }

  /** «Salen Aida, Edith y Lucinda», by the names they are called. */
  private castPart(): string {
    const catalogue = this.catalogue();
    const cast = castOf(this.context()?.roots ?? [], catalogue).map((root) => shortName(root.name, catalogue));
    return cast.length ? fill(this.copy.cast, { names: namesList(cast, FOLDED_NAMES) }) : '';
  }

  /** «Practicar …», with the guide's line for now. */
  private practicePart(): string {
    const practice = practiceLine(this.context()?.practice_now, this.context()?.practice);
    return practice ? fill(this.copy.practiceLine, { practice: lowerFirst(practice.replace(/\.$/, '')) }) : '';
  }
}
