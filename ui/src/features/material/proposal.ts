import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CanonProposal } from '../../engine/bindings';
import { whoOf } from '../../rules/material/canon';

/** Who the AI reads in a line, with why, for the author to confirm or discard. */
@Component({
  selector: 'vv-line-proposal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    <div class="proposal" role="group" [attr.aria-label]="label()">
      <span class="vv-meta">{{ label() }}</span>
      <span class="vv-meta">{{ reason() }}</span>
      <ki-button variant="secondary" size="xs" (click)="confirmed.emit()">{{ copy.confirm }}</ki-button>
      <ki-button variant="quaternary" size="xs" (click)="dismissed.emit()">{{ copy.dismiss }}</ki-button>
    </div>
  `,
  styleUrl: './proposal.css',
})
export class LineProposal {
  readonly proposal = input.required<CanonProposal>();
  readonly confirmed = output<void>();
  readonly dismissed = output<void>();
  protected readonly copy = es.canon;
  protected readonly label = computed(() => fill(this.copy.proposal, { who: whoOf(this.proposal().speaker, this.proposal().addressee) }));
  protected readonly reason = computed(() => fill(this.copy.proposalReason, { reason: this.proposal().reason }));
}
