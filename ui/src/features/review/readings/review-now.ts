import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import { countLine, fixLabel } from '../../../rules/language/norm';
import { Waits } from '../../../shared/waits';
import { FoundStore } from '../../../state/story/found.store';
import { NormStore } from '../../../state/language/norm.store';
import { RetiredStore } from '../../../state/review/decisions.store';
import { StoryWarningsStore } from '../../../state/review/story-warnings.store';
import { UnknownNamesStore } from '../../../state/review/unknown-names.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { StoryWarnings } from '../../roots';
import { CraftCard } from './craft-card';
import { RetiredCards } from '../comments/retired-cards';
import { ReviewSteps } from './review-steps';
import { StoryWarningCards } from './story-warning-cards';
import { UnknownNameCards } from './unknown-name-cards';

/** «Al momento», without AI: misspellings, dashes and quotes, names and aliases, with their fixes, and the craft of the part. */
@Component({
  selector: 'vv-review-now',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, CraftCard, RetiredCards, ReviewSteps, StoryWarningCards, StoryWarnings, UnknownNameCards, Waits],
  templateUrl: './review-now.html',
  styleUrl: './review-now.css',
})
export class ReviewNow {
  protected readonly copy = es.norm;
  protected readonly norm = inject(NormStore);
  private readonly names = inject(UnknownNamesStore);
  private readonly retired = inject(RetiredStore);
  private readonly story = inject(StoryWarningsStore);

  private readonly found = inject(FoundStore);
  private readonly session = inject(EditorSessionStore);
  /** What this text names before the one that explains it. */
  private readonly early = computed(() => this.found.early().filter((line) => line.part === this.session.current()?.id).length);
  protected readonly earlyLine = computed(() => countLine(this.early(), this.copy.slips));
  protected readonly spelling = computed(() => countLine(this.norm.misspelled(), this.copy.misspelled));
  protected readonly marks = computed(() => countLine(this.norm.slips(), this.copy.slips));
  protected readonly namesLine = computed(() => countLine(this.names.cards().length, this.copy.slips));
  /** Nothing to say of the part: one line instead of three (EstadosRevision, «Todo en orden»). */
  protected readonly clear = computed(() => this.norm.misspelled() + this.norm.slips() + this.names.cards().length
    + this.retired.findings().length + this.story.warnings().length + this.early() === 0);
  protected readonly fixText = computed(() => fixLabel(this.norm.plain().length));
  protected readonly failed = es.waits.failed;
}
