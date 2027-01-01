import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { discoveries } from '../../../copy/discoveries';
import { es } from '../../../copy/es';
import type { CloseDecision, CloseProposal } from '../../../engine/bindings';
import { CloseProposalCard } from './close-proposal';

/**
 * The cycle close's right column, as Cierre.dc.html draws it: what is still to decide in the episode's plan, what the
 * agent proposes for the author's voice (quoting the part), and the practice log's entry.
 */
@Component({
  selector: 'vv-close-side',
  imports: [CloseProposalCard],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @for (group of groups(); track group.key) {
      <section>
        <div class="group-heading">
          <h2>{{ group.title }}@if (group.meta) {&ngsp;<span class="vv-meta">{{ group.meta }}</span>}</h2>
        </div>
        @for (proposal of group.items; track proposal.id) {
          <vv-close-proposal [proposal]="proposal" [busy]="busy()" [issue]="issues().get(proposal.id) ?? null" [undoable]="accepted().has(proposal.id)" (decision)="decision.emit({ id: proposal.id, choice: $event })" (undone)="undone.emit(proposal.id)" />
        }
      </section>
    }
  `,
  styles: `
    :host {
      display: flex;
      flex-direction: column;
      gap: 28px;
    }

    .group-heading {
      padding-bottom: 6px;
    }

    h2 {
      margin: 0;
      font-size: var(--vv-text-ui);
      font-weight: 600;
    }

    h2 .vv-meta {
      font-weight: 500;
    }
  `,
})
export class CloseSide {
  readonly proposals = input.required<readonly CloseProposal[]>();
  /** The kit's name for the plan of the episode. */
  readonly planLabel = input<string | null>(null);
  readonly busy = input(false);
  /** The proposals accepted in this session, which can be taken back. */
  readonly accepted = input<ReadonlySet<string>>(new Set());
  /** Why the last decision on a proposal could not be done, by its id. */
  readonly issues = input<ReadonlyMap<string, string>>(new Map());
  readonly undone = output<string>();
  readonly decision = output<{ id: string; choice: CloseDecision }>();
  protected readonly copy = es.cycleClose;
  protected readonly groups = computed(() => {
    const proposals = this.proposals();
    return [
      { key: 'plan', title: this.planLabel() ?? this.copy.planGroup, meta: this.copy.planPending, items: proposals.filter((item) => item.kind === 'plan') },
      { key: 'voice', title: this.copy.voiceGroup, meta: null, items: proposals.filter((item) => item.voice !== null) },
      { key: 'discovery', title: discoveries.property, meta: null, items: proposals.filter((item) => item.kind === 'discovery') },
      { key: 'function', title: this.copy.functionGroup, meta: null, items: proposals.filter((item) => item.kind === 'function') },
      { key: 'practice', title: this.copy.practiceGroup, meta: null, items: proposals.filter((item) => item.kind === 'practice') },
    ].filter((group) => group.items.length);
  });
}
