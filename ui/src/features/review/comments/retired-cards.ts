import { ChangeDetectionStrategy, Component, effect, inject, untracked } from '@angular/core';
import { es, fill } from '../../../copy/es';
import type { RetiredFinding } from '../../../engine/bindings';
import { RetiredStore } from '../../../state/review/decisions.store';
import { NormStore } from '../../../state/language/norm.store';
import { KiButton } from '@kimen/angular';

/** The sentences of the checked part that tell a version the author replaced: one card each, none when there are none. */
@Component({
  selector: 'vv-retired-cards',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    @for (finding of retired.findings(); track finding.block + finding.phrase + finding.quote) {
      <div class="card" role="group" [attr.aria-label]="copy.label">
        <span><strong>«{{ finding.quote }}»</strong> {{ told(finding) }}</span>
        <span class="vv-meta">{{ where(finding) }}@if (finding.decision) { · {{ now(finding) }}}</span>
        <div class="actions">
          <ki-button variant="secondary" size="xs" (click)="retired.open(finding)">{{ copy.open }}</ki-button>
        </div>
      </div>
    }
  `,
  // The same card as the name card of Revisar: it says one more thing about the part's words.
  styleUrl: './retired-cards.css',
})
export class RetiredCards {
  protected readonly retired = inject(RetiredStore);
  private readonly norm = inject(NormStore);
  protected readonly copy = es.decisions.check;

  constructor() {
    // Every new check of the part reads what it still tells of a replaced version.
    effect(() => {
      const craft = this.norm.craft();
      untracked(() => (craft ? void this.retired.load() : this.retired.clear()));
    });
  }

  protected told(finding: RetiredFinding): string {
    return fill(this.copy.told, { name: finding.decisionName, when: finding.decidedOn ? fill(this.copy.when, { day: finding.decidedOn }) : '' });
  }

  protected where(finding: RetiredFinding): string {
    return fill(this.copy.paragraph, { n: String(finding.block + 1) });
  }

  protected now(finding: RetiredFinding): string {
    return fill(this.copy.now, { decision: finding.decision ?? '' });
  }
}
