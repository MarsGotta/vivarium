import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { es } from '../../copy/es';
import type { CloseDecision, CloseProposal } from '../../engine/bindings';
import { CloseProposalCard } from './close-proposal';

/** The cycle close's voice group: what the agent proposes for the author's voice, quoting the part. */
@Component({
  selector: 'vv-close-voice',
  imports: [CloseProposalCard],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (proposal of proposals(); track proposal.id) {
      @if ($first) {
        <div class="group-heading"><h2>{{ copy.voiceGroup }}</h2></div>
      }
      <vv-close-proposal [proposal]="proposal" [busy]="busy()" (decision)="decision.emit({ id: proposal.id, choice: $event })" />
    }
  `,
  styles: `
    :host {
      display: block;
    }

    .group-heading {
      padding-bottom: 6px;
    }

    h2 {
      margin: 0;
      font-size: var(--vv-text-ui);
      font-weight: 600;
    }
  `,
})
export class CloseVoice {
  readonly proposals = input.required<readonly CloseProposal[]>();
  readonly busy = input(false);
  readonly decision = output<{ id: string; choice: CloseDecision }>();
  protected readonly copy = es.cycleClose;
}
