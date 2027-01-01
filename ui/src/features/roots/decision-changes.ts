import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { es } from '../../copy/es';
import type { CloseDecision, CloseProposal } from '../../engine/bindings';
import type { PlaceRequest } from '../../state/writing/work.store';
import { DecisionChange } from './decision-change';

/** The changes Claude proposed for a decision's places, each one to accept, edit or reject apart. */
@Component({
  selector: 'vv-decision-changes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DecisionChange],
  template: `
    <div class="head">
      <h3>{{ copy.proposals }}</h3>
      <span class="vv-meta">{{ decided() }}</span>
    </div>
    @for (proposal of proposals(); track proposal.id) {
      <vv-decision-change [proposal]="proposal" [busy]="busy()" [page]="page()" (decision)="decision.emit({ id: proposal.id, choice: $event })" />
    }
  `,
  styles: ':host { display: flex; flex-direction: column; gap: 8px; margin-top: 8px; } .head { display: flex; align-items: center; justify-content: space-between; gap: 12px; } h3 { margin: 0; font-size: var(--vv-text-ui); font-weight: 600; line-height: 20px; }',
})
export class DecisionChanges {
  readonly proposals = input.required<readonly CloseProposal[]>();
  readonly decided = input.required<string>();
  readonly busy = input(false);
  readonly page = input.required<PlaceRequest>();
  readonly decision = output<{ readonly id: string; readonly choice: CloseDecision }>();
  protected readonly copy = es.decisions.view;
}
