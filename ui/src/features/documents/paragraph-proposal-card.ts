import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { ParagraphProposal } from '../../engine/bindings';
import { paragraphChange } from '../../rules/documents/view-marks';
import { Waits } from '../../shared/waits';

/**
 * One paragraph the AI proposed for a document: its exact old and new raw text, with what only the old one has in red
 * and what only the new one has in green, and the two answers. A proposal for a document that moved since the AI read
 * it says so and offers nothing to apply. Kept apart from «Preparar para la vista» so that any proposal of a paragraph
 * (a mark, or later the example sentence of a head of the Tono) is drawn and decided the same way.
 */
@Component({
  selector: 'vv-paragraph-proposal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  templateUrl: './paragraph-proposal-card.html',
  styleUrl: './paragraph-proposal-card.css',
})
export class ParagraphProposalCard {
  readonly proposal = input.required<ParagraphProposal>();
  /** While a decision is on its way: the answers wait. */
  readonly busy = input(false);
  readonly accept = output<void>();
  readonly dismiss = output<void>();
  protected readonly copy = es.viewMarks;
  protected readonly change = computed(() => paragraphChange(this.proposal().before, this.proposal().text));
}
