import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { LedgerRow } from '../../engine/bindings';
import { WorkStore } from '../../state/work.store';

/** The roots that declare who knows what. They stay roots: each opens where it lives, to be edited there. */
@Component({
  selector: 'vv-notebook-ledger',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="ledger">
      <h3>{{ copy.heading }}</h3>
      <p class="vv-meta">{{ copy.help }}</p>
      <ul class="rows" [attr.aria-label]="copy.heading">
        @for (row of rows(); track row.id) {
          <li class="row">
            <button type="button" class="row-open" [attr.aria-label]="openLabel(row)" (click)="open(row)">
              <span class="row-title">{{ row.name }}</span>
              <span class="vv-meta">{{ knows(row) }}</span>
              <span class="vv-meta">{{ unaware(row) }}</span>
            </button>
          </li>
        }
      </ul>
    </div>
  `,
  styleUrl: './notebook-ledger.css',
})
export class NotebookLedger {
  readonly rows = input.required<readonly LedgerRow[]>();
  private readonly work = inject(WorkStore);
  protected readonly copy = es.notebook.ledger;

  protected knows(row: LedgerRow): string {
    const names = row.knows.map((who) => (who.since ? fill(this.copy.since, { name: who.name, since: who.since }) : who.name));
    return names.length ? fill(this.copy.knows, { names: names.join(', ') }) : '';
  }

  protected unaware(row: LedgerRow): string {
    return row.unaware.length ? fill(this.copy.unaware, { names: row.unaware.join(', ') }) : '';
  }

  protected openLabel(row: LedgerRow): string {
    return fill(this.copy.open, { name: row.name });
  }

  protected open(row: LedgerRow): void {
    void this.work.openMentionRoot(row.id);
  }
}
